use serde::Deserialize;

use super::notes::NotesContent;

/// The complete result of one AI run over a transcript.
#[derive(Debug, Deserialize)]
pub struct MeetingAnalysis {
    pub meeting_id: i64,
    pub model: String,
    pub notes: NotesContent,
    pub todos: Vec<AnalysisTodo>,
}

#[derive(Debug, Deserialize)]
pub struct AnalysisTodo {
    pub task: String,
    pub assigned_to: Option<String>,
    pub deadline: Option<String>,
    pub deadline_text: Option<String>,
    /// Required: the caller has to decide, so uncertain tasks are never passed off as certain.
    pub needs_review: bool,
    pub source_quote: Option<String>,
}
