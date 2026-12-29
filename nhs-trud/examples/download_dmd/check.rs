//! Parse one release without printing individual products or identifiers.

use nhs_trud::{Client, Release};
use std::path::{Path, PathBuf};

pub fn download(
    client: &Client,
    latest: &Release,
    dir: &Path,
) -> Result<PathBuf, Box<dyn std::error::Error>> {
    println!("downloading {} ...", latest.archive_file_name);
    let archive = client.download(latest, dir)?;
    println!("verified SHA-256 {}", latest.archive_file_sha256);
    println!("saved {}", archive.display());

    // Check the signature before extracting anything. Pinning TRUD's public key
    // with `verify_archive_signature_with_key` is stronger.
    #[cfg(feature = "pgp")]
    {
        client.verify_archive_signature(latest, &archive)?;
        println!("verified PGP signature");
    }

    Ok(archive)
}

pub fn directory(dir: &Path) -> Result<String, nhs_dmd::Error> {
    let release = nhs_dmd::Release::from_dir(dir)?;
    let gtin_packs = release.gtin.as_ref().map_or_else(
        || "file absent".to_owned(),
        |gtin| gtin.ampps.items.len().to_string(),
    );
    Ok(format!(
        "VTMs {}\nVMPs {}\nAMPs {}\nVMPPs {}\nAMPPs {}\ningredients {}\nGTIN packs {gtin_packs}",
        release.vtm.items.len(),
        release.vmp.vmps.items.len(),
        release.amp.amps.items.len(),
        release.vmpp.vmpps.items.len(),
        release.ampp.ampps.items.len(),
        release.ingredient.items.len(),
    ))
}

#[cfg(feature = "unzip")]
pub fn archive(file: &Path, parent: &Path) -> Result<String, Box<dyn std::error::Error>> {
    // Never let files left by an earlier run fill gaps in this week's release.
    let temp = tempfile::tempdir_in(parent)?;
    nhs_trud::unzip(file, temp.path())?;
    let summary = directory(temp.path())?;
    temp.close()?;
    Ok(summary)
}
