use crate::database::Database;
use crate::models::notes::{MeetingNotes, SaveMeetingNotes};
use rusqlite::params;
use tauri::State;

#[tauri::command]
pub fn save_meeting_notes(
    db: State<'_, Database>,
    notes: SaveMeetingNotes,
) -> Result<(), String> {
    let conn = db.connection.lock().map_err(|e| e.to_string())?;
    let key_points = serde_json::to_string(&notes.key_points).map_err(|e| e.to_string())?;
    let decisions = serde_json::to_string(&notes.decisions).map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO meeting_notes
        (meeting_id, summary, key_points, decisions)
        VALUES (?1, ?2, ?3, ?4)
        ON CONFLICT(meeting_id) DO UPDATE SET
            summary = excluded.summary,
            key_points = excluded.key_points,
            decisions = excluded.decisions",
        params![
            notes.meeting_id,
            notes.summary,
            key_points,
            decisions
        ],
    ).map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
pub fn get_meeting_notes(
    db: State<'_, Database>,
    meeting_id: i64,
) -> Result<Option<MeetingNotes>, String> {
    let conn = db.connection.lock().map_err(|e| e.to_string())?;
    let result = conn.query_row(
        "SELECT id, meeting_id, summary, key_points,
         decisions, created_at
         FROM meeting_notes WHERE meeting_id = ?1",
        [meeting_id],
        |row| {
            let key_points_json: String = row.get(3)?;
            let decisions_json: String = row.get(4)?;

            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, Option<String>>(2)?,
                key_points_json,
                decisions_json,
                row.get::<_, Option<String>>(5)?,
            ))
        },
    );
    match result {
        Ok((id, meeting_id, summary, key_points, decisions, created_at)) => {
            Ok(Some(MeetingNotes {
                id, meeting_id, summary, key_points: serde_json::from_str(&key_points).map_err(|e| e.to_string())?,
                decisions: serde_json::from_str(&decisions).map_err(|e| e.to_string())?,
                created_at,
            }))
        }
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}
