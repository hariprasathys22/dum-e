use rusqlite::{Connection, OptionalExtension, Row, params};

use super::{DbResult, clean, text};
use crate::models::meeting::{ImportResult, ImportTeamsMeeting, Meeting, MeetingInput};

const COLUMNS: &str = "id, title, organizer, meeting_date, start_time, end_time,
    starts_at, ends_at, transcript, transcript_corrected, processing_status,
    processing_error, processed_model, processed_at, teams_meeting_id,
    teams_transcript_id, created_at";

fn from_row(row: &Row) -> rusqlite::Result<Meeting> {
    Ok(Meeting {
        id: row.get(0)?,
        title: row.get(1)?,
        organizer: row.get(2)?,
        meeting_date: row.get(3)?,
        start_time: row.get(4)?,
        end_time: row.get(5)?,
        starts_at: row.get(6)?,
        ends_at: row.get(7)?,
        transcript: row.get(8)?,
        transcript_corrected: row.get(9)?,
        processing_status: row.get(10)?,
        processing_error: row.get(11)?,
        processed_model: row.get(12)?,
        processed_at: row.get(13)?,
        teams_meeting_id: row.get(14)?,
        teams_transcript_id: row.get(15)?,
        created_at: row.get(16)?,
    })
}

/// Converts a timestamp with an explicit offset to `YYYY-MM-DDTHH:MM:SSZ`.
fn to_utc(conn: &Connection, value: Option<String>) -> DbResult<Option<String>> {
    let Some(value) = clean(value) else {
        return Ok(None);
    };
    let invalid = || format!("Invalid time \"{value}\". Expected a date and time with a time zone.");
    let time = value.split_once('T').ok_or_else(invalid)?.1;
    if !time.ends_with('Z') && !time.contains(['+', '-']) {
        return Err(invalid());
    }
    conn.query_row(
        "SELECT strftime('%Y-%m-%dT%H:%M:%SZ', ?1)",
        [&value],
        |row| row.get::<_, Option<String>>(0),
    )
    .map_err(text)?
    .ok_or_else(invalid)
    .map(Some)
}

fn validate(conn: &Connection, input: MeetingInput) -> DbResult<MeetingInput> {
    let title = input.title.trim().to_string();
    if title.is_empty() {
        return Err("Enter a meeting title.".into());
    }
    let starts_at = to_utc(conn, input.starts_at)?;
    let ends_at = to_utc(conn, input.ends_at)?;
    if starts_at.is_none() && ends_at.is_some() {
        return Err("A meeting with an end time needs a start time.".into());
    }
    // A meeting has a UTC start or loose local fields, never both, so they cannot disagree.
    let local = |value| if starts_at.is_some() { None } else { clean(value) };
    Ok(MeetingInput {
        title,
        organizer: clean(input.organizer),
        meeting_date: local(input.meeting_date),
        start_time: local(input.start_time),
        end_time: local(input.end_time),
        starts_at,
        ends_at,
    })
}

pub fn create(conn: &Connection, input: MeetingInput) -> DbResult<i64> {
    let m = validate(conn, input)?;
    conn.execute(
        "INSERT INTO meetings
         (title, organizer, meeting_date, start_time, end_time, starts_at, ends_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            m.title, m.organizer, m.meeting_date, m.start_time, m.end_time, m.starts_at, m.ends_at
        ],
    )
    .map_err(text)?;
    Ok(conn.last_insert_rowid())
}

pub fn update(conn: &Connection, id: i64, input: MeetingInput) -> DbResult<()> {
    let m = validate(conn, input)?;
    let affected = conn
        .execute(
            "UPDATE meetings SET title = ?1, organizer = ?2, meeting_date = ?3,
             start_time = ?4, end_time = ?5, starts_at = ?6, ends_at = ?7 WHERE id = ?8",
            params![
                m.title, m.organizer, m.meeting_date, m.start_time, m.end_time, m.starts_at,
                m.ends_at, id
            ],
        )
        .map_err(text)?;
    found(affected)
}

/// Closes a meeting that was started by recording it. Older meetings are left alone.
pub fn set_end_if_missing(conn: &Connection, id: i64) -> DbResult<()> {
    conn.execute(
        "UPDATE meetings SET ends_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
         WHERE id = ?1 AND ends_at IS NULL
           AND julianday('now') - julianday(starts_at) BETWEEN 0 AND 1",
        [id],
    )
    .map_err(text)?;
    Ok(())
}

/// Notes and tasks go with the meeting through ON DELETE CASCADE.
pub fn delete(conn: &Connection, id: i64) -> DbResult<()> {
    found(
        conn.execute("DELETE FROM meetings WHERE id = ?1", [id])
            .map_err(text)?,
    )
}

pub fn all(conn: &Connection) -> DbResult<Vec<Meeting>> {
    conn.prepare(&format!("SELECT {COLUMNS} FROM meetings ORDER BY id DESC"))
        .and_then(|mut stmt| stmt.query_map([], from_row)?.collect())
        .map_err(text)
}

pub fn by_id(conn: &Connection, id: i64) -> DbResult<Option<Meeting>> {
    conn.query_row(
        &format!("SELECT {COLUMNS} FROM meetings WHERE id = ?1"),
        [id],
        from_row,
    )
    .optional()
    .map_err(text)
}

/// Stores the original transcript once. Later changes go through `save_correction`.
pub fn save_transcript(conn: &Connection, id: i64, transcript: &str) -> DbResult<()> {
    if transcript.trim().is_empty() {
        return Err("The transcript is empty.".into());
    }
    let affected = conn
        .execute(
            "UPDATE meetings SET transcript = ?1
             WHERE id = ?2 AND (transcript IS NULL OR transcript = '')",
            params![transcript, id],
        )
        .map_err(text)?;
    if affected == 0 && by_id(conn, id)?.is_some() {
        return Err("This meeting already has an original transcript.".into());
    }
    found(affected)
}

/// Saves a corrected copy, or removes it when `corrected` is None.
pub fn save_correction(conn: &Connection, id: i64, corrected: Option<String>) -> DbResult<()> {
    let meeting = by_id(conn, id)?.ok_or("Meeting not found")?;
    if meeting.transcript.is_none() {
        return Err("Add the original transcript first.".into());
    }
    let corrected = corrected
        .filter(|c| !c.trim().is_empty())
        .filter(|c| Some(c) != meeting.transcript.as_ref());
    conn.execute(
        "UPDATE meetings SET transcript_corrected = ?1 WHERE id = ?2",
        params![corrected, id],
    )
    .map_err(text)?;
    Ok(())
}

/// Marks a run as started, failed or reset. Only a saved analysis can mark it completed.
pub fn set_processing(
    conn: &Connection,
    id: i64,
    status: &str,
    error: Option<String>,
) -> DbResult<()> {
    if !["not_processed", "processing", "failed"].contains(&status) {
        return Err("Invalid processing status".into());
    }
    let error = if status == "failed" { clean(error) } else { None };
    let affected = conn
        .execute(
            "UPDATE meetings SET processing_status = ?1, processing_error = ?2
             WHERE id = ?3 AND NOT (?1 = 'processing' AND processing_status = 'processing')",
            params![status, error, id],
        )
        .map_err(text)?;
    if affected == 0 && by_id(conn, id)?.is_some() {
        return Err("This meeting is already being analysed.".into());
    }
    found(affected)
}

/// Adds a Teams meeting with its transcript, or returns the one already imported.
pub fn import_teams(conn: &mut Connection, input: ImportTeamsMeeting) -> DbResult<ImportResult> {
    let meeting_id = clean(Some(input.teams_meeting_id)).ok_or("Missing Teams meeting ID")?;
    let transcript_id =
        clean(Some(input.teams_transcript_id)).ok_or("Missing Teams transcript ID")?;

    let tx = conn.transaction().map_err(text)?;
    let existing = tx
        .query_row(
            "SELECT id FROM meetings WHERE teams_meeting_id = ?1 AND teams_transcript_id = ?2",
            [&meeting_id, &transcript_id],
            |row| row.get(0),
        )
        .optional()
        .map_err(text)?;
    if let Some(id) = existing {
        return Ok(ImportResult { id, created: false });
    }

    let id = create(&tx, input.meeting)?;
    save_transcript(&tx, id, &input.transcript)?;
    tx.execute(
        "UPDATE meetings SET teams_meeting_id = ?1, teams_transcript_id = ?2 WHERE id = ?3",
        params![meeting_id, transcript_id, id],
    )
    .map_err(text)?;
    tx.commit().map_err(text)?;
    Ok(ImportResult { id, created: true })
}

fn found(affected: usize) -> DbResult<()> {
    if affected == 0 {
        return Err("Meeting not found".into());
    }
    Ok(())
}
