use std::path::Path;

use rusqlite::Connection;
use rusqlite_migration::{M, Migrations};

use crate::jot_error::Result;
use crate::paths;

const DB_FILE: &str = "jot.db";

const MIGRATION_LIST: &[M<'static>] = &[
    M::up(include_str!("../migrations/1_problem.up.sql")),
    M::up(include_str!("../migrations/2_solution.up.sql")),
    M::up(include_str!("../migrations/3_occurrence.up.sql")),
];
const MIGRATIONS: Migrations<'static> = Migrations::from_slice(MIGRATION_LIST);

/// Applies pending migrations in a transaction, tracked via SQLite's `user_version`.
pub fn migrate(conn: &mut Connection) -> Result<()> {
    MIGRATIONS.to_latest(conn)?;
    Ok(())
}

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

    #[test]
    fn migration_is_valid() {
        assert!(MIGRATIONS.validate().is_ok());
    }

    #[test]
    fn migrating_fresh_db_twice_is_no_op() {
        let mut conn = Connection::open_in_memory().unwrap();
        assert_eq!(pragma::<i64>(&conn, "user_version"), 0);

        migrate(&mut conn).unwrap();
        let version = pragma::<i64>(&conn, "user_version");
        assert_eq!(version, 3);

        migrate(&mut conn).unwrap();
        assert_eq!(pragma::<i64>(&conn, "user_version"), version);

        let tables: Vec<String> = conn
            .prepare("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name")
            .unwrap()
            .query_map([], |row| row.get(0))
            .unwrap()
            .collect::<std::result::Result<_, _>>()
            .unwrap();
        assert_eq!(tables, ["occurrences", "problems", "solutions"]);
    }
}
