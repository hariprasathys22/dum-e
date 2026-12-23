use crate::audio::recorder::Recorder;
use crate::database::{Database, DbResult, meetings};
use crate::models::meeting::{ImportResult, ImportTeamsMeeting, Meeting, MeetingInput};
use crate::speech::transcriber::Transcriber;
use tauri::State;

#[tauri::command(async)]
pub fn create_meeting(
    db: State<'_, Database>,
    meeting: MeetingInput,
) -> DbResult<i64> {
    meetings::create(&*db.lock()?, meeting)
}

#[tauri::command(async)]
pub fn update_meeting(
    db: State<'_, Database>,
    id: i64,
    meeting: MeetingInput,
) -> DbResult<()> {
    meetings::update(&*db.lock()?, id, meeting)
}

#[tauri::command(async)]
pub fn delete_meeting(
    db: State<'_, Database>,
    recorder: State<'_, Recorder>,
    transcriber: State<'_, Transcriber>,
    id: i64,
) -> DbResult<()> {
    transcriber.ensure_not_transcribing()?;
    recorder.delete_meeting(&db, id)
}

#[tauri::command(async)]
pub fn get_meetings(
    db: State<'_, Database>,
) -> DbResult<Vec<Meeting>> {
    meetings::all(&*db.lock()?)
}

#[tauri::command(async)]
pub fn get_meeting_by_id(
    db: State<'_, Database>,
    id: i64,
) -> DbResult<Option<Meeting>> {
    meetings::by_id(&*db.lock()?, id)
}

#[tauri::command(async)]
pub fn save_transcript(
    db: State<'_, Database>,
    meeting_id: i64,
    transcript: String,
) -> DbResult<()> {
    meetings::save_transcript(&*db.lock()?, meeting_id, &transcript)
}

#[tauri::command(async)]
pub fn save_transcript_correction(
    db: State<'_, Database>,
    meeting_id: i64,
    corrected: Option<String>,
) -> DbResult<()> {
    meetings::save_correction(&*db.lock()?, meeting_id, corrected)
}

#[tauri::command(async)]
pub fn import_teams_meeting(
    db: State<'_, Database>,
    import: ImportTeamsMeeting,
) -> DbResult<ImportResult> {
    meetings::import_teams(&mut *db.lock()?, import)
}
