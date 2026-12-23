use rusqlite::{Connection, OptionalExtension, params};

use super::{DbResult, text};
use crate::models::notes::{MeetingNotes, NotesContent, SaveMeetingNotes};

pub fn get(conn: &Connection, meeting_id: i64) -> DbResult<Option<MeetingNotes>> {
    let row = conn
        .query_row(
            "SELECT id, summary, COALESCE(key_points, '[]'), COALESCE(decisions, '[]'),
             source, edited, suggested, created_at
             FROM meeting_notes WHERE meeting_id = ?1",
            [meeting_id],
            |row| {
                Ok((
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, Option<String>>(6)?,
                    MeetingNotes {
                        id: row.get(0)?,
                        meeting_id,
                        summary: row.get(1)?,
                        key_points: Vec::new(),
                        decisions: Vec::new(),
                        source: row.get(4)?,
                        edited: row.get(5)?,
                        suggested: None,
                        created_at: row.get(7)?,
                    },
                ))
            },
        )
        .optional()
        .map_err(text)?;

    let Some((key_points, decisions, suggested, mut notes)) = row else {
        return Ok(None);
    };
    notes.key_points = serde_json::from_str(&key_points).map_err(text)?;
    notes.decisions = serde_json::from_str(&decisions).map_err(text)?;
    notes.suggested = suggested
        .map(|json| serde_json::from_str(&json))
        .transpose()
        .map_err(text)?;
    Ok(Some(notes))
}

/// Saves what the user typed. AI-written notes stay marked as AI, but edited.
pub fn save_by_user(conn: &Connection, notes: SaveMeetingNotes) -> DbResult<()> {
    conn.execute(
        "INSERT INTO meeting_notes (meeting_id, summary, key_points, decisions, source, edited)
         VALUES (?1, ?2, ?3, ?4, 'manual', 1)
         ON CONFLICT(meeting_id) DO UPDATE SET
             summary = excluded.summary,
             key_points = excluded.key_points,
             decisions = excluded.decisions,
             edited = 1",
        params![
            notes.meeting_id,
            notes.summary,
            serde_json::to_string(&notes.key_points).map_err(text)?,
            serde_json::to_string(&notes.decisions).map_err(text)?
        ],
    )
    .map_err(text)?;
    Ok(())
}

fn replace_with_ai(conn: &Connection, meeting_id: i64, content: &NotesContent) -> DbResult<()> {
    conn.execute(
        "INSERT INTO meeting_notes (meeting_id, summary, key_points, decisions, source, edited)
         VALUES (?1, ?2, ?3, ?4, 'ai', 0)
         ON CONFLICT(meeting_id) DO UPDATE SET
             summary = excluded.summary,
             key_points = excluded.key_points,
             decisions = excluded.decisions,
             source = 'ai', edited = 0, suggested = NULL",
        params![
            meeting_id,
            content.summary,
            serde_json::to_string(&content.key_points).map_err(text)?,
            serde_json::to_string(&content.decisions).map_err(text)?
        ],
    )
    .map_err(text)?;
    Ok(())
}

/// Saves AI notes. If the user has written or edited notes, theirs stay in place
/// and the new version waits as a suggestion.
pub fn save_by_ai(conn: &Connection, meeting_id: i64, content: &NotesContent) -> DbResult<()> {
    match get(conn, meeting_id)? {
        Some(current) if current.edited => {
            conn.execute(
                "UPDATE meeting_notes SET suggested = ?1 WHERE meeting_id = ?2",
                params![serde_json::to_string(content).map_err(text)?, meeting_id],
            )
            .map_err(text)?;
            Ok(())
        }
        _ => replace_with_ai(conn, meeting_id, content),
    }
}

pub fn resolve_suggestion(conn: &Connection, meeting_id: i64, accept: bool) -> DbResult<()> {
    let suggested = get(conn, meeting_id)?
        .and_then(|notes| notes.suggested)
        .ok_or("There are no suggested notes for this meeting.")?;
    if accept {
        return replace_with_ai(conn, meeting_id, &suggested);
    }
    conn.execute(
        "UPDATE meeting_notes SET suggested = NULL WHERE meeting_id = ?1",
        [meeting_id],
    )
    .map_err(text)?;
    Ok(())
}
