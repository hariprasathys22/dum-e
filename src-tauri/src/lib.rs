// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/

mod database;
mod models;
mod commands;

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
            app.manage(database);
            println!("Database initialized: {:?}", database_path);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![greet, 
            commands::meeting::create_meeting,
            commands::meeting::get_meetings,
            commands::meeting::get_meeting_by_id,
            commands::meeting::save_transcript,
            commands::todo::create_todo,
            commands::todo::get_all_todos,
            commands::todo::get_todos_by_meeting,
            commands::todo::update_todo_status,
            commands::todo::delete_todo,
            commands::notes::save_meeting_notes,
            commands::notes::get_meeting_notes,
            ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
