//! The `nhs` command.

mod fake;

use clap::{Parser, Subcommand};
use std::io;
use std::process::ExitCode;

#[derive(Parser)]
#[command(name = "nhs", version, about = "NHS data from the command line")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Generate fake NHS data for tests and demos
    Fake(fake::Args),
}

fn main() -> ExitCode {
    let result = match Cli::parse().command {
        Command::Fake(args) => fake::run(args),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        // The reader went away, as in `nhs fake epd | head`.
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("nhs: {e}");
            ExitCode::FAILURE
        }
    }
}
