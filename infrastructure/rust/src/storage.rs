use std::path::Path;
use std::sync::Mutex;

use rusqlite::{Connection, Params, Row};

use crate::error::CallbackError;
use crate::locking::lock;

pub struct Database {
    connection: Mutex<Connection>,
}

impl Database {
    pub fn open(path: &str, migrations: &[&str]) -> Result<Self, CallbackError> {
        if let Some(directory) = Path::new(path).parent() {
            std::fs::create_dir_all(directory)?;
        }
        let mut connection: Connection = Connection::open(path)?;
        apply_migrations(&mut connection, migrations)?;
        Ok(Self {
            connection: Mutex::new(connection),
        })
    }

    pub fn with_connection<T>(
        &self,
        operation: impl FnOnce(&Connection) -> rusqlite::Result<T>,
    ) -> Result<T, CallbackError> {
        Ok(operation(&lock(&self.connection))?)
    }

    pub fn execute(&self, sql: &str, params: impl Params) -> Result<usize, CallbackError> {
        self.with_connection(|connection| connection.execute(sql, params))
    }

    pub fn query_rows<T>(
        &self,
        sql: &str,
        params: impl Params,
        map_row: impl FnMut(&Row<'_>) -> rusqlite::Result<T>,
    ) -> Result<Vec<T>, CallbackError> {
        self.with_connection(|connection| {
            let mut statement = connection.prepare_cached(sql)?;
            statement.query_map(params, map_row)?.collect()
        })
    }
}

fn apply_migrations(connection: &mut Connection, migrations: &[&str]) -> rusqlite::Result<()> {
    let applied_version: i64 =
        connection.pragma_query_value(None, "user_version", |row| row.get(0))?;
    for (version, migration) in (1_i64..).zip(migrations) {
        if version <= applied_version {
            continue;
        }
        let transaction = connection.transaction()?;
        transaction.execute_batch(migration)?;
        transaction.pragma_update(None, "user_version", version)?;
        transaction.commit()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIGRATIONS: &[&str] = &[
        "CREATE TABLE notes (id INTEGER PRIMARY KEY, body TEXT NOT NULL)",
        "ALTER TABLE notes ADD COLUMN pinned INTEGER NOT NULL DEFAULT 0",
    ];

    fn count_notes(database: &Database) -> Result<i64, CallbackError> {
        database.with_connection(|connection| {
            connection.query_row("SELECT COUNT(*) FROM notes", [], |row| row.get(0))
        })
    }

    #[test]
    fn migrations_apply_in_order_and_set_user_version() -> Result<(), CallbackError> {
        let database: Database = Database::open(":memory:", MIGRATIONS)?;
        let version: i64 = database.with_connection(|connection| {
            connection.pragma_query_value(None, "user_version", |row| row.get(0))
        })?;
        assert_eq!(version, 2);
        database.with_connection(|connection| {
            connection.execute("INSERT INTO notes (body, pinned) VALUES ('a', 1)", [])
        })?;
        assert_eq!(count_notes(&database)?, 1);
        Ok(())
    }

    #[test]
    fn reopening_skips_applied_migrations() -> Result<(), CallbackError> {
        let directory =
            std::env::temp_dir().join(format!("callback-storage-{}", std::process::id()));
        let path: String = directory
            .join("notes.sqlite3")
            .to_string_lossy()
            .into_owned();
        Database::open(&path, MIGRATIONS)?.with_connection(|connection| {
            connection.execute("INSERT INTO notes (body) VALUES ('kept')", [])
        })?;
        let reopened: Database = Database::open(&path, MIGRATIONS)?;
        assert_eq!(count_notes(&reopened)?, 1);
        std::fs::remove_dir_all(directory)?;
        Ok(())
    }
}
