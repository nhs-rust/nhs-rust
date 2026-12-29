//! Download the latest weekly dm+d release from TRUD, verify it, and extract it.
//!
//!     TRUD_API_KEY=... cargo run -p nhs-trud --example download_dmd -- [DIR]
//!     TRUD_API_KEY=... cargo run -p nhs-trud --features pgp --example download_dmd -- [DIR]
//!
//! Your TRUD account must be subscribed to "NHSBSA dm+d" (item 24).
//! Use `--parse [DIR]` to check the downloaded XML in a temporary directory.
//! Use `--parse-only DIR` on extracted XML without a key or a network request.

#[path = "download_dmd/check.rs"]
mod check;

use nhs_trud::{Client, items};
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let is_dir_arg = |arg: &std::ffi::OsString| !arg.as_encoded_bytes().starts_with(b"-");
    let (dir, parse) = match args.as_slice() {
        [flag, dir] if flag == "--parse-only" && is_dir_arg(dir) => {
            println!("{}", check::directory(Path::new(dir))?);
            return Ok(());
        }
        [flag, dir] if flag == "--parse" && is_dir_arg(dir) => (Path::new(dir), true),
        [flag] if flag == "--parse" => (Path::new("downloads"), true),
        [dir] if is_dir_arg(dir) => (Path::new(dir), false),
        [] => (Path::new("downloads"), false),
        _ => return Err("usage: download_dmd [--parse] [DIR] | --parse-only DIR".into()),
    };
    if parse && !cfg!(feature = "unzip") {
        return Err("--parse requires the unzip feature".into());
    }
    let api_key =
        std::env::var("TRUD_API_KEY").map_err(|_| "set TRUD_API_KEY to your TRUD API key")?;
    let client = Client::new(api_key);

    let releases = client.releases(items::DMD)?;
    println!("{} dm+d releases; newest first:", releases.len());
    for r in releases.iter().take(5) {
        println!(
            "  {}  {}  {} ({} bytes)",
            r.release_date, r.name, r.archive_file_name, r.archive_file_size_bytes
        );
    }

    let latest = releases.first().ok_or("no releases")?;

    let archive = check::download(&client, latest, dir)?;
    #[cfg(not(feature = "unzip"))]
    let _ = archive;
    #[cfg(feature = "unzip")]
    if parse {
        println!("{}", check::archive(&archive, dir)?);
    } else {
        // Finds the verified archive and does not download it again.
        let extracted = client.download_and_unzip(latest, dir)?;
        println!("extracted {}", extracted.display());
    }

    Ok(())
}
