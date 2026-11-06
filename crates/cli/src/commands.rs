use std::process::{Command, ExitCode};

use crate::RunArgs;

pub fn run(args: RunArgs) -> ExitCode {
    let Some((program, program_args)) = args.command.split_first() else {
        eprintln!("jt run requires a command");
        return ExitCode::FAILURE;
    };

    let status = match Command::new(program).args(program_args).status() {
        Ok(status) => status,
        Err(error) => {
            eprintln!("failed to execute command {program:?}: {error}");
            return ExitCode::FAILURE;
        }
    };

    match status.code().and_then(|code| u8::try_from(code).ok()) {
        Some(code) => ExitCode::from(code),
        None => ExitCode::FAILURE,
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
