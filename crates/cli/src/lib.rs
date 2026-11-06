use clap::{Parser, Subcommand};
use std::{ffi::OsString, process::ExitCode};

mod commands;
#[allow(dead_code)]
mod wrapper;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct Args {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    Run(RunArgs),
    Recall,
    Save,
    Show,
    Search,
    List,
    Edit,
    Rm,
}

#[derive(clap::Args, Debug)]
pub struct RunArgs {
    #[arg(
        required = true,
        trailing_var_arg = true,
        allow_hyphen_values = true,
        value_name = "COMMAND"
    )]
    pub command: Vec<OsString>,
}

pub fn parse_args() -> Args {
    Args::parse()
}

pub fn run(args: Args) -> ExitCode {
    match args.command {
        Command::Run(args) => commands::run(args),
        Command::Recall => commands::recall(),
        Command::Save => commands::save(),
        Command::Show => commands::show(),
        Command::Search => commands::search(),
        Command::List => commands::list(),
        Command::Edit => commands::edit(),
        Command::Rm => commands::rm(),
    }
}
