use hound::{WavReader, WavWriter};
use serde::Deserialize;
use std::fs::{self, File};
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;
use std::time::Duration;

use super::Progress;
use super::engine::Engine;

type Res<T> = Result<T, String>;

/// The languages spoken in the meetings. The first is assumed when Whisper hears another
/// one, which in practice is Tamil mistaken for Kannada or Malayalam.
const LANGUAGES: [&str; 2] = ["ta", "en"];

/// Whisper settles on one language per file, so speech is cut into short pieces.
const MAX_PIECE_SECONDS: f64 = 25.0;
const JOIN_PAUSE_SECONDS: f64 = 0.8;
const PADDING_SECONDS: f64 = 0.2;

const HIDDEN_AND_LOW_PRIORITY: u32 = 0x0800_0000 | 0x0000_4000;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Piece {
    pub start: f64,
    pub end: f64,
}

/// Runs a program, stopping it when the job is cancelled. Returns its output.
fn run(command: &mut Command, work: &Path, progress: &Progress, tick: impl Fn()) -> Res<String> {
    let (out, err) = (work.join("stdout.log"), work.join("stderr.log"));
    let create = |path| File::create(path).map_err(|e| e.to_string());
    // Files rather than pipes: a full pipe would block the program.
    let mut child = command
        .current_dir(work)
        .stdin(Stdio::null())
        .stdout(create(&out)?)
        .stderr(create(&err)?)
        .creation_flags(HIDDEN_AND_LOW_PRIORITY)
        .spawn()
        .map_err(|e| format!("Could not start the speech program. {e}"))?;
    loop {
        if let Err(e) = progress.check() {
            let _ = child.kill();
            let _ = child.wait();
            return Err(e);
        }
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            tick();
            if status.success() {
                return Ok(read_text(&out));
            }
            let log = read_text(&err);
            let last = log.lines().rfind(|l| !l.trim().is_empty()).unwrap_or("");
            return Err(format!("The speech program stopped ({status}). {last}"));
        }
        tick();
        thread::sleep(Duration::from_millis(200));
    }
}

fn read_text(path: &Path) -> String {
    String::from_utf8_lossy(&fs::read(path).unwrap_or_default()).into_owned()
}

/// Finds the stretches of speech in a recording.
pub fn find_speech(engine: &Engine, audio: &Path, work: &Path, progress: &Progress) -> Res<Vec<Piece>> {
    let mut command = Command::new(engine.voice_detector());
    command
        .arg("-np")
        .args(["-vmsd", "20"])
        .arg("-vm")
        .arg(engine.voice_model())
        .arg("-f")
        .arg(audio);
    Ok(join(parse_speech(&run(&mut command, work, progress, || {})?)))
}

/// Lines look like `Speech segment 0: start = 592.00, end = 1232.00`, in centiseconds.
fn parse_speech(output: &str) -> Vec<Piece> {
    let number = |line: &str, label: &str| -> Option<f64> {
        let rest = line.split_once(label)?.1;
        let end = rest.find(|c: char| c != '.' && !c.is_ascii_digit()).unwrap_or(rest.len());
        rest[..end].parse().ok()
    };
    output
        .lines()
        .filter_map(|line| {
            Some(Piece {
                start: number(line, "start = ")? / 100.0,
                end: number(line, "end = ")? / 100.0,
            })
        })
        .collect()
}

/// Joins speech across short pauses, for more context, while pieces stay short.
fn join(speech: Vec<Piece>) -> Vec<Piece> {
    let mut pieces: Vec<Piece> = Vec::new();
    for next in speech {
        match pieces.last_mut() {
            Some(last)
                if next.start - last.end < JOIN_PAUSE_SECONDS
                    && next.end - last.start <= MAX_PIECE_SECONDS =>
            {
                last.end = next.end;
            }
            _ => pieces.push(next),
        }
    }
    pieces
}

/// Copies one piece of a recording into its own file.
pub fn cut(audio: &Path, piece: Piece, target: &Path) -> Res<()> {
    let failed = |e: hound::Error| format!("Could not read the recording. {e}");
    let mut reader = WavReader::open(audio).map_err(failed)?;
    let rate = f64::from(reader.spec().sample_rate);
    let start = ((piece.start - PADDING_SECONDS).max(0.0) * rate) as u32;
    let end = (((piece.end + PADDING_SECONDS) * rate) as u32).min(reader.duration());
    let mut writer = WavWriter::create(target, reader.spec()).map_err(failed)?;
    reader.seek(start.min(end)).map_err(|e| failed(e.into()))?;
    for sample in reader.samples::<i16>().take(end.saturating_sub(start) as usize) {
        writer.write_sample(sample.map_err(failed)?).map_err(failed)?;
    }
    writer.finalize().map_err(failed)
}

#[derive(Deserialize)]
struct Output {
    result: Detected,
    transcription: Vec<Segment>,
}
#[derive(Deserialize)]
struct Detected {
    language: String,
}
#[derive(Deserialize)]
struct Segment {
    text: String,
}

/// Transcribes the given files, which must be in `work`. Texts come back in the same order.
pub fn transcribe(engine: &Engine, files: &[String], work: &Path, progress: &Progress) -> Res<Vec<String>> {
    let total = files.len() as u64;
    let result = |file: &String| work.join(format!("{file}.json"));
    transcribe_as(engine, files, "auto", work, progress, || {
        let done = files.iter().filter(|f| result(f).exists()).count();
        progress.set(done as u64, total);
    })?;

    let read = |file: &String| -> Res<Output> {
        serde_json::from_str(&read_text(&result(file)))
            .map_err(|e| format!("The speech program gave no usable result. {e}"))
    };
    let mut outputs = files.iter().map(read).collect::<Res<Vec<_>>>()?;

    let wrong: Vec<usize> = (0..files.len())
        .filter(|i| !LANGUAGES.contains(&outputs[*i].result.language.as_str()))
        .collect();
    if !wrong.is_empty() {
        let again: Vec<String> = wrong.iter().map(|i| files[*i].clone()).collect();
        transcribe_as(engine, &again, LANGUAGES[0], work, progress, || {})?;
        for i in wrong {
            outputs[i] = read(&files[i])?;
        }
    }
    Ok(outputs
        .into_iter()
        .map(|o| o.transcription.into_iter().map(|s| s.text).collect())
        .collect())
}

fn transcribe_as(
    engine: &Engine,
    files: &[String],
    language: &str,
    work: &Path,
    progress: &Progress,
    tick: impl Fn(),
) -> Res<()> {
    // Windows limits the length of a command line; this stays far below it.
    for batch in files.chunks(500) {
        let mut command = Command::new(engine.cli());
        command
            .arg("-m")
            .arg(engine.model())
            .args(["-l", language, "-oj", "-np", "-sns", "-t", "8"])
            .args(batch);
        run(&mut command, work, progress, &tick)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speech_is_joined_across_short_pauses_only() {
        let output = "\nDetected 4 speech segments:\n\
            Speech segment 0: start = 592.00, end = 1232.00\r\n\
            Speech segment 1: start = 1250.00, end = 1300.00\n\
            Speech segment 2: start = 1500.00, end = 3400.00\n\
            Speech segment 3: start = 3410.00, end = 4600.00\n";
        let piece = |start, end| Piece { start, end };
        assert_eq!(
            join(parse_speech(output)),
            [piece(5.92, 13.0), piece(15.0, 34.0), piece(34.1, 46.0)]
        );
        assert!(join(parse_speech("Detected 0 speech segments:")).is_empty());
    }
}
