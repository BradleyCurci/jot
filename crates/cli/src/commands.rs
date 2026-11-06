use std::{io::Write, process::ExitCode};

use crate::RunArgs;

pub fn run(args: RunArgs) -> ExitCode {
    let runner = match jot_core::runner::run(&args.command) {
        Ok(capture) => capture,
        Err(error) => {
            eprintln!("failed to execute command: {error}");
            return ExitCode::FAILURE;
        }
    };

    if let Err(error) = std::io::stdout().write_all(&runner.stdout) {
        eprintln!("failed to write command output: {error}");
        return ExitCode::FAILURE;
    }
    if let Err(error) = std::io::stderr().write_all(&runner.stderr) {
        eprintln!("failed to write command error output: {error}");
        return ExitCode::FAILURE;
    }

    match runner
        .status
        .code()
        .and_then(|code| u8::try_from(code).ok())
    {
        Some(code) => ExitCode::from(code),
        None => {
            #[cfg(unix)]
            if let Some(code) = std::os::unix::process::ExitStatusExt::signal(&runner.status)
                .and_then(|signal| u8::try_from(128 + signal).ok())
            {
                return ExitCode::from(code);
            }
            ExitCode::FAILURE
        }
    }
}

pub fn recall() -> ExitCode {
    println!("not implemented");
    ExitCode::SUCCESS
}
pub fn save() -> ExitCode {
    println!("not implemented");
    ExitCode::SUCCESS
}
pub fn show() -> ExitCode {
    println!("not implemented");
    ExitCode::SUCCESS
}
pub fn search() -> ExitCode {
    println!("not implemented");
    ExitCode::SUCCESS
}
pub fn list() -> ExitCode {
    println!("not implemented");
    ExitCode::SUCCESS
}
pub fn edit() -> ExitCode {
    println!("not implemented");
    ExitCode::SUCCESS
}
pub fn rm() -> ExitCode {
    println!("not implemented");
    ExitCode::SUCCESS
}
