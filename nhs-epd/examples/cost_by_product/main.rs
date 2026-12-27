//! Report monthly net ingredient cost and actual cost by practice status and product.
//!
//!     cargo run --release -p nhs-epd --example cost_by_product -- epd.csv epraccur.csv dmd/
//!
//! Supply the unzipped dm+d directory. Status is from the supplied ODS snapshot,
//! which may differ from the practice's status in the prescribing month.

#[path = "../common/mod.rs"]
mod common;
mod report;

use nhs_dmd::Release;
use nhs_epd::Reader;
use nhs_ods::read_gp_practices;
use std::fs::File;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [epd, ods, dmd] = args.as_slice() else {
        return Err("usage: cost_by_product EPD.csv epraccur.csv DMD_DIRECTORY".into());
    };
    let rows = Reader::from_path(epd)?;
    let directory = read_gp_practices(File::open(ods)?)?.into_iter().collect();
    let release = Release::from_dir(dmd)?;
    report::write(rows, &directory, &release, std::io::stdout().lock())
}
