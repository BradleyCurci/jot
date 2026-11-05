use clap::{Parser, Subcommand};

mod wrapper;
mod commands;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct Args {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    Run,
    Recall,
    Save,
    Show,
    Search,
    List,
    Edit,
    Rm,
}

pub fn parse_args() -> Args {
    Args::parse()
}

pub fn run(args: Args) {
    match args.command {
        Command::Run        => commands::run(),
        Command::Recall     => commands::recall(),
        Command::Save       => commands::save(),
        Command::Show       => commands::show(),
        Command::Search     => commands::search(),
        Command::List       => commands::list(),
        Command::Edit       => commands::edit(),
        Command::Rm         => commands::rm(),
    };
}
