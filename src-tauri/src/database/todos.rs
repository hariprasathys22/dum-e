use rusqlite::{Connection, Row, ToSql, params};

use super::{DbResult, clean, text};
use crate::models::todo::{CreateTodo, Todo, UpdateTodo};

const COLUMNS: &str = "id, meeting_id, task, assigned_to, deadline, deadline_text,
    status, source, needs_review, source_quote, created_at";

fn from_row(row: &Row) -> rusqlite::Result<Todo> {
    Ok(Todo {
        id: row.get(0)?,
        meeting_id: row.get(1)?,
        task: row.get(2)?,
        assigned_to: row.get(3)?,
        deadline: row.get(4)?,
        deadline_text: row.get(5)?,
        status: row.get(6)?,
        source: row.get(7)?,
        needs_review: row.get(8)?,
        source_quote: row.get(9)?,
        created_at: row.get(10)?,
    })
}

pub fn is_date(conn: &Connection, value: &str) -> DbResult<bool> {
    conn.query_row("SELECT date(?1) IS ?1", [value], |row| row.get(0))
        .map_err(text)
}

fn checked_date(conn: &Connection, deadline: Option<String>) -> DbResult<Option<String>> {
    let deadline = clean(deadline);
    if let Some(value) = &deadline
        && !is_date(conn, value)?
    {
        return Err(format!("\"{value}\" is not a date in the form YYYY-MM-DD."));
    }
    Ok(deadline)
}

fn checked_task(task: String) -> DbResult<String> {
    clean(Some(task)).ok_or_else(|| "Describe the task.".into())
}

pub fn create(conn: &Connection, todo: CreateTodo) -> DbResult<i64> {
    let exists: bool = conn
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM meetings WHERE id = ?1)",
            [todo.meeting_id],
            |row| row.get(0),
        )
        .map_err(text)?;
    if !exists {
        return Err("Meeting not found".into());
    }
    conn.execute(
        "INSERT INTO todos (meeting_id, task, assigned_to, deadline, deadline_text, status)
         VALUES (?1, ?2, ?3, ?4, ?5, 'pending')",
        params![
            todo.meeting_id,
            checked_task(todo.task)?,
            clean(todo.assigned_to),
            checked_date(conn, todo.deadline)?,
            clean(todo.deadline_text)
        ],
    )
    .map_err(text)?;
    Ok(conn.last_insert_rowid())
}

fn select(conn: &Connection, filter: &str, params: &[&dyn ToSql]) -> DbResult<Vec<Todo>> {
    conn.prepare(&format!(
        "SELECT {COLUMNS} FROM todos {filter} ORDER BY id DESC"
    ))
    .and_then(|mut stmt| stmt.query_map(params, from_row)?.collect())
    .map_err(text)
}

pub fn all(conn: &Connection) -> DbResult<Vec<Todo>> {
    select(conn, "", &[])
}

pub fn by_meeting(conn: &Connection, meeting_id: i64) -> DbResult<Vec<Todo>> {
    select(conn, "WHERE meeting_id = ?1", &[&meeting_id])
}

// Any change by the user counts as reviewing the task, and protects it from AI re-runs.

pub fn update(conn: &Connection, todo: UpdateTodo) -> DbResult<()> {
    let affected = conn
        .execute(
            "UPDATE todos SET task = ?1, assigned_to = ?2, deadline = ?3, deadline_text = ?4,
             needs_review = 0, edited = 1 WHERE id = ?5",
            params![
                checked_task(todo.task)?,
                clean(todo.assigned_to),
                checked_date(conn, todo.deadline)?,
                clean(todo.deadline_text),
                todo.id
            ],
        )
        .map_err(text)?;
    found(affected)
}

pub fn set_status(conn: &Connection, id: i64, status: &str) -> DbResult<()> {
    if !["pending", "in_progress", "completed"].contains(&status) {
        return Err("Invalid todo status".into());
    }
    let affected = conn
        .execute(
            "UPDATE todos SET status = ?1, needs_review = 0, edited = 1 WHERE id = ?2",
            params![status, id],
        )
        .map_err(text)?;
    found(affected)
}

pub fn confirm(conn: &Connection, id: i64) -> DbResult<()> {
    let affected = conn
        .execute(
            "UPDATE todos SET needs_review = 0, edited = 1 WHERE id = ?1",
            [id],
        )
        .map_err(text)?;
    found(affected)
}

pub fn delete(conn: &Connection, id: i64) -> DbResult<()> {
    found(
        conn.execute("DELETE FROM todos WHERE id = ?1", [id])
            .map_err(text)?,
    )
}

fn found(affected: usize) -> DbResult<()> {
    if affected == 0 {
        return Err("Todo not found".into());
    }
    Ok(())
}
