use crate::database::{Database, DbResult, analysis as store, meetings};
use crate::models::analysis::MeetingAnalysis;
use tauri::State;

#[tauri::command(async)]
pub fn set_processing_status(
    db: State<'_, Database>,
    meeting_id: i64,
    status: String,
    error: Option<String>,
) -> DbResult<()> {
    meetings::set_processing(&*db.lock()?, meeting_id, &status, error)
}

#[tauri::command(async)]
pub fn save_meeting_analysis(
    db: State<'_, Database>,
    analysis: MeetingAnalysis,
) -> DbResult<()> {
    store::save(&mut *db.lock()?, analysis)
}
