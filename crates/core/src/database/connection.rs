use std::path::Path;

use rusqlite::Connection;

use super::migrations::migrate;
use crate::jot_error::Result;
use crate::paths;

const DB_FILE: &str = "jot.db";
/// Opens `jot.db` in the data directory.
pub fn open() -> Result<Connection> {
    open_in(&paths::data_dir()?)
}

/// Opens `jot.db` inside `dir`.
pub fn open_in(dir: &Path) -> Result<Connection> {
    configure(Connection::open(dir.join(DB_FILE))?)
}

pub fn open_in_memory() -> Result<Connection> {
    configure(Connection::open_in_memory()?)
}

fn configure(mut conn: Connection) -> Result<Connection> {
    // WAL is a no-op for in-memory databases.
    conn.pragma_update(None, "journal_mode", "WAL")?;
    conn.pragma_update(None, "foreign_keys", true)?;
    migrate(&mut conn)?;
    Ok(conn)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pragma<T: rusqlite::types::FromSql>(conn: &Connection, name: &str) -> T {
        conn.query_row(&format!("PRAGMA {name}"), [], |row| row.get(0))
            .unwrap()
    }

    #[test]
    fn in_memory_enforces_foreign_keys() {
        let conn = open_in_memory().unwrap();
        assert_eq!(pragma::<i64>(&conn, "foreign_keys"), 1);
    }

    #[test]
    fn file_db_uses_wal_and_foreign_keys() {
        let dir = std::env::temp_dir().join(format!("jot-db-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();

        let conn = open_in(&dir).unwrap();
        assert_eq!(pragma::<String>(&conn, "journal_mode"), "wal");
        assert_eq!(pragma::<i64>(&conn, "foreign_keys"), 1);
        assert!(dir.join("jot.db").is_file());

        drop(conn);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
