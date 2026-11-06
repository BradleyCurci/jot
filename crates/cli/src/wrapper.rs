use std::process::ExitCode;

pub enum ExitCodes {
    Usage = 2,
    CannotExecute = 126,
    NotFound = 127,
    SignalBase = 128,
}

pub fn wrap() -> ExitCode {
    todo!()
}
