use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::{Duration, Instant};

use wasapi::{
    AudioCaptureClient, AudioClient, DeviceEnumerator, Direction, SampleType, StreamMode,
    WasapiError, WaveFormat, initialize_mta,
};

use super::SAMPLE_RATE;
use super::timeline::{Sink, Timeline};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Track {
    Microphone,
    /// Everything the computer plays, which includes the other people in the call.
    System,
}

/// What a running track reports back.
#[derive(Default)]
pub struct Health {
    level: AtomicU32,
    problem: Mutex<Option<String>>,
}

impl Health {
    /// Recent peak, from 0 to 1.
    pub fn level(&self) -> f32 {
        f32::from_bits(self.level.load(Ordering::Relaxed))
    }

    pub fn problem(&self) -> Option<String> {
        self.problem.lock().ok()?.clone()
    }

    fn set_level(&self, level: f32) {
        self.level.store(level.to_bits(), Ordering::Relaxed);
    }

    fn set_problem(&self, problem: Option<String>) {
        if let Ok(mut current) = self.problem.lock() {
            *current = problem;
        }
    }
}

struct Stream {
    client: AudioClient,
    capture: AudioCaptureClient,
    device_id: String,
}

impl Stream {
    fn direction(track: Track) -> Direction {
        match track {
            Track::Microphone => Direction::Capture,
            Track::System => Direction::Render,
        }
    }

    fn open(devices: &DeviceEnumerator, track: Track) -> Result<Self, WasapiError> {
        let device = devices.get_default_device(Self::direction(track))?;
        let device_id = device.get_id()?;
        let mut client = device.get_iaudioclient()?;
        let format = WaveFormat::new(16, 16, SampleType::Int, SAMPLE_RATE as usize, 1, None);
        // Capturing from a playback device is what turns on loopback. The one second
        // buffer rides out moments when the computer is busy.
        client.initialize_client(
            &format,
            Direction::Capture,
            StreamMode::PollingShared {
                autoconvert: true,
                buffer_duration_hns: 10_000_000,
            },
            None,
        )?;
        let capture = client.get_audiocaptureclient()?;
        client.start_stream()?;
        Ok(Self {
            client,
            capture,
            device_id,
        })
    }

    /// Takes everything that has arrived since the last call.
    fn read(&self) -> Result<Vec<i16>, WasapiError> {
        let mut samples = Vec::new();
        let mut bytes = VecDeque::new();
        while self.capture.get_next_packet_size()?.unwrap_or(0) > 0 {
            bytes.clear();
            let info = self.capture.read_from_device_to_deque(&mut bytes)?;
            let silent = info.flags.silent;
            samples.extend(bytes.make_contiguous().chunks_exact(2).map(|b| {
                if silent {
                    0
                } else {
                    i16::from_le_bytes([b[0], b[1]])
                }
            }));
        }
        Ok(samples)
    }

    /// True after, for example, headphones are plugged in.
    fn is_outdated(&self, devices: &DeviceEnumerator, track: Track) -> bool {
        devices
            .get_default_device(Self::direction(track))
            .and_then(|device| device.get_id())
            .is_ok_and(|id| id != self.device_id)
    }
}

impl Drop for Stream {
    fn drop(&mut self) {
        let _ = self.client.stop_stream();
    }
}

/// Starts recording a track, returning once audio is flowing or the device refused.
pub fn spawn<S: Sink + Send + 'static>(
    track: Track,
    sink: S,
    started: Instant,
    stop: Arc<AtomicBool>,
    health: Arc<Health>,
) -> Result<thread::JoinHandle<Result<(), String>>, String> {
    let (ready, opened) = mpsc::channel();
    let handle = thread::Builder::new()
        .name(format!("record-{track:?}"))
        .spawn(move || run(track, Timeline::new(sink), started, &stop, &health, ready))
        .map_err(|e| e.to_string())?;
    match opened.recv_timeout(Duration::from_secs(8)) {
        Ok(Ok(())) => Ok(handle),
        Ok(Err(e)) => Err(e),
        Err(_) => Err("The audio device did not respond.".into()),
    }
}

fn describe(track: Track, error: &WasapiError) -> String {
    let device = match track {
        Track::Microphone => "microphone",
        Track::System => "speakers or headphones",
    };
    format!("Could not record from your {device}. {error}")
}

fn run<S: Sink>(
    track: Track,
    mut timeline: Timeline<S>,
    started: Instant,
    stop: &AtomicBool,
    health: &Health,
    ready: mpsc::Sender<Result<(), String>>,
) -> Result<(), String> {
    let opening = initialize_mta()
        .ok()
        .map_err(WasapiError::from)
        .and_then(|_| DeviceEnumerator::new())
        .and_then(|devices| Stream::open(&devices, track).map(|stream| (devices, stream)));
    let (devices, stream) = match opening {
        Ok(opened) => opened,
        Err(e) => {
            let _ = ready.send(Err(describe(track, &e)));
            return Ok(());
        }
    };
    if ready.send(Ok(())).is_err() {
        return Ok(()); // the caller gave up waiting
    }

    let mut stream = Some(stream);
    let mut last_check = Instant::now();
    while !stop.load(Ordering::Relaxed) {
        thread::sleep(Duration::from_millis(50));

        // A lost device is retried below, while the gap is filled with silence.
        match stream.as_ref().map(Stream::read) {
            Some(Ok(samples)) => {
                let peak = samples.iter().map(|s| s.unsigned_abs()).max().unwrap_or(0);
                let peak = f32::from(peak) / 32_768.0;
                health.set_level(peak.max(health.level() * 0.8));
                timeline.push(&samples).inspect_err(|e| health.set_problem(Some(e.clone())))?;
            }
            Some(Err(e)) => {
                health.set_problem(Some(describe(track, &e)));
                stream = None;
            }
            None => health.set_level(0.0),
        }
        timeline
            .fill_gap(started.elapsed())
            .inspect_err(|e| health.set_problem(Some(e.clone())))?;

        if last_check.elapsed() >= Duration::from_secs(1) {
            last_check = Instant::now();
            timeline
                .flush()
                .inspect_err(|e| health.set_problem(Some(e.clone())))?;
            if stream.as_ref().is_none_or(|s| s.is_outdated(&devices, track)) {
                stream = None;
                match Stream::open(&devices, track) {
                    Ok(opened) => {
                        stream = Some(opened);
                        health.set_problem(None);
                    }
                    Err(e) => health.set_problem(Some(describe(track, &e))),
                }
            }
        }
    }
    if let Some(Ok(samples)) = stream.as_ref().map(Stream::read) {
        timeline.push(&samples)?;
    }
    timeline.finish(started.elapsed())
}

/// These need real audio devices: `cargo test --lib -- --ignored`
#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Default)]
    struct Memory(Arc<Mutex<Vec<i16>>>);
    impl Sink for Memory {
        fn write(&mut self, samples: &[i16]) -> Result<(), String> {
            self.0.lock().unwrap().extend_from_slice(samples);
            Ok(())
        }
        fn flush(&mut self) -> Result<(), String> {
            Ok(())
        }
    }

    /// Counts samples that are not silence, without keeping any of them.
    #[derive(Clone, Default)]
    struct Counter(Arc<AtomicU32>);
    impl Sink for Counter {
        fn write(&mut self, samples: &[i16]) -> Result<(), String> {
            let sound = samples.iter().filter(|s| **s != 0).count();
            self.0.fetch_add(sound as u32, Ordering::Relaxed);
            Ok(())
        }
        fn flush(&mut self) -> Result<(), String> {
            Ok(())
        }
    }

    fn play_quiet_tone(hz: f32, seconds: f32) {
        initialize_mta().ok().unwrap();
        let device = DeviceEnumerator::new()
            .unwrap()
            .get_default_device(Direction::Render)
            .unwrap();
        let mut client = device.get_iaudioclient().unwrap();
        let format = WaveFormat::new(16, 16, SampleType::Int, 48_000, 1, None);
        let mode = StreamMode::PollingShared {
            autoconvert: true,
            buffer_duration_hns: 5_000_000,
        };
        client
            .initialize_client(&format, Direction::Render, mode, None)
            .unwrap();
        let render = client.get_audiorenderclient().unwrap();
        let total = (seconds * 48_000.0) as usize;
        let mut sent = 0;
        client.start_stream().unwrap();
        while sent < total {
            let count = (client.get_available_space_in_frames().unwrap() as usize).min(total - sent);
            let bytes: Vec<u8> = (sent..sent + count)
                .flat_map(|i| {
                    let t = i as f32 / 48_000.0;
                    (((t * hz * std::f32::consts::TAU).sin() * 330.0) as i16)
                    .to_le_bytes()
                })
                .collect();
            render.write_to_device(&bytes, None).unwrap();
            sent += count;
            thread::sleep(Duration::from_millis(50));
        }
        thread::sleep(Duration::from_millis(500));
        client.stop_stream().unwrap();
    }

    /// Strength of one frequency (Goertzel), relative to the total.
    fn share_of(samples: &[i16], hz: f32) -> f32 {
        let (mut re, mut im, mut total) = (0.0f64, 0.0f64, 0.0f64);
        for (i, s) in samples.iter().enumerate() {
            let phase = i as f64 * f64::from(hz) * std::f64::consts::TAU / f64::from(SAMPLE_RATE);
            let s = f64::from(*s);
            re += s * phase.cos();
            im += s * phase.sin();
            total += s * s;
        }
        (2.0 * (re * re + im * im) / (samples.len() as f64 * total.max(1.0))) as f32
    }

    #[test]
    #[ignore = "needs a playback device"]
    fn system_track_records_what_is_playing_at_the_right_moment() {
        let memory = Memory::default();
        let stop = Arc::new(AtomicBool::new(false));
        let started = Instant::now();
        let handle = spawn(Track::System, memory.clone(), started, stop.clone(), Default::default()).unwrap();
        thread::sleep(Duration::from_millis(2_000).saturating_sub(started.elapsed()));
        play_quiet_tone(1_000.0, 1.5);
        stop.store(true, Ordering::Relaxed);
        handle.join().unwrap().unwrap();

        let length = started.elapsed().as_secs_f32();
        let samples = memory.0.lock().unwrap().clone();
        let recorded = samples.len() as f32 / SAMPLE_RATE as f32;
        assert!((recorded - length).abs() < 0.3, "{recorded} s recorded in {length} s");
        let share = share_of(&samples[40_000..48_000], 1_000.0);
        println!("recorded {recorded:.2} s of {length:.2} s, tone share {share:.2}");
        assert!(share > 0.5, "tone share {share}");
    }

    #[test]
    #[ignore = "needs a microphone"]
    fn microphone_track_delivers_audio() {
        let counter = Counter::default();
        let stop = Arc::new(AtomicBool::new(false));
        let started = Instant::now();
        let handle = spawn(Track::Microphone, counter.clone(), started, stop.clone(), Default::default()).unwrap();
        thread::sleep(Duration::from_secs(3));
        let count = counter.0.load(Ordering::Relaxed);
        stop.store(true, Ordering::Relaxed);
        handle.join().unwrap().unwrap();
        println!("microphone delivered {count} samples");
        assert!(count > 0);
    }
}
