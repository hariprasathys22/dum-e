use crate::database::DbResult;
use crate::models::speech::SpeechStatus;
use crate::speech::transcriber::Transcriber;
use tauri::{AppHandle, State};

#[tauri::command(async)]
pub fn get_speech_status(transcriber: State<'_, Transcriber>) -> DbResult<SpeechStatus> {
    transcriber.status()
}

#[tauri::command(async)]
pub fn set_up_speech(app: AppHandle) -> DbResult<()> {
    Transcriber::start(&app, None)
}

#[tauri::command(async)]
pub fn transcribe_meeting(app: AppHandle, meeting_id: i64) -> DbResult<()> {
    Transcriber::start(&app, Some(meeting_id))
}

#[tauri::command(async)]
pub fn cancel_speech_job(transcriber: State<'_, Transcriber>) -> DbResult<()> {
    transcriber.cancel()
}
