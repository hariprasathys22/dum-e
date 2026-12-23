use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Todo {
    pub id: i64,
    pub meeting_id: i64,
    pub task: String,
    pub assigned_to: Option<String>,
    /// YYYY-MM-DD, only when the date is clear.
    pub deadline: Option<String>,
    /// The original wording, such as "next Friday".
    pub deadline_text: Option<String>,
    pub status: String,
    /// "manual" or "ai".
    pub source: String,
    pub needs_review: bool,
    /// The part of the transcript the task came from.
    pub source_quote: Option<String>,
    pub created_at: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateTodo {
    pub meeting_id: i64,
    pub task: String,
    pub assigned_to: Option<String>,
    pub deadline: Option<String>,
    pub deadline_text: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateTodo {
    pub id: i64,
    pub task: String,
    pub assigned_to: Option<String>,
    pub deadline: Option<String>,
    pub deadline_text: Option<String>,
}
