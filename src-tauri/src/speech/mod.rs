//! Turns recordings into text on this computer, using whisper.cpp.

pub mod engine;
pub mod transcriber;
mod transcript;
mod whisper;

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

pub const CANCELLED: &str = "Cancelled";

/// Shared between a running job and whoever shows or cancels it.
#[derive(Default)]
pub struct Progress {
    pub done: AtomicU64,
    pub total: AtomicU64,
    pub cancel: AtomicBool,
}

impl Progress {
    pub fn set(&self, done: u64, total: u64) {
        self.done.store(done, Ordering::Relaxed);
        self.total.store(total, Ordering::Relaxed);
    }

    pub fn check(&self) -> Result<(), String> {
        if self.cancel.load(Ordering::Relaxed) {
            return Err(CANCELLED.into());
        }
        Ok(())
    }
}
