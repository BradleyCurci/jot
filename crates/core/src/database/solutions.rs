use rusqlite::{Connection, Row, params};

use crate::jot_error::{JotError, Result};
use crate::models::{NewSolution, ProblemId, Solution, SolutionId};

fn from_row(row: &Row<'_>) -> rusqlite::Result<Solution> {
    Ok(Solution {
        id: SolutionId(row.get("id")?),
        problem_id: ProblemId(row.get("problem_id")?),
        summary: row.get("summary")?,
        body: row.get("body")?,
        repo: row.get("repo")?,
        branch: row.get("branch")?,
        commit_sha: row.get("commit_sha")?,
        files_changed: row.get("files_changed")?,
        created_at: row.get("created_at")?,
    })
}

pub fn insert(conn: &Connection, new: &NewSolution) -> Result<Solution> {
    conn.execute(
        "INSERT INTO solutions
            (problem_id, summary, body, repo, branch, commit_sha, files_changed, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))",
        params![
            new.problem_id.0,
            new.summary,
            new.body,
            new.repo,
            new.branch,
            new.commit_sha,
            new.files_changed
        ],
    )?;
    get(conn, SolutionId(conn.last_insert_rowid()))
}

pub fn get(conn: &Connection, id: SolutionId) -> Result<Solution> {
    match conn.query_row("SELECT * FROM solutions WHERE id = ?1", [id.0], from_row) {
        Ok(s) => Ok(s),
        Err(rusqlite::Error::QueryReturnedNoRows) => {
            Err(JotError::NotFound(format!("solution {id}")))
        }
        Err(e) => Err(e.into()),
    }
}

/// Solutions for one problem, newest first.
pub fn list(conn: &Connection, problem_id: ProblemId, limit: u32) -> Result<Vec<Solution>> {
    let mut stmt =
        conn.prepare("SELECT * FROM solutions WHERE problem_id = ?1 ORDER BY id DESC LIMIT ?2")?;
    let rows = stmt.query_map(params![problem_id.0, limit], from_row)?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

pub fn delete(conn: &Connection, id: SolutionId) -> Result<()> {
    if conn.execute("DELETE FROM solutions WHERE id = ?1", [id.0])? == 0 {
        return Err(JotError::NotFound(format!("solution {id}")));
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

    fn new_solution(problem_id: ProblemId, summary: &str) -> NewSolution {
        NewSolution {
            problem_id,
            summary: summary.into(),
            body: Some("body".into()),
            repo: None,
            branch: Some("main".into()),
            commit_sha: None,
            files_changed: Some("[\"a.rs\"]".into()),
        }
    }

    #[test]
    fn insert_and_get_round_trip() {
        let (conn, pid) = setup();
        let s = insert(&conn, &new_solution(pid, "x")).unwrap();
        assert_eq!(get(&conn, s.id).unwrap(), s);
        assert_eq!(s.branch.as_deref(), Some("main"));
    }

    #[test]
    fn insert_for_missing_problem_fails() {
        let (conn, _) = setup();
        assert!(insert(&conn, &new_solution(ProblemId(99), "x")).is_err());
    }

    #[test]
    fn list_is_newest_first_and_limited() {
        let (conn, pid) = setup();
        for s in ["a", "b", "c"] {
            insert(&conn, &new_solution(pid, s)).unwrap();
        }
        let got: Vec<_> = list(&conn, pid, 2)
            .unwrap()
            .into_iter()
            .map(|s| s.summary)
            .collect();
        assert_eq!(got, ["c", "b"]);
    }

    #[test]
    fn delete_removes_and_reports_missing() {
        let (conn, pid) = setup();
        let s = insert(&conn, &new_solution(pid, "x")).unwrap();
        delete(&conn, s.id).unwrap();
        assert!(matches!(get(&conn, s.id), Err(JotError::NotFound(_))));
        assert!(matches!(delete(&conn, s.id), Err(JotError::NotFound(_))));
    }
}
