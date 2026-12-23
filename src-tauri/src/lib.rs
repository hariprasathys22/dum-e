// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/

mod audio;
mod database;
mod models;
mod speech;
mod commands;

use audio::recorder::Recorder;
use speech::transcriber::Transcriber;
use tauri::Manager;
use database::Database;

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app|{
            let app_data_dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&app_data_dir)?;
            let database_path = app_data_dir.join("meetings.db");
            let database = Database::new(&database_path)?;
            let recorder = Recorder::new(app_data_dir.join("recordings"), &*database.lock()?)?;
            app.manage(database);
            app.manage(recorder);
            app.manage(Transcriber::new(app_data_dir.join("whisper")));
            println!("Database initialized: {:?}", database_path);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![greet, 
            commands::meeting::create_meeting,
            commands::meeting::update_meeting,
            commands::meeting::delete_meeting,
            commands::meeting::get_meetings,
            commands::meeting::get_meeting_by_id,
            commands::meeting::save_transcript,
            commands::meeting::save_transcript_correction,
            commands::meeting::import_teams_meeting,
            commands::todo::create_todo,
            commands::todo::get_all_todos,
            commands::todo::get_todos_by_meeting,
            commands::todo::update_todo,
            commands::todo::update_todo_status,
            commands::todo::confirm_todo,
            commands::todo::delete_todo,
            commands::notes::save_meeting_notes,
            commands::notes::get_meeting_notes,
            commands::notes::resolve_suggested_notes,
            commands::recording::start_recording,
            commands::recording::stop_recording,
            commands::recording::get_recording_status,
            commands::recording::get_recordings,
            commands::recording::delete_recording,
            commands::speech::get_speech_status,
            commands::speech::set_up_speech,
            commands::speech::transcribe_meeting,
            commands::speech::cancel_speech_job,
            commands::analysis::set_processing_status,
            commands::analysis::save_meeting_analysis,
            ])
        .build(tauri::generate_context!())
        .expect("error while running tauri application")
        .run(|app, event| {
            // Closing the window during a meeting still saves the recording.
            if let tauri::RunEvent::Exit = event {
                if let Err(e) = app.state::<Recorder>().stop(&app.state::<Database>()) {
                    eprintln!("Could not finish the recording: {e}");
                }
                app.state::<Transcriber>().shut_down();
            }
        });
}
