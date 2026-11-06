use std::process::ExitCode;

use cli::{parse_args, run};

fn main() -> ExitCode {
    run(parse_args())
}
