use rusqlite::Connection;
use std::path::Path;
use std::sync::Mutex;

pub struct Database {
    pub connection: Mutex<Connection>,
}

impl Database {
    pub fn new(path: &Path) -> Result<Self, rusqlite::Error> {
        let connection = Connection::open(path)?;

        //enable foreign key constraints
        connection.execute_batch("PRAGMA foreign_keys = ON;")?;

        //Initialize database tables
        connection.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS meetings (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                title TEXT NOT NULL,
                organizer TEXT,
                meeting_date TEXT,
                start_time TEXT,
                end_time TEXT,
                transcript TEXT,
                created_at TEXT DEFAULT CURRENT_TIMESTAMP
        );
        CREATE TABLE IF NOT EXISTS meeting_notes (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            meeting_id INTEGER NOT NULL UNIQUE,
            summary TEXT,
            key_points TEXT DEFAULT '[]',
            decisions TEXT DEFAULT '[]',
            created_at TEXT DEFAULT CURRENT_TIMESTAMP,
            FOREIGN KEY (meeting_id) 
                REFERENCES meetings(id)
                ON DELETE CASCADE
        );
        CREATE TABLE IF NOT EXISTS todos (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            meeting_id INTEGER NOT NULL,
            task TEXT NOT NULL,
            assigned_to TEXT,
            deadline TEXT,
            status TEXT DEFAULT 'pending',
            created_at TEXT DEFAULT CURRENT_TIMESTAMP,
            FOREIGN KEY (meeting_id)
                REFERENCES meetings(id)
                ON DELETE CASCADE
        );
        CREATE INDEX IF NOT EXISTS idx_todos_meeting_id 
            ON todos(meeting_id);
        CREATE INDEX IF NOT EXISTS idx_meetings_date
            ON meetings(meeting_date);
            "
        )?;
        Ok(Self {
            connection: Mutex::new(connection),
        })
    }
}