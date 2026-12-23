use serde::{Serialize, Deserialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Meeting {
    pub id: i64,
    pub title: String, 
    pub organizer: Option<String>,
    pub meeting_date: Option<String>,
    pub start_time: Option<String>,
    pub end_time: Option<String>,
    pub transcript: Option<String>,
    pub created_at: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateMeeting {
    pub title: String, 
    pub organizer: Option<String>,
    pub meeting_date: Option<String>,
    pub start_time: Option<String>,
    pub end_time: Option<String>,
}


