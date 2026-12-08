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

use nhs_epd::{Decimal, Reader, YearMonth};
use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufWriter, Read, Write};

#[derive(Default)]
struct Total {
    name: String,
    items: u64,
    nic: Decimal,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args()
        .nth(1)
        .ok_or("usage: nic_by_practice FILE.csv (or - for stdin)")?;
    let input: Box<dyn Read> = if path == "-" {
        Box::new(std::io::stdin().lock())
    } else {
        Box::new(std::fs::File::open(&path)?)
    };

    let mut totals: BTreeMap<String, Total> = BTreeMap::new();
    let mut months: BTreeSet<YearMonth> = BTreeSet::new();
    let mut rows: u64 = 0;
    for row in Reader::new(input)? {
        let row = row?;
        rows += 1;
        months.insert(row.year_month);
        let total = totals.entry(row.practice_code).or_default();
        if total.name.is_empty() {
            total.name = row.practice_name;
        }
        total.items += row.items;
        total.nic += row.nic;
    }

    let month = months
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(" ");
    let mut out = BufWriter::new(std::io::stdout().lock());
    writeln!(out, "YEAR_MONTH,PRACTICE_CODE,PRACTICE_NAME,ITEMS,NIC")?;
    for (code, t) in &totals {
        let name = t.name.replace('"', "\"\"");
        writeln!(out, "{month},{code},\"{name}\",{},{}", t.items, t.nic)?;
    }
    out.flush()?;

    let nic: Decimal = totals.values().map(|t| t.nic).sum();
    let items: u64 = totals.values().map(|t| t.items).sum();
    eprintln!(
        "{rows} rows, {} practices, {items} items, NIC £{nic} ({month})",
        totals.len()
    );
    Ok(())
}
