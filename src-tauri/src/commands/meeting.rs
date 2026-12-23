
use crate::database::Database;
use crate::models::meeting::{CreateMeeting, Meeting};
use rusqlite::OptionalExtension;
use rusqlite::params;
use tauri::State;

#[tauri::command]
pub fn create_meeting(
    db: State<'_, Database>,
    meeting: CreateMeeting,
) -> Result<i64, String> {
    let conn = db.connection.lock().map_err(|e| e.to_string())?;

    conn.execute(
        "INSERT INTO meetings
        (title, organizer, meeting_date, start_time, end_time)
        VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            meeting.title,
            meeting.organizer,
            meeting.meeting_date,
            meeting.start_time,
            meeting.end_time
        ],
    )
    .map_err(|e| e.to_string())?;

    Ok(conn.last_insert_rowid())
}

#[tauri::command]
pub fn get_meetings(
    db: State<'_, Database>,
) -> Result<Vec<Meeting>, String> {
    let conn = db.connection.lock().map_err(|e| e.to_string())?;

    let mut stmt = conn.prepare(
        "SELECT id, title, organizer, meeting_date,
         start_time, end_time, transcript, created_at
         FROM meetings ORDER BY id DESC"
    ).map_err(|e| e.to_string())?;

    let meetings = stmt.query_map([], |row| {
        Ok(Meeting {
            id: row.get(0)?,
            title: row.get(1)?,
            organizer: row.get(2)?,
            meeting_date: row.get(3)?,
            start_time: row.get(4)?,
            end_time: row.get(5)?,
            transcript: row.get(6)?,
            created_at: row.get(7)?,
        })
    }).map_err(|e| e.to_string())?
      .collect::<Result<Vec<_>, _>>()
      .map_err(|e| e.to_string())?;

    Ok(meetings)
}

#[tauri::command]
pub fn get_meeting_by_id(
    db: State<'_, Database>,
    id: i64,
) -> Result<Option<Meeting>, String> {
    let conn = db.connection.lock().map_err(|e| e.to_string())?;

    conn.query_row(
        "SELECT id, title, organizer, meeting_date,
         start_time, end_time, transcript, created_at
         FROM meetings WHERE id = ?1",
        [id],
        |row| {
            Ok(Meeting {
                id: row.get(0)?,
                title: row.get(1)?,
                organizer: row.get(2)?,
                meeting_date: row.get(3)?,
                start_time: row.get(4)?,
                end_time: row.get(5)?,
                transcript: row.get(6)?,
                created_at: row.get(7)?,
            })
        },
    )
    .optional()
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn save_transcript(
    db: State<'_, Database>,
    meeting_id: i64,
    transcript: String,
) -> Result<(), String> {
    let conn = db.connection.lock().map_err(|e| e.to_string())?;

    let affected = conn.execute(
        "UPDATE meetings SET transcript = ?1 WHERE id = ?2",
        params![transcript, meeting_id],
    ).map_err(|e| e.to_string())?;

    if affected == 0 {
        return Err("Meeting not found".to_string());
    }

    Ok(())
}
