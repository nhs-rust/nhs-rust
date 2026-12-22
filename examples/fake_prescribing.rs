//! Join fake GP practices to fake prescribing rows, using only the `nhs` crate.
//!
//!     cargo run --example fake_prescribing --features epd,fake
//!
//! Nothing here is real NHS data.

use nhs::epd::{Decimal, Reader};
use nhs::fake::{Fake, OrganisationKind};
use nhs::ods::{Directory, read_gp_practices};
use std::collections::BTreeMap;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let fake = Fake::new(42);
    let mut practices = Vec::new();
    fake.write_ods(OrganisationKind::GpPractice, 5, &mut practices)?;
    let mut prescribing = Vec::new();
    fake.write_epd(2026, 9, 5, 1_000, &mut prescribing)?;

    let directory: Directory = read_gp_practices(practices.as_slice())?
        .into_iter()
        .collect();

    // Total net ingredient cost by practice, in exact decimals.
    let mut totals: BTreeMap<String, Decimal> = BTreeMap::new();
    for row in Reader::new(prescribing.as_slice())? {
        let row = row?;
        *totals.entry(row.practice_code).or_default() += row.nic;
    }

    for (code, nic) in totals {
        let code = nhs::OdsCode::new(&code)?;
        let name = directory.get(&code).map_or("unknown", |o| o.name.as_str());
        println!("{code}  £{nic:>10}  {name}");
    }
    Ok(())
}
