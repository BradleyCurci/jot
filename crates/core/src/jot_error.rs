use std::io;

use thiserror::Error;

#[derive(Error, Debug)]
pub enum JotError {
    #[error("storage error: {0}")]
    Storage(String),

    #[error("git error: {0}")]
    Git(String),

    #[error("I/O error: {0}")]
    Io(#[from] io::Error),

    #[error("not found: {0}")]
    NotFound(String),
}

pub type Result<T> = std::result::Result<T, JotError>;

impl From<rusqlite::Error> for JotError {
    fn from(err: rusqlite::Error) -> Self {
        Self::Storage(err.to_string())
    }
}

impl From<rusqlite_migration::Error> for JotError {
    fn from(err: rusqlite_migration::Error) -> Self {
        Self::Storage(err.to_string())
    }
}
