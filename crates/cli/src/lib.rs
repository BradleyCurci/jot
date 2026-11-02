use clap::{Parser, Subcommand};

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
        Command::Run
        | Command::Recall
        | Command::Save
        | Command::Show
        | Command::Search
        | Command::List
        | Command::Edit
        | Command::Rm => println!("not implemented"),
    }
}
