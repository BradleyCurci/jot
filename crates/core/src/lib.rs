pub mod database;
pub mod jot_error;
pub mod journal;
pub mod models;

pub use jot_error::{JotError, Result};
pub use journal::{Journal, Match, Problem};
pub mod paths;

pub fn greeting() -> &'static str {
    "Hello, world!"
}
