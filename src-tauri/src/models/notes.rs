use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NotesContent {
    pub summary: Option<String>,
    pub key_points: Vec<String>,
    pub decisions: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MeetingNotes {
    pub id: i64,
    pub meeting_id: i64,
    pub summary: Option<String>,
    pub key_points: Vec<String>,
    pub decisions: Vec<String>,
    /// "manual" or "ai".
    pub source: String,
    pub edited: bool,
    /// Newer AI notes held back because the user has edited the current ones.
    pub suggested: Option<NotesContent>,
    pub created_at: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct SaveMeetingNotes {
    pub meeting_id: i64,
    pub summary: Option<String>,
    pub key_points: Vec<String>,
    pub decisions: Vec<String>,
}
