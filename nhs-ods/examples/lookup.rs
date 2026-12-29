//! Look ODS codes up in the published CSV exports.
//!
//!     cargo run -p nhs-ods --example lookup -- DIR CODE...
//!
//! DIR holds any of epraccur.csv, etr.csv, wlhb.csv, ets.csv, wlhbsite.csv,
//! eccg.csv, eauth.csv, and epcn.csv, from ODS Data Search and Export.

use nhs_ods::{
    Directory, Lookup, read_gp_practices, read_local_health_board_sites, read_local_health_boards,
    read_nhs_england_regions, read_nhs_trust_sites, read_nhs_trusts, read_primary_care_networks,
    read_sub_icb_locations,
};
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let dir = args.next().ok_or("usage: lookup DIR CODE...")?;
    let dir = Path::new(&dir);
    let mut ods = Directory::new();
    for (file, read) in [
        ("epraccur.csv", read_gp_practices as fn(std::fs::File) -> _),
        ("etr.csv", read_nhs_trusts),
        ("wlhb.csv", read_local_health_boards),
        ("ets.csv", read_nhs_trust_sites),
        ("wlhbsite.csv", read_local_health_board_sites),
        ("eccg.csv", read_sub_icb_locations),
        ("eauth.csv", read_nhs_england_regions),
        ("epcn.csv", read_primary_care_networks),
    ] {
        let path = dir.join(file);
        if path.is_file() {
            ods.extend(read(std::fs::File::open(path)?)?);
        }
    }
    eprintln!("loaded {} organisations", ods.len());
    for code in args {
        match ods.lookup(&code) {
            Lookup::Unknown => println!("{code}: unknown"),
            found => {
                let o = found.organisation().unwrap();
                let state = if found.is_open() { "open" } else { "closed" };
                let date =
                    |d: Option<jiff::civil::Date>| d.map_or("-".to_owned(), |d| d.to_string());
                println!(
                    "{}: {} ({}, {state}) opened {} closed {}",
                    o.code,
                    o.name,
                    o.kind,
                    date(o.open_date),
                    date(o.close_date)
                );
            }
        }
    }
    Ok(())
}
