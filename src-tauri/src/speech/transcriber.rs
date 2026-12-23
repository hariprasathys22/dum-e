use std::fs;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager};

use super::engine::Engine;
use super::transcript::{self, Line};
use super::{Progress, whisper};
use crate::audio::recorder::Recorder;
use crate::database::{Database, DbResult, meetings, recordings, text};
use crate::models::speech::{JobStatus, Outcome, SpeechStatus};

struct Job {
    /// None while the speech program is being downloaded.
    meeting_id: Option<i64>,
    progress: Arc<Progress>,
}

#[derive(Default)]
struct State {
    job: Option<Job>,
    outcome: Option<Outcome>,
}

/// Runs one job at a time: setting up the speech program, or transcribing a meeting.
pub struct Transcriber {
    engine: Engine,
    work: PathBuf,
    state: Mutex<State>,
}

impl Transcriber {
    pub fn new(directory: PathBuf) -> Self {
        let work = directory.join("work");
        let _ = fs::remove_dir_all(&work); // pieces of audio left by a crash
        Self {
            engine: Engine::new(directory),
            work,
            state: Mutex::default(),
        }
    }

    fn lock(&self) -> DbResult<MutexGuard<'_, State>> {
        self.state.lock().map_err(text)
    }

    pub fn status(&self) -> DbResult<SpeechStatus> {
        let state = self.lock()?;
        Ok(SpeechStatus {
            ready: self.engine.is_ready(),
            download_bytes: Engine::download_size(),
            has_gpu: Engine::has_nvidia_gpu(),
            job: state.job.as_ref().map(|job| JobStatus {
                meeting_id: job.meeting_id,
                done: job.progress.done.load(Ordering::Relaxed),
                total: job.progress.total.load(Ordering::Relaxed),
            }),
            outcome: state.outcome.clone(),
        })
    }

    /// Refuses changes to audio that is being read.
    pub fn ensure_not_transcribing(&self) -> DbResult<()> {
        match &self.lock()?.job {
            Some(Job { meeting_id: Some(_), .. }) => {
                Err("Wait for the transcription to finish, or cancel it.".into())
            }
            _ => Ok(()),
        }
    }

    pub fn cancel(&self) -> DbResult<()> {
        if let Some(job) = &self.lock()?.job {
            job.progress.cancel.store(true, Ordering::Relaxed);
        }
        Ok(())
    }

    /// Cancels and waits briefly, so no speech program outlives the app.
    pub fn shut_down(&self) {
        let _ = self.cancel();
        let started = Instant::now();
        while started.elapsed() < Duration::from_secs(3)
            && self.lock().is_ok_and(|state| state.job.is_some())
        {
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    /// Starts a job in the background: setup without a meeting, transcription with one.
    pub fn start(app: &AppHandle, meeting_id: Option<i64>) -> DbResult<()> {
        let this = app.state::<Transcriber>();
        if meeting_id.is_some() {
            if app.state::<Recorder>().status()?.is_some() {
                return Err("Stop the recording first.".into());
            }
            if !this.engine.is_ready() {
                return Err("Set up transcription first.".into());
            }
        }
        let progress = Arc::new(Progress::default());
        {
            let mut state = this.lock()?;
            if state.job.is_some() {
                return Err("Another job is still running.".into());
            }
            state.job = Some(Job {
                meeting_id,
                progress: progress.clone(),
            });
        }
        let app = app.clone();
        std::thread::spawn(move || {
            let this = app.state::<Transcriber>();
            let result = match meeting_id {
                None => this.engine.install(&progress),
                Some(id) => {
                    let result = this.transcribe(
                        &app.state::<Database>(),
                        &app.state::<Recorder>(),
                        id,
                        &progress,
                    );
                    let _ = fs::remove_dir_all(&this.work);
                    result
                }
            };
            if let Ok(mut state) = this.lock() {
                state.job = None;
                state.outcome = Some(Outcome {
                    serial: state.outcome.as_ref().map_or(1, |o| o.serial + 1),
                    meeting_id,
                    error: result.err(),
                });
            }
        });
        Ok(())
    }

    /// Saves the transcript, then deletes the audio it came from.
    fn transcribe(
        &self,
        db: &Database,
        recorder: &Recorder,
        meeting_id: i64,
        progress: &Progress,
    ) -> DbResult<()> {
        let (meeting, sources) = {
            let conn = db.lock()?;
            (
                meetings::by_id(&conn, meeting_id)?.ok_or("Meeting not found")?,
                recordings::with_offsets(&conn, meeting_id)?,
            )
        };
        if meeting.transcript.is_some() {
            return Err("This meeting already has a transcript.".into());
        }
        let _ = fs::remove_dir_all(&self.work);
        fs::create_dir_all(&self.work).map_err(text)?;

        let mut lines = Vec::new();
        let mut files = Vec::new();
        for (recording_id, offset) in &sources {
            for (name, speaker) in [("system.wav", "Others"), ("microphone.wav", "Me")] {
                let audio = recorder.folder(*recording_id).join(name);
                if !audio.exists() {
                    continue;
                }
                for piece in whisper::find_speech(&self.engine, &audio, &self.work, progress)? {
                    progress.check()?;
                    let file = format!("{:05}.wav", files.len());
                    whisper::cut(&audio, piece, &self.work.join(&file))?;
                    files.push(file);
                    lines.push(Line {
                        start: offset + piece.start,
                        end: offset + piece.end,
                        speaker,
                        text: String::new(),
                    });
                }
            }
        }
        if !files.is_empty() {
            let texts = whisper::transcribe(&self.engine, &files, &self.work, progress)?;
            for (line, text) in lines.iter_mut().zip(texts) {
                line.text = text;
            }
        }
        let transcript = transcript::format(lines);
        if transcript.is_empty() {
            return Err("No speech was found. The recording has been kept.".into());
        }
        meetings::save_transcript(&*db.lock()?, meeting_id, &transcript)?;

        for (recording_id, _) in sources {
            recorder
                .delete_recording(db, recording_id)
                .map_err(|e| format!("The transcript is saved, but its audio is still here. {e}"))?;
        }
        Ok(())
    }
}
