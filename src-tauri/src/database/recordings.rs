use rusqlite::{Connection, params};

use super::{DbResult, text};
use crate::models::recording::Recording;

pub fn create(conn: &Connection, meeting_id: i64, has_microphone: bool) -> DbResult<i64> {
    conn.execute(
        "INSERT INTO recordings (meeting_id, has_microphone, started_at, status)
         VALUES (?1, ?2, strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), 'recording')",
        params![meeting_id, has_microphone],
    )
    .map_err(text)?;
    Ok(conn.last_insert_rowid())
}

pub fn finish(conn: &Connection, id: i64, seconds: Option<i64>, status: &str) -> DbResult<()> {
    conn.execute(
        "UPDATE recordings SET status = ?1, duration_seconds = ?2 WHERE id = ?3",
        params![status, seconds, id],
    )
    .map_err(text)?;
    Ok(())
}

pub fn unfinished(conn: &Connection) -> DbResult<Vec<i64>> {
    conn.prepare("SELECT id FROM recordings WHERE status = 'recording'")
        .and_then(|mut stmt| stmt.query_map([], |row| row.get(0))?.collect())
        .map_err(text)
}

pub fn by_meeting(conn: &Connection, meeting_id: i64) -> DbResult<Vec<Recording>> {
    conn.prepare(
        "SELECT id, meeting_id, has_microphone, started_at, duration_seconds, status
         FROM recordings WHERE meeting_id = ?1 ORDER BY id",
    )
    .and_then(|mut stmt| {
        stmt.query_map([meeting_id], |row| {
            Ok(Recording {
                id: row.get(0)?,
                meeting_id: row.get(1)?,
                has_microphone: row.get(2)?,
                started_at: row.get(3)?,
                duration_seconds: row.get(4)?,
                status: row.get(5)?,
            })
        })?
        .collect()
    })
    .map_err(text)
}

/// Finished recordings, each with its start in seconds after the first one's start.
pub fn with_offsets(conn: &Connection, meeting_id: i64) -> DbResult<Vec<(i64, f64)>> {
    conn.prepare(
        "SELECT id, CAST(strftime('%s', started_at) AS REAL)
             - MIN(CAST(strftime('%s', started_at) AS REAL)) OVER ()
         FROM recordings WHERE meeting_id = ?1 AND status != 'recording' ORDER BY id",
    )
    .and_then(|mut stmt| {
        stmt.query_map([meeting_id], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect()
    })
    .map_err(text)
}

pub fn delete(conn: &Connection, id: i64) -> DbResult<()> {
    let affected = conn
        .execute("DELETE FROM recordings WHERE id = ?1", [id])
        .map_err(text)?;
    if affected == 0 {
        return Err("Recording not found".into());
    }
    Ok(())
}
