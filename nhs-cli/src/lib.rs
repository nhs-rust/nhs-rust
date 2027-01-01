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
/// With no arguments, or only `ods`, prints the help and succeeds. Usage errors,
/// `--help` and `--version` print and exit the process.
pub fn run() -> ExitCode {
    // Checked before parsing, which would reject `ods` without a code.
    if std::env::args_os().skip(1).eq(["ods"]) {
        return finish(ods_help().map(|()| ExitCode::SUCCESS));
    }
    finish(match Cli::parse().command {
        Some(Command::Fake(args)) => fake::run(args).map(|()| ExitCode::SUCCESS),
        Some(Command::Ods(args)) => ods::run(args),
        None => Cli::command().print_help().map(|()| ExitCode::SUCCESS),
    })
}

/// Print what `nhs ods --help` prints.
fn ods_help() -> io::Result<()> {
    let mut cli = Cli::command();
    // Building gives the subcommand its full name, `nhs ods`, for the usage line.
    cli.build();
    match cli.find_subcommand_mut("ods") {
        Some(ods) => ods.print_long_help(),
        None => cli.print_help(),
    }
}

fn finish(result: io::Result<ExitCode>) -> ExitCode {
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
