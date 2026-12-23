use crate::database::{Database, DbResult, notes as store};
use crate::models::notes::{MeetingNotes, SaveMeetingNotes};
use tauri::State;

#[tauri::command(async)]
pub fn save_meeting_notes(
    db: State<'_, Database>,
    notes: SaveMeetingNotes,
) -> DbResult<()> {
    store::save_by_user(&*db.lock()?, notes)
}

#[tauri::command(async)]
pub fn get_meeting_notes(
    db: State<'_, Database>,
    meeting_id: i64,
) -> DbResult<Option<MeetingNotes>> {
    store::get(&*db.lock()?, meeting_id)
}

#[tauri::command(async)]
pub fn resolve_suggested_notes(
    db: State<'_, Database>,
    meeting_id: i64,
    accept: bool,
) -> DbResult<()> {
    store::resolve_suggestion(&*db.lock()?, meeting_id, accept)
}
