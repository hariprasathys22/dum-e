use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct MeetingNotes {
    pub id: i64,
    pub meeting_id: i64,
    pub summary: Option<String>,
    pub key_points: Vec<String>,
    pub decisions: Vec<String>,
    pub created_at: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct SaveMeetingNotes {
    pub meeting_id: i64,
    pub summary: Option<String>,
    pub key_points: Vec<String>,
    pub decisions: Vec<String>,
}