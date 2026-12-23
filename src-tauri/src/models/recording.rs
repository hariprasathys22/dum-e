use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct Recording {
    pub id: i64,
    pub meeting_id: i64,
    pub has_microphone: bool,
    pub started_at: String,
    pub duration_seconds: Option<i64>,
    /// "recording", "recorded" or "interrupted".
    pub status: String,
}

#[derive(Debug, Serialize)]
pub struct RecordingStatus {
    pub recording_id: i64,
    pub meeting_id: i64,
    pub elapsed_seconds: u64,
    pub system_level: f32,
    /// None when the microphone is not being recorded.
    pub microphone_level: Option<f32>,
    pub problem: Option<String>,
}
