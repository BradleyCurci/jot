use rusqlite::{Connection, Row, params};

use crate::jot_error::{JotError, Result};
use crate::models::{NewProblem, Problem, ProblemId};

const NOW: &str = "strftime('%Y-%m-%dT%H:%M:%fZ', 'now')";

fn from_row(row: &Row<'_>) -> rusqlite::Result<Problem> {
    Ok(Problem {
        id: ProblemId(row.get("id")?),
        title: row.get("title")?,
        raw_error: row.get("raw_error")?,
        fingerprint: row.get("fingerprint")?,
        fp_version: row.get("fp_version")?,
        tool: row.get("tool")?,
        created_at: row.get("created_at")?,
    })
}

pub fn insert(conn: &Connection, new: &NewProblem) -> Result<Problem> {
    conn.execute(
        &format!(
            "INSERT INTO problems (title, raw_error, fingerprint, fp_version, tool, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, {NOW})"
        ),
        params![
            new.title,
            new.raw_error,
            new.fingerprint,
            new.fp_version,
            new.tool
        ],
    )?;
    get(conn, ProblemId(conn.last_insert_rowid()))
}

pub fn get(conn: &Connection, id: ProblemId) -> Result<Problem> {
    match conn.query_row("SELECT * FROM problems WHERE id = ?1", [id.0], from_row) {
        Ok(p) => Ok(p),
        Err(rusqlite::Error::QueryReturnedNoRows) => {
            Err(JotError::NotFound(format!("problem {id}")))
        }
        Err(e) => Err(e.into()),
    }
}

/// Newest first.
pub fn list(conn: &Connection, limit: u32) -> Result<Vec<Problem>> {
    let mut stmt = conn.prepare("SELECT * FROM problems ORDER BY id DESC LIMIT ?1")?;
    let rows = stmt.query_map([limit], from_row)?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// Also deletes the problem's solutions and occurrences.
pub fn delete(conn: &Connection, id: ProblemId) -> Result<()> {
    let tx = conn.unchecked_transaction()?;
    tx.execute("DELETE FROM solutions WHERE problem_id = ?1", [id.0])?;
    tx.execute("DELETE FROM occurrences WHERE problem_id = ?1", [id.0])?;
    if tx.execute("DELETE FROM problems WHERE id = ?1", [id.0])? == 0 {
        return Err(JotError::NotFound(format!("problem {id}")));
    }
    tx.commit()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::database::{occurrences, open_in_memory, solutions};
    use crate::models::{NewOccurrence, NewSolution};

    pub fn new_problem(title: &str) -> NewProblem {
        NewProblem {
            title: title.into(),
            raw_error: "boom".into(),
            fingerprint: "fp".into(),
            fp_version: 1,
            tool: Some("cargo".into()),
        }
    }

    #[test]
    fn insert_and_get_round_trip() {
        let conn = open_in_memory().unwrap();
        let p = insert(&conn, &new_problem("a")).unwrap();
        assert_eq!(get(&conn, p.id).unwrap(), p);
        assert_eq!(p.tool.as_deref(), Some("cargo"));
        assert!(!p.created_at.is_empty());
    }

    #[test]
    fn get_missing_is_not_found() {
        let conn = open_in_memory().unwrap();
        assert!(matches!(
            get(&conn, ProblemId(9)),
            Err(JotError::NotFound(_))
        ));
    }

    #[test]
    fn list_is_newest_first_and_limited() {
        let conn = open_in_memory().unwrap();
        for t in ["a", "b", "c"] {
            insert(&conn, &new_problem(t)).unwrap();
        }
        let titles: Vec<_> = list(&conn, 2)
            .unwrap()
            .into_iter()
            .map(|p| p.title)
            .collect();
        assert_eq!(titles, ["c", "b"]);
    }

    #[test]
    fn delete_cascades() {
        let conn = open_in_memory().unwrap();
        let p = insert(&conn, &new_problem("a")).unwrap();
        let other = insert(&conn, &new_problem("b")).unwrap();
        for id in [p.id, other.id] {
            solutions::insert(
                &conn,
                &NewSolution {
                    problem_id: id,
                    summary: "s".into(),
                    body: None,
                    repo: None,
                    branch: None,
                    commit_sha: None,
                    files_changed: None,
                },
            )
            .unwrap();
            occurrences::insert(
                &conn,
                &NewOccurrence {
                    problem_id: id,
                    command: None,
                    cwd: None,
                    repo: None,
                },
            )
            .unwrap();
        }

        delete(&conn, p.id).unwrap();

        assert!(matches!(get(&conn, p.id), Err(JotError::NotFound(_))));
        assert!(solutions::list(&conn, p.id, 10).unwrap().is_empty());
        assert!(occurrences::list(&conn, p.id, 10).unwrap().is_empty());
        assert_eq!(solutions::list(&conn, other.id, 10).unwrap().len(), 1);
        assert_eq!(occurrences::list(&conn, other.id, 10).unwrap().len(), 1);
        assert!(matches!(delete(&conn, p.id), Err(JotError::NotFound(_))));
    }
}
