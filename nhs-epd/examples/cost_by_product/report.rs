use nhs_dmd::Release;
use nhs_epd::{Decimal, Reader};
use nhs_ods::{Directory, Lookup};
use std::collections::{BTreeMap, HashMap};
use std::io::{Read, Write};

#[derive(Default)]
struct Costs {
    nic: Decimal,
    actual: Decimal,
}

pub fn write(
    rows: Reader<impl Read>,
    directory: &Directory,
    release: &Release,
    output: impl Write,
) -> Result<(), Box<dyn std::error::Error>> {
    // Index both product types by SNOMED code, borrowing names from the release.
    let mut products = HashMap::new();
    for vmp in &release.vmp.vmps.items {
        products.insert(vmp.id.0, ("VMP", vmp.name.as_str()));
    }
    for amp in &release.amp.amps.items {
        products.insert(amp.id.0, ("AMP", amp.name.as_str()));
    }

    let mut totals = BTreeMap::new();
    for row in rows {
        let row = row?;
        let status = match row.practice_ods_code().map(|code| directory.lookup(code)) {
            Some(Lookup::Open(_)) => "open",
            Some(Lookup::Closed(_)) => "closed",
            Some(Lookup::Unknown) | None => "unknown",
        };
        // Keep distinct BNF presentations separate when there is no SNOMED code.
        let bnf = row
            .snomed_code
            .is_none()
            .then_some(row.bnf_presentation_code);
        let key = (row.year_month, status, row.snomed_code, bnf);
        let costs = totals.entry(key).or_insert_with(Costs::default);
        costs.nic += row.nic;
        costs.actual += row.actual_cost;
    }

    let mut csv = csv::Writer::from_writer(output);
    csv.write_record([
        "YEAR_MONTH",
        "PRACTICE_STATUS",
        "SNOMED_CODE",
        "BNF_FALLBACK",
        "PRODUCT_TYPE",
        "PRODUCT_NAME",
        "NIC",
        "ACTUAL_COST",
    ])?;
    for ((month, status, code, bnf), costs) in totals {
        let (kind, name) = code
            .and_then(|id| products.get(&id).copied())
            .unwrap_or(("unknown", ""));
        csv.write_record([
            &month.to_string(),
            status,
            &code.map(|id| id.to_string()).unwrap_or_default(),
            &bnf.unwrap_or_default(),
            kind,
            name,
            &costs.nic.to_string(),
            &costs.actual.to_string(),
        ])?;
    }
    csv.flush()?;
    Ok(())
}
