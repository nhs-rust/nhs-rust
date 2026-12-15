//! Download the latest weekly dm+d release from TRUD, verify it, and extract it.
//!
//!     TRUD_API_KEY=... cargo run -p nhs-trud --example download_dmd -- [DIR]
//!     TRUD_API_KEY=... cargo run -p nhs-trud --features pgp --example download_dmd -- [DIR]
//!
//! Your TRUD account must be subscribed to "NHSBSA dm+d" (item 24).
//! Parse the extracted directory with `nhs_dmd::Release::from_dir`.

use nhs_trud::{Client, items};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let api_key =
        std::env::var("TRUD_API_KEY").map_err(|_| "set TRUD_API_KEY to your TRUD API key")?;
    let dir = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "downloads".to_owned());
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

    #[cfg(feature = "pgp")]
    if latest.signature_file_url.is_some() {
        let checksum = client.verify_checksum_signature(latest)?;
        println!(
            "verified PGP signature on checksum file ({} bytes)",
            checksum.len()
        );
    }

    #[cfg(feature = "unzip")]
    {
        println!("downloading and unzipping {} ...", latest.archive_file_name);
        let extracted = client.download_and_unzip(latest, &dir)?;
        println!("verified SHA-256 {}", latest.archive_file_sha256);
        println!("extracted {}", extracted.display());
    }
    #[cfg(not(feature = "unzip"))]
    {
        println!("downloading {} ...", latest.archive_file_name);
        let path = client.download(latest, &dir)?;
        println!("verified SHA-256 {}", latest.archive_file_sha256);
        println!("saved {}", path.display());
    }

    Ok(())
}
