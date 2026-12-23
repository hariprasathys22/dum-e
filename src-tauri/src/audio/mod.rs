//! Meeting audio: one WAV file per track, already in the 16 kHz mono format Whisper needs.

mod capture;
pub mod recorder;
mod timeline;

pub const SAMPLE_RATE: u32 = 16_000;
