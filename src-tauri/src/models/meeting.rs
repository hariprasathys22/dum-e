use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Meeting {
    pub id: i64,
    pub title: String,
    pub organizer: Option<String>,
    /// Local date and times, used only when `starts_at` is unknown.
    pub meeting_date: Option<String>,
    pub start_time: Option<String>,
    pub end_time: Option<String>,
    /// UTC, as YYYY-MM-DDTHH:MM:SSZ.
    pub starts_at: Option<String>,
    pub ends_at: Option<String>,
    /// The original transcript, never changed after it is saved.
    pub transcript: Option<String>,
    pub transcript_corrected: Option<String>,
    pub processing_status: String,
    pub processing_error: Option<String>,
    pub processed_model: Option<String>,
    pub processed_at: Option<String>,
    pub teams_meeting_id: Option<String>,
    pub teams_transcript_id: Option<String>,
    pub created_at: Option<String>,
}

/// The details a user can enter or edit.
#[derive(Debug, Deserialize)]
pub struct MeetingInput {
    pub title: String,
    pub organizer: Option<String>,
    pub meeting_date: Option<String>,
    pub start_time: Option<String>,
    pub end_time: Option<String>,
    pub starts_at: Option<String>,
    pub ends_at: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ImportTeamsMeeting {
    pub meeting: MeetingInput,
    pub teams_meeting_id: String,
    pub teams_transcript_id: String,
    pub transcript: String,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct ImportResult {
    pub id: i64,
    /// False when this transcript had already been imported.
    pub created: bool,
}
