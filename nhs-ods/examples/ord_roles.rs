//! Filter a saved ORD search page using the role dates in each detail file.
//!
//!     cargo run -p nhs-ods --features ord --example ord_roles -- RO318 2024-04-01 search.xml DIR
//!
//! Save each detail response as DIR/CODE.xml, with the code in upper case.

use nhs_ods::{Date, ord};
use std::{fs::File, path::Path};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [role, date, search, dir] = args.as_slice() else {
        return Err("usage: ord_roles ROLE YYYY-MM-DD SEARCH.xml DIR".into());
    };
    let date = Date::strptime("%Y-%m-%d", date)?;
    for code in ord::read_search_codes(File::open(search)?)? {
        let path = Path::new(dir).join(format!("{code}.xml"));
        let file = File::open(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let org = ord::read_organisation(file).map_err(|e| format!("{}: {e}", path.display()))?;
        if org.code != code {
            return Err(
                format!("{} contains {} instead of {code}", path.display(), org.code).into(),
            );
        }
        if org.has_operational_role_on(role, date) {
            println!("{} {}", org.code, org.name);
        }
    }
    Ok(())
}
