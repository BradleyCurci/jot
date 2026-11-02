//! Domain types shared across `core`. Plain data: no SQL.
//!
//! Each table has a stored struct (`Xxx`) and an insert input (`NewXxx`);
//! the database assigns `id` and the timestamp.

use std::fmt;

/// ISO-8601 UTC text, as stored in the TEXT timestamp columns.
pub type Timestamp = String;

macro_rules! id_type {
    ($name:ident) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(pub i64);

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.0.fmt(f)
            }
        }
    };
}

id_type!(ProblemId);
id_type!(SolutionId);
id_type!(OccurrenceId);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub id: ProblemId,
    pub title: String,
    pub raw_error: String,
    pub fingerprint: String,
    pub fp_version: i64,
    pub tool: Option<String>,
    pub created_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewProblem {
    pub title: String,
    pub raw_error: String,
    pub fingerprint: String,
    pub fp_version: i64,
    pub tool: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Solution {
    pub id: SolutionId,
    pub problem_id: ProblemId,
    pub summary: String,
    pub body: Option<String>,
    pub repo: Option<String>,
    pub branch: Option<String>,
    pub commit_sha: Option<String>,
    /// JSON list.
    pub files_changed: Option<String>,
    pub created_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewSolution {
    pub problem_id: ProblemId,
    pub summary: String,
    pub body: Option<String>,
    pub repo: Option<String>,
    pub branch: Option<String>,
    pub commit_sha: Option<String>,
    pub files_changed: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Occurrence {
    pub id: OccurrenceId,
    pub problem_id: ProblemId,
    pub command: Option<String>,
    pub cwd: Option<String>,
    pub repo: Option<String>,
    pub seen_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewOccurrence {
    pub problem_id: ProblemId,
    pub command: Option<String>,
    pub cwd: Option<String>,
    pub repo: Option<String>,
}
