use crate::database::Database;
use crate::models::todo::{CreateTodo, Todo};
use rusqlite::params;
use tauri::State;

#[tauri::command]
pub fn create_todo(
    db: State<'_, Database>,
    todo: CreateTodo
) -> Result<i64, String> {
    let conn = db.connection.lock().map_err(|e| e.to_string())?;
    let meeting_exists: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM meetings WHERE id = ?1)",
        [todo.meeting_id],
        |row| row.get(0),
    ).map_err(|e| e.to_string())?;
    if !meeting_exists {
        return Err("Meeting not found".to_string());
    }

    conn.execute(
        "INSERT INTO todos (meeting_id, task, assigned_to, deadline)
         VALUES (?1, ?2, ?3, ?4)",
        params![
            todo.meeting_id,
            todo.task,
            todo.assigned_to,
            todo.deadline
        ],
    ).map_err(|e| e.to_string())?;
    Ok(conn.last_insert_rowid())
}

#[tauri::command]
pub fn get_all_todos(
    db: State<'_, Database>
) -> Result<Vec<Todo>, String> {
    let conn = db.connection.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare(
        "SELECT id, meeting_id, task, assigned_to,
         deadline, status, created_at
         FROM todos ORDER BY id DESC"
    ).map_err(|e| e.to_string())?;
    let todos = stmt.query_map([], |row| {
        Ok(Todo {
            id: row.get(0)?,
            meeting_id: row.get(1)?,
            task: row.get(2)?,
            assigned_to: row.get(3)?,
            deadline: row.get(4)?,
            status: row.get(5)?,
            created_at: row.get(6)?,
        })
    }).map_err(|e| e.to_string())?
      .collect::<Result<Vec<_>, _>>()
      .map_err(|e| e.to_string())?;
    Ok(todos)
}

#[tauri::command]
pub fn get_todos_by_meeting(
    db: State<'_, Database>,
    meeting_id: i64,
) -> Result<Vec<Todo>, String>{
    let conn = db.connection.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare(
        "SELECT id, meeting_id, task, assigned_to,
         deadline, status, created_at
         FROM todos WHERE meeting_id = ?1
         ORDER BY id DESC"
    ).map_err(|e| e.to_string())?;
    let todos = stmt.query_map([meeting_id], |row| {
        Ok(Todo {
            id: row.get(0)?,
            meeting_id: row.get(1)?,
            task: row.get(2)?,
            assigned_to: row.get(3)?,
            deadline: row.get(4)?,
            status: row.get(5)?,
            created_at: row.get(6)?,
        })
    }).map_err(|e| e.to_string())?
      .collect::<Result<Vec<_>, _>>()
      .map_err(|e| e.to_string())?;
    Ok(todos)
}

#[tauri::command]
pub fn update_todo_status(
    db:State<'_, Database>,
    id: i64,
    status: String,
) -> Result<(), String>{
    let allowed = ["pending", "in_progress", "completed"];

    if !allowed.contains(&status.as_str()){
        return Err("Invalid todo status".to_string());
    }

    let conn = db.connection.lock().map_err(|e| e.to_string())?;
    let affected = conn.execute("UPDATE todos SET status = ?1 WHERE id = ?2", params![status, id],).map_err(|e| e.to_string())?;

    if affected == 0 {
        return Err("Todo not found".to_string());
    }
    Ok(())
}

#[tauri::command]
pub fn delete_todo(
    db: State<'_, Database>,
    id: i64
) -> Result<(), String> {
    let conn = db.connection.lock().map_err(|e| e.to_string())?;

    let affected = conn.execute("DELETE FROM todos WHERE id = ?1", [id]).map_err(|e| e.to_string())?;

    if affected == 0 {
        return Err("Todo not found".to_string());
    }
    Ok(())
}