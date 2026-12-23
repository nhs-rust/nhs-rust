//! Readers for the ODS standard CSV exports.
//!
//! The ODS standard layout has 27 columns and no header row:
//!
//! | Column | Field |
//! |---|---|
//! | 1 | Organisation code |
//! | 2 | Name |
//! | 3 | National grouping |
//! | 4 | High level health geography |
//! | 5–9 | Address lines 1–5 |
//! | 10 | Postcode |
//! | 11 | Open date (`YYYYMMDD`) |
//! | 12 | Close date (`YYYYMMDD`) |
//! | 13 | Status (`epraccur`: `ACTIVE`, `INACTIVE`, `DORMANT`, `PROPOSED`; legacy A, C, D, P) |
//! | 14 | Organisation sub-type code (`epraccur`) |
//! | 15 | Commissioner (`epraccur`) |
//! | 16 | Join provider/purchaser date (`epraccur`) |
//! | 17 | Left provider/purchaser date (`epraccur`) |
//! | 18 | Contact telephone number |
//! | 19–21 | Null |
//! | 22 | Amended record indicator |
//! | 23 | Null |
//! | 24 | Provider/purchaser (`epraccur`) |
//! | 25 | Null |
//! | 26 | Prescribing setting (`epraccur`: role ids such as `RO76`; legacy digit) |
//! | 27 | Null |
//!
//! Files must be UTF-8, as the current ODS exports are. A byte that is not UTF-8
//! is an error, not a replacement character, so convert older files first.
//!
//! Only columns 1, 2, 11, and 12 are required; rows may have fewer than 27
//! columns. Readers do not check which export a file is, so pass each file to
//! the reader for its kind.

use crate::{Error, OdsCode, Organisation, OrganisationKind, Status};
use jiff::civil::Date;
use std::io::Read;

const MIN_COLUMNS: usize = 12;

/// Read a GP practice export (`epraccur.csv`).
pub fn read_gp_practices<R: Read>(reader: R) -> Result<Vec<Organisation>, Error> {
    read_standard(reader, OrganisationKind::GpPractice)
}

/// Read an NHS trust export (`etr.csv`).
pub fn read_nhs_trusts<R: Read>(reader: R) -> Result<Vec<Organisation>, Error> {
    read_standard(reader, OrganisationKind::NhsTrust)
}

/// Read a Welsh local health board export (`wlhb.csv`).
pub fn read_local_health_boards<R: Read>(reader: R) -> Result<Vec<Organisation>, Error> {
    read_standard(reader, OrganisationKind::LocalHealthBoard)
}

/// Read a Sub-ICB location export (`eccg.csv`).
pub fn read_sub_icb_locations<R: Read>(reader: R) -> Result<Vec<Organisation>, Error> {
    read_standard(reader, OrganisationKind::SubIcbLocation)
}

/// Read an NHS England region export (`eauth.csv`).
///
/// The file also lists government office regions (with one-letter codes), Welsh
/// bodies, and former IT programmes. Rows are kept only if the name contains
/// `REGION` but not `GOVERNMENT OFFICE`; the rest are skipped. If every row was
/// skipped, the result is [`Error::NoRegions`].
pub fn read_nhs_england_regions<R: Read>(reader: R) -> Result<Vec<Organisation>, Error> {
    read_standard(reader, OrganisationKind::NhsEnglandRegion)
}

/// Read any export in the ODS standard layout, labelling each row with `kind`.
pub fn read_standard<R: Read>(
    reader: R,
    kind: OrganisationKind,
) -> Result<Vec<Organisation>, Error> {
    let mut csv = csv::ReaderBuilder::new()
        .has_headers(false)
        .flexible(true)
        .trim(csv::Trim::All)
        .from_reader(reader);
    let mut out = Vec::new();
    let mut skipped = false;
    for record in csv.records() {
        let record = record?;
        let line = record.position().map_or(0, |p| p.line());
        if record.iter().all(str::is_empty) {
            continue;
        }
        if kind == OrganisationKind::NhsEnglandRegion && !is_region(record.get(1).unwrap_or("")) {
            skipped = true;
            continue;
        }
        if record.len() < MIN_COLUMNS {
            return Err(Error::TooFewColumns {
                line,
                expected: MIN_COLUMNS,
                found: record.len(),
            });
        }
        let col = |n: usize| record.get(n - 1).unwrap_or("");
        let code = OdsCode::new(col(1)).map_err(|_| Error::InvalidCodeAt {
            line,
            value: col(1).to_owned(),
        })?;
        let date = |n: usize, column: &'static str| parse_date(col(n), line, column);
        let is_gp = kind == OrganisationKind::GpPractice;
        out.push(Organisation {
            code,
            name: col(2).to_owned(),
            kind,
            national_grouping: col(3).to_owned(),
            high_level_health_geography: col(4).to_owned(),
            address: (5..=9)
                .map(col)
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .collect(),
            postcode: col(10).to_owned(),
            open_date: date(11, "open date")?,
            close_date: date(12, "close date")?,
            status: if is_gp {
                Status::from_code(col(13))
            } else {
                None
            },
            telephone: col(18).to_owned(),
            prescribing_setting: if is_gp {
                prescribing_setting(col(26))
            } else {
                None
            },
        });
    }
    if skipped && out.is_empty() {
        return Err(Error::NoRegions);
    }
    Ok(out)
}

fn is_region(name: &str) -> bool {
    let name = name.to_ascii_uppercase();
    name.contains("REGION") && !name.contains("GOVERNMENT OFFICE")
}

/// The prescribing setting number. Legacy files give it directly. Current
/// exports give pipe-separated ODS role ids, mapped here using the table in
/// the ODS Reference Data Catalogue (GP practices, column 26). Roles without a
/// legacy number, such as `RO268` (medicine supplier), are ignored.
fn prescribing_setting(value: &str) -> Option<u8> {
    if let Ok(number) = value.parse() {
        return Some(number);
    }
    let has = |role: &str| value.split('|').any(|r| r == role);
    // Legacy setting 3 (walk-in centre and out of hours) is now two roles.
    if has("RO87") && has("RO80") {
        return Some(3);
    }
    value.split('|').find_map(|role| {
        Some(match role {
            "RO72" => 0,
            "RO87" => 1,
            "RO80" => 2,
            "RO76" => 4,
            "RO255" => 8,
            "RO247" => 9,
            "RO250" => 10,
            "RO252" => 11,
            "RO259" => 12,
            "RO249" => 13,
            "RO246" => 14,
            "RO245" => 15,
            "RO260" => 16,
            "RO257" => 17,
            "RO256" => 18,
            "RO251" => 19,
            "RO248" => 20,
            "RO254" => 21,
            "RO258" => 22,
            "RO253" => 24,
            "RO82" => 25,
            "RO321" => 26,
            "RO323" => 27,
            _ => return None,
        })
    })
}

fn parse_date(s: &str, line: u64, column: &'static str) -> Result<Option<Date>, Error> {
    if s.is_empty() {
        return Ok(None);
    }
    let invalid = || Error::InvalidDate {
        line,
        column,
        value: s.to_owned(),
    };
    // strptime allows variable-width fields, but ODS dates are fixed-width.
    if s.len() != 8 || !s.bytes().all(|b| b.is_ascii_digit()) {
        return Err(invalid());
    }
    Date::strptime("%Y%m%d", s).map(Some).map_err(|_| invalid())
}
