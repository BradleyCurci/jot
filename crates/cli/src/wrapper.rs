use std::env;
use std::ffi::{OsStr, OsString};
use std::io;
use std::process::{Command, ExitCode, ExitStatus};

pub enum ExitCodes {
    ExitUsage = 2,
    ExitCannotExecute = 126,
    ExitNotFound = 127,
    ExitSignalBase = 128,
}

pub fn wrap() -> ExitCode {
    todo!()
}