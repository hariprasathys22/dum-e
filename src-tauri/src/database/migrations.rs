use rusqlite::Connection;
use std::path::Path;

type Error = Box<dyn std::error::Error>;

/// Each entry upgrades the schema by one version, tracked in `PRAGMA user_version`.
/// Never edit an entry that has shipped: add a new one at the end.
const MIGRATIONS: &[&str] = &[
    // 1: original schema. IF NOT EXISTS lets databases made before versioning pass through.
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
        FOREIGN KEY (meeting_id) REFERENCES meetings(id) ON DELETE CASCADE
    );
    CREATE TABLE IF NOT EXISTS todos (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        meeting_id INTEGER NOT NULL,
        task TEXT NOT NULL,
        assigned_to TEXT,
        deadline TEXT,
        status TEXT DEFAULT 'pending',
        created_at TEXT DEFAULT CURRENT_TIMESTAMP,
        FOREIGN KEY (meeting_id) REFERENCES meetings(id) ON DELETE CASCADE
    );
    CREATE INDEX IF NOT EXISTS idx_todos_meeting_id ON todos(meeting_id);
    CREATE INDEX IF NOT EXISTS idx_meetings_date ON meetings(meeting_date);
    ",
    // 2: groundwork for local AI analysis and Teams import.
    "
    -- UTC instants. When starts_at is set it replaces meeting_date/start_time/end_time,
    -- which remain for meetings without a known start time.
    ALTER TABLE meetings ADD COLUMN starts_at TEXT;
    ALTER TABLE meetings ADD COLUMN ends_at TEXT;
    -- `transcript` is the untouched original; corrections live beside it.
    ALTER TABLE meetings ADD COLUMN transcript_corrected TEXT;
    ALTER TABLE meetings ADD COLUMN processing_status TEXT NOT NULL DEFAULT 'not_processed'
        CHECK (processing_status IN ('not_processed', 'processing', 'completed', 'failed'));
    ALTER TABLE meetings ADD COLUMN processing_error TEXT;
    ALTER TABLE meetings ADD COLUMN processed_model TEXT;
    ALTER TABLE meetings ADD COLUMN processed_at TEXT;
    ALTER TABLE meetings ADD COLUMN teams_meeting_id TEXT;
    ALTER TABLE meetings ADD COLUMN teams_transcript_id TEXT;
    -- A recurring Teams series can share one meeting ID, so only the pair is unique.
    CREATE UNIQUE INDEX idx_meetings_teams
        ON meetings(teams_meeting_id, teams_transcript_id)
        WHERE teams_transcript_id IS NOT NULL;

    -- Existing notes were typed by the user, hence the defaults.
    ALTER TABLE meeting_notes ADD COLUMN source TEXT NOT NULL DEFAULT 'manual'
        CHECK (source IN ('manual', 'ai'));
    ALTER TABLE meeting_notes ADD COLUMN edited INTEGER NOT NULL DEFAULT 1;
    -- JSON of newer AI notes waiting for the user, when their edits are in the way.
    ALTER TABLE meeting_notes ADD COLUMN suggested TEXT;

    ALTER TABLE todos ADD COLUMN deadline_text TEXT;
    ALTER TABLE todos ADD COLUMN source TEXT NOT NULL DEFAULT 'manual'
        CHECK (source IN ('manual', 'ai'));
    ALTER TABLE todos ADD COLUMN needs_review INTEGER NOT NULL DEFAULT 0;
    ALTER TABLE todos ADD COLUMN source_quote TEXT;
    -- The model's wording, kept so a re-run recognises a task the user has reworded.
    ALTER TABLE todos ADD COLUMN ai_task TEXT;
    ALTER TABLE todos ADD COLUMN edited INTEGER NOT NULL DEFAULT 0;

    -- `deadline` now holds only YYYY-MM-DD; other wording moves to deadline_text.
    UPDATE todos SET deadline_text = deadline, deadline = NULL
        WHERE deadline IS NOT NULL AND date(deadline) IS NOT deadline;
    UPDATE todos SET status = 'pending' WHERE status IS NULL;
    ",
    // 3: audio recordings. The files live in recordings/<id>/ beside the database.
    // AUTOINCREMENT matters: a reused id would pick up another recording's folder.
    "
    CREATE TABLE recordings (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        meeting_id INTEGER NOT NULL,
        has_microphone INTEGER NOT NULL,
        started_at TEXT NOT NULL,
        duration_seconds INTEGER,
        status TEXT NOT NULL CHECK (status IN ('recording', 'recorded', 'interrupted')),
        FOREIGN KEY (meeting_id) REFERENCES meetings(id) ON DELETE CASCADE
    );
    CREATE INDEX idx_recordings_meeting_id ON recordings(meeting_id);
    ",
];

fn version(connection: &Connection) -> rusqlite::Result<usize> {
    connection
        .query_row("PRAGMA user_version", [], |row| row.get::<_, i64>(0))
        .map(|v| v.max(0) as usize)
}

/// Copies an existing database next to itself before its schema is changed.
pub fn backup_before_upgrade(connection: &Connection, path: &Path) -> Result<(), Error> {
    let current = version(connection)?;
    let has_data: bool = connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE name = 'meetings')",
        [],
        |row| row.get(0),
    )?;
    let backup = path.with_extension(format!("v{current}.backup.db"));
    if has_data && current < MIGRATIONS.len() && !backup.exists() {
        connection.execute("VACUUM INTO ?1", [backup.to_string_lossy()])?;
    }
    Ok(())
}

pub fn run(connection: &mut Connection) -> Result<(), Error> {
    let current = version(connection)?;
    if current > MIGRATIONS.len() {
        return Err("This database was created by a newer version of the app.".into());
    }
    for (index, sql) in MIGRATIONS.iter().enumerate().skip(current) {
        // The version changes in the same transaction, so a failed step leaves nothing behind.
        let tx = connection.transaction()?;
        tx.execute_batch(sql)?;
        tx.pragma_update(None, "user_version", (index + 1) as i64)?;
        tx.commit()?;
    }
    Ok(())
}
