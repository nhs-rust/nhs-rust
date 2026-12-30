//! The `nhs` command, as a library. The `nhs-cli` binary and `nhs::cli` use it.

mod fake;
mod ods;

use clap::{CommandFactory, Parser, Subcommand};
use std::io;
use std::process::ExitCode;

#[derive(Parser)]
#[command(name = "nhs", version, about = "NHS data from the command line")]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Generate fake NHS data for tests and demos
    #[command(after_help = fake::ODS_HELP)]
    Fake(fake::Args),
    /// Look ODS codes up in the published CSV exports
    ///
    /// Prints a line for each code, with tabs between the columns: code, state
    /// (open, closed or unknown), open date, close date, kind, and name. Exits
    /// with status 1 if any code is unknown.
    Ods(ods::Args),
}

/// Run the command with the arguments of the current process.
///
/// With no arguments, prints the help and succeeds. Usage errors, `--help` and
/// `--version` print and exit the process.
pub fn run() -> ExitCode {
    let result = match Cli::parse().command {
        Some(Command::Fake(args)) => fake::run(args).map(|()| ExitCode::SUCCESS),
        Some(Command::Ods(args)) => ods::run(args),
        None => Cli::command().print_help().map(|()| ExitCode::SUCCESS),
    };
    match result {
        Ok(code) => code,
        // The reader went away, as in `nhs fake nhs-england-prescribing-dataset | head`.
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("nhs: {e}");
            ExitCode::FAILURE
        }
    }
}
