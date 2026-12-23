use std::fs::{self, File};
use std::io::BufWriter;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::JoinHandle;
use std::time::Instant;

use hound::{SampleFormat, WavReader, WavSpec, WavWriter};
use rusqlite::Connection;

use super::SAMPLE_RATE;
use super::capture::{self, Health, Track};
use super::timeline::Sink;
use crate::database::{Database, DbResult, meetings, recordings, text};
use crate::models::recording::RecordingStatus;

struct WavFile(WavWriter<BufWriter<File>>);

impl WavFile {
    fn create(path: &Path) -> DbResult<Self> {
        let spec = WavSpec {
            channels: 1,
            sample_rate: SAMPLE_RATE,
            bits_per_sample: 16,
            sample_format: SampleFormat::Int,
        };
        WavWriter::create(path, spec).map(Self).map_err(write_error)
    }
}

fn write_error(error: hound::Error) -> String {
    format!("Could not save the audio. {error}")
}

impl Sink for WavFile {
    fn write(&mut self, samples: &[i16]) -> Result<(), String> {
        samples
            .iter()
            .try_for_each(|s| self.0.write_sample(*s))
            .map_err(write_error)
    }

    // Also updates the length in the file header, so a crash loses about a second.
    fn flush(&mut self) -> Result<(), String> {
        self.0.flush().map_err(write_error)
    }
}

struct RunningTrack {
    track: Track,
    health: Arc<Health>,
    thread: JoinHandle<Result<(), String>>,
}

struct Active {
    recording_id: i64,
    meeting_id: i64,
    started: Instant,
    stop: Arc<AtomicBool>,
    tracks: Vec<RunningTrack>,
}

impl Active {
    fn finish(self) -> Result<(), String> {
        self.stop.store(true, Ordering::Relaxed);
        let mut result = Ok(());
        for running in self.tracks {
            let outcome = running
                .thread
                .join()
                .unwrap_or_else(|_| Err("Recording stopped unexpectedly.".into()));
            result = result.and(outcome);
        }
        result
    }
}

/// Records one meeting at a time. Lock order: the recorder first, then the database.
pub struct Recorder {
    directory: PathBuf,
    active: Mutex<Option<Active>>,
}

impl Recorder {
    /// Also repairs recordings that were cut off when the app last closed.
    pub fn new(directory: PathBuf, conn: &Connection) -> DbResult<Self> {
        let recorder = Self {
            directory,
            active: Mutex::new(None),
        };
        for id in recordings::unfinished(conn)? {
            recordings::finish(conn, id, recorder.saved_seconds(id), "interrupted")?;
        }
        Ok(recorder)
    }

    fn lock(&self) -> DbResult<MutexGuard<'_, Option<Active>>> {
        self.active.lock().map_err(text)
    }

    pub fn folder(&self, recording_id: i64) -> PathBuf {
        self.directory.join(recording_id.to_string())
    }

    fn saved_seconds(&self, recording_id: i64) -> Option<i64> {
        let reader = WavReader::open(self.folder(recording_id).join("system.wav")).ok()?;
        Some(i64::from(reader.duration() / SAMPLE_RATE))
    }

    pub fn start(&self, db: &Database, meeting_id: i64, microphone: bool) -> DbResult<i64> {
        let mut active = self.lock()?;
        if active.is_some() {
            return Err("A recording is already running.".into());
        }
        let recording_id = {
            let conn = db.lock()?;
            let meeting = meetings::by_id(&conn, meeting_id)?.ok_or("Meeting not found")?;
            if meeting.transcript.is_some() {
                return Err("This meeting already has a transcript. Record a new meeting instead.".into());
            }
            recordings::create(&conn, meeting_id, microphone)?
        };
        match self.open_tracks(recording_id, meeting_id, microphone) {
            Ok(opened) => {
                *active = Some(opened);
                Ok(recording_id)
            }
            Err(e) => {
                self.remove_files(recording_id)?;
                recordings::delete(&*db.lock()?, recording_id)?;
                Err(e)
            }
        }
    }

    fn open_tracks(&self, recording_id: i64, meeting_id: i64, microphone: bool) -> DbResult<Active> {
        let folder = self.folder(recording_id);
        fs::create_dir_all(&folder).map_err(text)?;
        let mut active = Active {
            recording_id,
            meeting_id,
            started: Instant::now(),
            stop: Arc::new(AtomicBool::new(false)),
            tracks: Vec::new(),
        };
        let mut wanted = vec![(Track::System, "system.wav")];
        if microphone {
            wanted.push((Track::Microphone, "microphone.wav"));
        }
        for (track, name) in wanted {
            let health = Arc::new(Health::default());
            let opened = WavFile::create(&folder.join(name)).and_then(|file| {
                capture::spawn(track, file, active.started, active.stop.clone(), health.clone())
            });
            match opened {
                Ok(thread) => active.tracks.push(RunningTrack { track, health, thread }),
                Err(e) => {
                    let _ = active.finish(); // closes the files so they can be removed
                    return Err(e);
                }
            }
        }
        Ok(active)
    }

    /// Stops and saves. Returns None when nothing was recording.
    pub fn stop(&self, db: &Database) -> DbResult<Option<i64>> {
        let mut guard = self.lock()?;
        let Some(active) = guard.take() else {
            return Ok(None);
        };
        let (id, meeting_id) = (active.recording_id, active.meeting_id);
        let outcome = active.finish();
        let status = if outcome.is_ok() { "recorded" } else { "interrupted" };
        let conn = db.lock()?;
        recordings::finish(&conn, id, self.saved_seconds(id), status)?;
        meetings::set_end_if_missing(&conn, meeting_id)?;
        outcome.map(|_| Some(id))
    }

    pub fn status(&self) -> DbResult<Option<RecordingStatus>> {
        Ok(self.lock()?.as_ref().map(|active| {
            let level = |track| {
                active
                    .tracks
                    .iter()
                    .find(|t| t.track == track)
                    .map(|t| t.health.level())
            };
            RecordingStatus {
                recording_id: active.recording_id,
                meeting_id: active.meeting_id,
                elapsed_seconds: active.started.elapsed().as_secs(),
                system_level: level(Track::System).unwrap_or(0.0),
                microphone_level: level(Track::Microphone),
                problem: active.tracks.iter().find_map(|t| t.health.problem()),
            }
        }))
    }

    pub fn delete_recording(&self, db: &Database, id: i64) -> DbResult<()> {
        let active = self.lock()?;
        if active.as_ref().is_some_and(|a| a.recording_id == id) {
            return Err("Stop the recording first.".into());
        }
        self.remove_files(id)?;
        recordings::delete(&*db.lock()?, id)
    }

    /// Removes the audio first: if that fails, the meeting stays and can be deleted again.
    pub fn delete_meeting(&self, db: &Database, meeting_id: i64) -> DbResult<()> {
        let active = self.lock()?;
        if active.as_ref().is_some_and(|a| a.meeting_id == meeting_id) {
            return Err("Stop the recording first.".into());
        }
        let conn = db.lock()?;
        for recording in recordings::by_meeting(&conn, meeting_id)? {
            self.remove_files(recording.id)?;
        }
        meetings::delete(&conn, meeting_id)
    }

    fn remove_files(&self, recording_id: i64) -> DbResult<()> {
        match fs::remove_dir_all(self.folder(recording_id)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                Err(format!("Could not delete the audio. {e}"))
            }
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::meeting::MeetingInput;

    #[test]
    fn a_crash_keeps_the_audio_and_deleting_the_meeting_removes_it() {
        let root = std::env::temp_dir().join(format!("mi-recorder-{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        let db = Database::new(&root.join("meetings.db")).unwrap();
        let meeting = MeetingInput {
            title: "m".into(),
            organizer: None,
            meeting_date: None,
            start_time: None,
            end_time: None,
            starts_at: None,
            ends_at: None,
        };
        let meeting_id = meetings::create(&db.lock().unwrap(), meeting).unwrap();
        let id = recordings::create(&db.lock().unwrap(), meeting_id, false).unwrap();

        let folder = root.join("recordings").join(id.to_string());
        fs::create_dir_all(&folder).unwrap();
        let mut file = WavFile::create(&folder.join("system.wav")).unwrap();
        file.write(&[1; 3 * 16_000]).unwrap();
        file.flush().unwrap();
        file.write(&[1; 100]).unwrap();
        std::mem::forget(file); // the process dies without closing the file

        let recorder = Recorder::new(root.join("recordings"), &db.lock().unwrap()).unwrap();
        let saved = recordings::by_meeting(&db.lock().unwrap(), meeting_id).unwrap();
        assert_eq!(saved[0].status, "interrupted");
        assert_eq!(saved[0].duration_seconds, Some(3));

        recorder.delete_meeting(&db, meeting_id).unwrap();
        assert!(!folder.exists());
        assert!(recordings::by_meeting(&db.lock().unwrap(), meeting_id).unwrap().is_empty());
        drop(db);
        fs::remove_dir_all(&root).unwrap();
    }
}
