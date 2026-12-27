//! Total net ingredient cost (NIC) by practice for one monthly EPD CSV file,
//! streaming it a row at a time: memory grows with the number of practices
//! (about 10,000), not the number of rows (about 17 million).
//!
//!     cargo run --release -p nhs-epd --example nic_by_practice -- epd_snomed_202609.csv > nic.csv
//!
//! Pass `-` to read standard input, for example straight from a download:
//!
//!     curl -sL URL | cargo run --release -p nhs-epd --example nic_by_practice -- -
//!
//! Output is CSV, one line per practice code, sorted by code:
//! `YEAR_MONTH,PRACTICE_CODE,PRACTICE_NAME,ITEMS,NIC`.

#[path = "../common/mod.rs"]
mod common;
mod report;
use std::io::Read;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args()
        .nth(1)
        .ok_or("usage: nic_by_practice FILE.csv (or - for stdin)")?;
    let input: Box<dyn Read> = if path == "-" {
        Box::new(std::io::stdin().lock())
    } else {
        Box::new(std::fs::File::open(&path)?)
    };

    report::write(input, std::io::stdout().lock())
}
