//! Thin wrappers over `database`. Commands are marked `async` so Tauri runs them
//! off the main thread and the window stays responsive.

pub mod analysis;
pub mod meeting;
pub mod notes;
pub mod recording;
pub mod speech;
pub mod todo;
