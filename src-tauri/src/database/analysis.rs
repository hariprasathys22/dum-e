use rusqlite::{Connection, params};
use std::collections::HashSet;

use super::{DbResult, clean, notes, text, todos};
use crate::models::analysis::MeetingAnalysis;

fn key(task: &str) -> String {
    task.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// Saves a complete AI result, or nothing at all.
///
/// Re-running is safe: AI tasks the user never touched are replaced, everything else is
/// kept, and a task that matches a kept one is not added again.
pub fn save(conn: &mut Connection, analysis: MeetingAnalysis) -> DbResult<()> {
    let id = analysis.meeting_id;
    let tx = conn.transaction().map_err(text)?;

    let affected = tx
        .execute(
            "UPDATE meetings SET processing_status = 'completed', processing_error = NULL,
             processed_model = ?1, processed_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
             WHERE id = ?2",
            params![analysis.model, id],
        )
        .map_err(text)?;
    if affected == 0 {
        return Err("Meeting not found".into());
    }

    notes::save_by_ai(&tx, id, &analysis.notes)?;

    tx.execute(
        "DELETE FROM todos WHERE meeting_id = ?1 AND source = 'ai' AND edited = 0",
        [id],
    )
    .map_err(text)?;
    let kept: Vec<(String, Option<String>)> = tx
        .prepare("SELECT task, ai_task FROM todos WHERE meeting_id = ?1")
        .and_then(|mut stmt| {
            stmt.query_map([id], |row| Ok((row.get(0)?, row.get(1)?)))?
                .collect()
        })
        .map_err(text)?;
    let mut seen: HashSet<String> = kept
        .into_iter()
        .flat_map(|(task, ai_task)| [Some(task), ai_task])
        .flatten()
        .map(|task| key(&task))
        .collect();

    for todo in analysis.todos {
        let Some(task) = clean(Some(todo.task)) else {
            continue;
        };
        if !seen.insert(key(&task)) {
            continue;
        }
        // Models may put wording such as "next Friday" in the date field: keep it as text.
        let (mut deadline, mut wording) = (clean(todo.deadline), clean(todo.deadline_text));
        if let Some(value) = &deadline
            && !todos::is_date(&tx, value)?
        {
            wording = wording.or(deadline);
            deadline = None;
        }
        tx.execute(
            "INSERT INTO todos (meeting_id, task, ai_task, assigned_to, deadline, deadline_text,
             status, source, needs_review, source_quote)
             VALUES (?1, ?2, ?2, ?3, ?4, ?5, 'pending', 'ai', ?6, ?7)",
            params![
                id,
                task,
                clean(todo.assigned_to),
                deadline,
                wording,
                todo.needs_review,
                clean(todo.source_quote)
            ],
        )
        .map_err(text)?;
    }
    tx.commit().map_err(text)
}
