use rusqlite::{Connection, Row, params};

use crate::jot_error::{JotError, Result};
use crate::models::{NewOccurrence, Occurrence, OccurrenceId, ProblemId};

fn from_row(row: &Row<'_>) -> rusqlite::Result<Occurrence> {
    Ok(Occurrence {
        id: OccurrenceId(row.get("id")?),
        problem_id: ProblemId(row.get("problem_id")?),
        command: row.get("command")?,
        cwd: row.get("cwd")?,
        repo: row.get("repo")?,
        seen_at: row.get("seen_at")?,
    })
}

pub fn insert(conn: &Connection, new: &NewOccurrence) -> Result<Occurrence> {
    conn.execute(
        "INSERT INTO occurrences (problem_id, command, cwd, repo, seen_at)
         VALUES (?1, ?2, ?3, ?4, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))",
        params![new.problem_id.0, new.command, new.cwd, new.repo],
    )?;
    get(conn, OccurrenceId(conn.last_insert_rowid()))
}

pub fn get(conn: &Connection, id: OccurrenceId) -> Result<Occurrence> {
    match conn.query_row("SELECT * FROM occurrences WHERE id = ?1", [id.0], from_row) {
        Ok(o) => Ok(o),
        Err(rusqlite::Error::QueryReturnedNoRows) => {
            Err(JotError::NotFound(format!("occurrence {id}")))
        }
        Err(e) => Err(e.into()),
    }
}

/// Occurrences for one problem, newest first.
pub fn list(conn: &Connection, problem_id: ProblemId, limit: u32) -> Result<Vec<Occurrence>> {
    let mut stmt = conn
        .prepare("SELECT * FROM occurrences WHERE problem_id = ?1 ORDER BY id DESC LIMIT ?2")?;
    let rows = stmt.query_map(params![problem_id.0, limit], from_row)?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

pub fn delete(conn: &Connection, id: OccurrenceId) -> Result<()> {
    if conn.execute("DELETE FROM occurrences WHERE id = ?1", [id.0])? == 0 {
        return Err(JotError::NotFound(format!("occurrence {id}")));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::database::{open_in_memory, problems};
    use crate::models::NewProblem;

    fn setup() -> (Connection, ProblemId) {
        let conn = open_in_memory().unwrap();
        let p = problems::insert(
            &conn,
            &NewProblem {
                title: "t".into(),
                raw_error: "e".into(),
                fingerprint: "f".into(),
                fp_version: 1,
                tool: None,
            },
        )
        .unwrap();
        (conn, p.id)
    }

    fn new_occ(problem_id: ProblemId, cmd: &str) -> NewOccurrence {
        NewOccurrence {
            problem_id,
            command: Some(cmd.into()),
            cwd: Some("/tmp".into()),
            repo: None,
        }
    }

    #[test]
    fn insert_and_get_round_trip() {
        let (conn, pid) = setup();
        let o = insert(&conn, &new_occ(pid, "cargo build")).unwrap();
        assert_eq!(get(&conn, o.id).unwrap(), o);
        assert_eq!(o.command.as_deref(), Some("cargo build"));
    }

    #[test]
    fn list_is_newest_first_and_limited() {
        let (conn, pid) = setup();
        for c in ["a", "b", "c"] {
            insert(&conn, &new_occ(pid, c)).unwrap();
        }
        let got: Vec<_> = list(&conn, pid, 2)
            .unwrap()
            .into_iter()
            .map(|o| o.command.unwrap())
            .collect();
        assert_eq!(got, ["c", "b"]);
    }

    #[test]
    fn delete_removes_and_reports_missing() {
        let (conn, pid) = setup();
        let o = insert(&conn, &new_occ(pid, "x")).unwrap();
        delete(&conn, o.id).unwrap();
        assert!(matches!(get(&conn, o.id), Err(JotError::NotFound(_))));
        assert!(matches!(delete(&conn, o.id), Err(JotError::NotFound(_))));
    }
}
