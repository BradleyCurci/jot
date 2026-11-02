use rusqlite::Connection;
use rusqlite_migration::{M, Migrations};

use crate::jot_error::Result;

const MIGRATION_LIST: &[M<'static>] = &[
    M::up(include_str!("1_problem.up.sql")),
    M::up(include_str!("2_solution.up.sql")),
    M::up(include_str!("3_occurrence.up.sql")),
];
const MIGRATIONS: Migrations<'static> = Migrations::from_slice(MIGRATION_LIST);

/// Applies pending migrations in a transaction, tracked via SQLite's `user_version`.
pub fn migrate(conn: &mut Connection) -> Result<()> {
    MIGRATIONS.to_latest(conn)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pragma<T: rusqlite::types::FromSql>(conn: &Connection, name: &str) -> T {
        conn.query_row(&format!("PRAGMA {name}"), [], |row| row.get(0))
            .unwrap()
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
