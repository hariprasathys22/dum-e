use crate::audio::recorder::Recorder;
use crate::database::{Database, DbResult, recordings};
use crate::models::recording::{Recording, RecordingStatus};
use crate::speech::transcriber::Transcriber;
use tauri::State;

#[tauri::command(async)]
pub fn start_recording(
    db: State<'_, Database>,
    recorder: State<'_, Recorder>,
    transcriber: State<'_, Transcriber>,
    meeting_id: i64,
    microphone: bool,
) -> DbResult<i64> {
    transcriber.ensure_not_transcribing()?;
    recorder.start(&db, meeting_id, microphone)
}

#[tauri::command(async)]
pub fn stop_recording(
    db: State<'_, Database>,
    recorder: State<'_, Recorder>,
) -> DbResult<Option<i64>> {
    recorder.stop(&db)
}

#[tauri::command(async)]
pub fn get_recording_status(recorder: State<'_, Recorder>) -> DbResult<Option<RecordingStatus>> {
    recorder.status()
}

#[tauri::command(async)]
pub fn get_recordings(db: State<'_, Database>, meeting_id: i64) -> DbResult<Vec<Recording>> {
    recordings::by_meeting(&*db.lock()?, meeting_id)
}

#[tauri::command(async)]
pub fn delete_recording(
    db: State<'_, Database>,
    recorder: State<'_, Recorder>,
    transcriber: State<'_, Transcriber>,
    id: i64,
) -> DbResult<()> {
    transcriber.ensure_not_transcribing()?;
    recorder.delete_recording(&db, id)
}
