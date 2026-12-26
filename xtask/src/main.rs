//! Development commands for this repository. Run them with `cargo xtask`.

mod check;
mod layers;
mod specs;

use std::env;
use std::process::ExitCode;

const USAGE: &str = "\
Usage: cargo xtask check [STEP]...

Runs every check that a change must pass, or only the named steps.";

fn main() -> ExitCode {
    let arguments: Vec<String> = env::args().skip(1).collect();
    let result = match arguments.split_first() {
        Some((command, steps)) if command == "check" => check::run(steps),
        _ => Err(format!("{USAGE}\n\nSteps: {}", check::step_names()).into()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
