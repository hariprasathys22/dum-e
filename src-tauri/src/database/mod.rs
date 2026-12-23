mod connection;
mod migrations;

pub mod analysis;
pub mod meetings;
pub mod notes;
pub mod recordings;
pub mod todos;

#[cfg(test)]
mod tests;

pub use connection::Database;

/// Commands report failures to the frontend as plain text.
pub type DbResult<T> = Result<T, String>;

pub(crate) fn text(error: impl std::fmt::Display) -> String {
    error.to_string()
}

/// Trims optional input and treats blank text as missing.
pub(crate) fn clean(value: Option<String>) -> Option<String> {
    value
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}
