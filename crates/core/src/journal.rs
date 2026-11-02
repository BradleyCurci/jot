use std::path::{Path, PathBuf};

use crate::jot_error::Result;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub id: String,
    pub command: String,
    pub output: String,
    pub solution: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Match {
    pub problem: Problem,
    pub score: f32,
}

#[derive(Debug)]
pub struct Journal {
    root: PathBuf,
}

impl Journal {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn record_failure(&self, _command: &str, _output: &str) -> Result<Problem> {
        todo!()
    }

    pub fn find_matches(&self, _output: &str) -> Result<Vec<Match>> {
        todo!()
    }

    pub fn save_solution(&self, _problem_id: &str, _solution: &str) -> Result<()> {
        todo!()
    }

    pub fn get_problem(&self, _id: &str) -> Result<Problem> {
        todo!()
    }

    pub fn search(&self, _query: &str) -> Result<Vec<Problem>> {
        todo!()
    }

    pub fn list(&self) -> Result<Vec<Problem>> {
        todo!()
    }

    pub fn delete(&self, _id: &str) -> Result<()> {
        todo!()
    }
}
