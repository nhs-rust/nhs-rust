use crate::common;
use nhs_epd::{Decimal, Reader};
use std::collections::BTreeMap;
use std::io::{Read, Write};

#[derive(Default)]
struct Total {
    name: String,
    items: u64,
    nic: Decimal,
}

pub fn write(input: impl Read, output: impl Write) -> Result<(), Box<dyn std::error::Error>> {
    let mut totals: BTreeMap<String, Total> = BTreeMap::new();
    let mut month = None;
    let mut rows: u64 = 0;
    for row in Reader::new(input)? {
        let row = row?;
        rows = rows.checked_add(1).ok_or("row count overflow")?;
        let first = month.get_or_insert(row.year_month);
        if *first != row.year_month {
            return Err(format!("expected one month, found {first} and {}", row.year_month).into());
        }
        let total = totals.entry(row.practice_code).or_default();
        if total.name.is_empty() {
            total.name = row.practice_name;
        }
        total.items = total
            .items
            .checked_add(row.items)
            .ok_or("item total overflow")?;
        total.nic = common::add(total.nic, row.nic)?;
    }

    let month = month.map(|m| m.to_string()).unwrap_or_default();
    // Validate the summary as well as every practice before emitting any CSV.
    let nic = totals
        .values()
        .map(|t| t.nic)
        .try_fold(Decimal::ZERO, common::add)?;
    let items = totals
        .values()
        .map(|t| t.items)
        .try_fold(0_u64, u64::checked_add)
        .ok_or("item total overflow")?;
    let mut out = csv::Writer::from_writer(output);
    out.write_record([
        "YEAR_MONTH",
        "PRACTICE_CODE",
        "PRACTICE_NAME",
        "ITEMS",
        "NIC",
    ])?;
    for (code, t) in &totals {
        out.write_record([
            &month,
            code,
            &t.name,
            &t.items.to_string(),
            &t.nic.to_string(),
        ])?;
    }
    out.flush()?;

    eprintln!(
        "{rows} rows, {} practices, {items} items, NIC £{nic} ({month})",
        totals.len()
    );
    Ok(())
}
