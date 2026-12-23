use std::time::Duration;

use super::SAMPLE_RATE;

/// Where captured samples go.
pub trait Sink {
    fn write(&mut self, samples: &[i16]) -> Result<(), String>;
    /// Makes everything written so far readable, even if the app dies next.
    fn flush(&mut self) -> Result<(), String>;
}

/// Keeps a track in step with the clock.
///
/// Windows sends no system audio while nothing is playing, and a device can vanish for a
/// while. Filling those gaps with silence keeps both tracks aligned with each other.
pub struct Timeline<S> {
    sink: S,
    written: u64,
}

/// Normal delivery delay that must not be mistaken for a gap.
const TOLERANCE: u64 = SAMPLE_RATE as u64 / 2;
/// Left unfilled, so audio that is already on its way still fits.
const MARGIN: u64 = SAMPLE_RATE as u64 / 10;

impl<S: Sink> Timeline<S> {
    pub fn new(sink: S) -> Self {
        Self { sink, written: 0 }
    }

    pub fn push(&mut self, samples: &[i16]) -> Result<(), String> {
        self.sink.write(samples)?;
        self.written += samples.len() as u64;
        Ok(())
    }

    pub fn fill_gap(&mut self, elapsed: Duration) -> Result<(), String> {
        let expected = elapsed.as_millis() as u64 * SAMPLE_RATE as u64 / 1000;
        if expected > self.written + TOLERANCE {
            self.silence_until(expected - MARGIN)?;
        }
        Ok(())
    }

    /// Pads to the final length and saves.
    pub fn finish(&mut self, elapsed: Duration) -> Result<(), String> {
        self.silence_until(elapsed.as_millis() as u64 * SAMPLE_RATE as u64 / 1000)?;
        self.sink.flush()
    }

    pub fn flush(&mut self) -> Result<(), String> {
        self.sink.flush()
    }

    fn silence_until(&mut self, target: u64) -> Result<(), String> {
        const SILENCE: [i16; 4096] = [0; 4096];
        while self.written < target {
            let count = (target - self.written).min(SILENCE.len() as u64) as usize;
            self.push(&SILENCE[..count])?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Memory(Vec<i16>);
    impl Sink for &mut Memory {
        fn write(&mut self, samples: &[i16]) -> Result<(), String> {
            self.0.extend_from_slice(samples);
            Ok(())
        }
        fn flush(&mut self) -> Result<(), String> {
            Ok(())
        }
    }

    #[test]
    fn gaps_become_silence_and_sound_keeps_its_place() {
        let mut memory = Memory::default();
        let mut timeline = Timeline::new(&mut memory);
        timeline.push(&[5; 16_000]).unwrap();
        timeline.fill_gap(Duration::from_millis(1_300)).unwrap(); // ordinary delay
        timeline.fill_gap(Duration::from_secs(10)).unwrap(); // nothing playing
        timeline.push(&[7; 1_600]).unwrap();
        timeline.finish(Duration::from_secs(12)).unwrap();

        assert_eq!(memory.0.len(), 12 * 16_000);
        assert_eq!(memory.0.iter().position(|s| *s == 7), Some(10 * 16_000 - 1_600));
        assert!(memory.0[16_000..150_000].iter().all(|s| *s == 0));
    }
}
