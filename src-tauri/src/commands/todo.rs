use crate::database::{Database, DbResult, todos};
use crate::models::todo::{CreateTodo, Todo, UpdateTodo};
use tauri::State;

#[tauri::command(async)]
pub fn create_todo(
    db: State<'_, Database>,
    todo: CreateTodo,
) -> DbResult<i64> {
    todos::create(&*db.lock()?, todo)
}

#[tauri::command(async)]
pub fn get_all_todos(
    db: State<'_, Database>,
) -> DbResult<Vec<Todo>> {
    todos::all(&*db.lock()?)
}

#[tauri::command(async)]
pub fn get_todos_by_meeting(
    db: State<'_, Database>,
    meeting_id: i64,
) -> DbResult<Vec<Todo>> {
    todos::by_meeting(&*db.lock()?, meeting_id)
}

#[tauri::command(async)]
pub fn update_todo(
    db: State<'_, Database>,
    todo: UpdateTodo,
) -> DbResult<()> {
    todos::update(&*db.lock()?, todo)
}

#[tauri::command(async)]
pub fn update_todo_status(
    db: State<'_, Database>,
    id: i64,
    status: String,
) -> DbResult<()> {
    todos::set_status(&*db.lock()?, id, &status)
}

#[tauri::command(async)]
pub fn confirm_todo(
    db: State<'_, Database>,
    id: i64,
) -> DbResult<()> {
    todos::confirm(&*db.lock()?, id)
}

#[tauri::command(async)]
pub fn delete_todo(
    db: State<'_, Database>,
    id: i64,
) -> DbResult<()> {
    todos::delete(&*db.lock()?, id)
}
