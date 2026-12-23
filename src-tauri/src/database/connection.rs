use rusqlite::Connection;
use std::path::Path;
use std::sync::{Mutex, MutexGuard};

use super::{DbResult, migrations, text};

pub struct Database {
    connection: Mutex<Connection>,
}

impl Database {
    pub fn new(path: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        let mut connection = Connection::open(path)?;
        migrations::backup_before_upgrade(&connection, path)?;
        prepare(&mut connection)?;
        Ok(Self {
            connection: Mutex::new(connection),
        })
    }

    /// Hold the guard only for the query itself, never while waiting on a model or the network.
    pub fn lock(&self) -> DbResult<MutexGuard<'_, Connection>> {
        self.connection.lock().map_err(text)
    }
}

pub(super) fn prepare(connection: &mut Connection) -> Result<(), Box<dyn std::error::Error>> {
    connection.execute_batch("PRAGMA foreign_keys = ON;")?;
    migrations::run(connection)?;

    // Nothing can still be running at startup, so these were cut off when the app closed.
    connection.execute(
        "UPDATE meetings
         SET processing_status = 'failed',
             processing_error = 'The app closed before the analysis finished.'
         WHERE processing_status = 'processing'",
        [],
    )?;
    Ok(())
}
