use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Todo {
    pub id: i64,
    pub meeting_id: i64,
    pub task: String,
    pub assigned_to: Option<String>,
    pub deadline: Option<String>,
    pub status: String,
    pub created_at: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateTodo{
    pub meeting_id: i64,
    pub task: String,
    pub assigned_to: Option<String>,
    pub deadline: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateTodoStatus{
    pub id: i64,
    pub status: String,
}