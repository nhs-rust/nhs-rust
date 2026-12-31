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
//! | 15 | Commissioner (`epraccur`) or operator (`ets`) |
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
//!
//! Primary care networks (`epcn`) have a layout of their own, with 12 columns:
//!
//! | Column | Field |
//! |---|---|
//! | 1 | Organisation code |
//! | 2 | Name |
//! | 3 | Sub-ICB location code |
//! | 4 | Sub-ICB location name |
//! | 5 | Open date (`YYYYMMDD`) |
//! | 6 | Close date (`YYYYMMDD`) |
//! | 7–11 | Address lines 1–5 |
//! | 12 | Postcode |

use crate::{
    Error, NetworkMembership, OdsCode, Organisation, OrganisationKind, PracticeSetting, Status,
    TrustSite,
};
use jiff::civil::Date;
use std::io::Read;
use std::ops::RangeInclusive;

/// Where a layout keeps each field, counting columns from 1.
struct Layout {
    address: RangeInclusive<usize>,
    postcode: usize,
    open_date: usize,
    close_date: usize,
    commissioner: usize,
}

const STANDARD: Layout = Layout {
    address: 5..=9,
    postcode: 10,
    open_date: 11,
    close_date: 12,
    commissioner: 15,
};

const NETWORK: Layout = Layout {
    address: 7..=11,
    postcode: 12,
    open_date: 5,
    close_date: 6,
    commissioner: 3,
};

/// The fewest columns in a row of either layout.
const MIN_COLUMNS: usize = 12;
/// The fewest columns in a row of `epcncorepartnerdetails`.
const MIN_MEMBERSHIP_COLUMNS: usize = 10;

/// Read a GP practice export (`epraccur.csv`).
pub fn read_gp_practices<R: Read>(reader: R) -> Result<Vec<Organisation>, Error> {
    read_standard(reader, OrganisationKind::GpPractice)
}

/// Read a GP practice export, keeping each prescribing setting as published as
/// well as its legacy number.
///
/// ```
/// let mut columns = [""; 27];
/// (columns[0], columns[25]) = ("Y99001", "RO331");
/// let found = nhs_ods::read_gp_practices_with_settings(columns.join(",").as_bytes())?;
/// assert_eq!(found[0].published_setting, "RO331");
/// assert_eq!(found[0].practice.prescribing_setting, None);
/// # Ok::<(), nhs_ods::Error>(())
/// ```
pub fn read_gp_practices_with_settings<R: Read>(reader: R) -> Result<Vec<PracticeSetting>, Error> {
    read_organisations(
        reader,
        OrganisationKind::GpPractice,
        |practice, _, setting| PracticeSetting {
            practice,
            published_setting: setting.to_owned(),
        },
    )
}

/// Read a community pharmacy / dispensary export (`edispensary.csv`, England and Wales).
pub fn read_dispensaries<R: Read>(reader: R) -> Result<Vec<Organisation>, Error> {
    read_standard(reader, OrganisationKind::Dispensary)
}

/// Read an NHS trust export (`etr.csv`).
pub fn read_nhs_trusts<R: Read>(reader: R) -> Result<Vec<Organisation>, Error> {
    read_standard(reader, OrganisationKind::NhsTrust)
}

/// Read NHS trust sites (`ets.csv`) for a [`Directory`](crate::Directory).
/// Use [`read_nhs_trust_sites_with_operators`] to keep the operating trust too.
pub fn read_nhs_trust_sites<R: Read>(reader: R) -> Result<Vec<Organisation>, Error> {
    read_standard(reader, OrganisationKind::NhsTrustSite)
}

/// Read NHS trust sites (`ets.csv`) with their optional operating trust codes.
///
/// ```
/// use nhs_ods::{Directory, read_nhs_trust_sites_with_operators, read_nhs_trusts};
///
/// let mut trusts = Directory::new();
/// trusts.extend(read_nhs_trusts(&b"RZZ,EXAMPLE TRUST,,,,,,,,,20010401,"[..])?);
/// let csv = "Z9Z01,EXAMPLE CLINIC,,,,,,,,,20100401,,,,RZZ";
/// for entry in read_nhs_trust_sites_with_operators(csv.as_bytes())? {
///     let trust = entry.operator.as_ref().and_then(|code| trusts.get(code));
///     assert_eq!(trust.unwrap().name, "EXAMPLE TRUST");
/// }
/// # Ok::<(), nhs_ods::Error>(())
/// ```
pub fn read_nhs_trust_sites_with_operators<R: Read>(reader: R) -> Result<Vec<TrustSite>, Error> {
    read_organisations(
        reader,
        OrganisationKind::NhsTrustSite,
        |site, operator, _| TrustSite { site, operator },
    )
}

/// Read Welsh local health board sites (`wlhbsite.csv`).
/// This report omits the operating board's code.
pub fn read_local_health_board_sites<R: Read>(reader: R) -> Result<Vec<Organisation>, Error> {
    read_standard(reader, OrganisationKind::LocalHealthBoardSite)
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
/// `REGION` and excludes `GOVERNMENT OFFICE`. Empty or blank input returns
/// an empty list. Nonblank input with no regions returns [`Error::NoRegions`].
pub fn read_nhs_england_regions<R: Read>(reader: R) -> Result<Vec<Organisation>, Error> {
    read_standard(reader, OrganisationKind::NhsEnglandRegion)
}

/// Read a primary care network export (`epcn.csv`).
///
/// It has 12 columns, not 27. The [`commissioner`](Organisation::commissioner)
/// is the Sub-ICB location. For the practices in each network, see
/// [`read_network_memberships`].
pub fn read_primary_care_networks<R: Read>(reader: R) -> Result<Vec<Organisation>, Error> {
    read_standard(reader, OrganisationKind::PrimaryCareNetwork)
}

/// Read which GP practices are, or were, core partners of which primary care
/// networks (`epcncorepartnerdetails.csv`).
///
/// A practice that changed network has a row for each. The export has 11 columns
/// and no header row: practice code and name, the practice's Sub-ICB location
/// code and name, network code and name, the network's Sub-ICB location code and
/// name, start date, end date, and whether the two Sub-ICB locations match. The
/// codes and dates are read; look the codes up in a [`Directory`](crate::Directory)
/// for the rest.
pub fn read_network_memberships<R: Read>(reader: R) -> Result<Vec<NetworkMembership>, Error> {
    let mut out = Vec::new();
    for row in rows(reader) {
        let row = row?;
        if row.is_empty() {
            continue;
        }
        row.need(MIN_MEMBERSHIP_COLUMNS)?;
        out.push(NetworkMembership {
            practice: row.code(1)?,
            network: row.code(5)?,
            start_date: row.date(9, "start date")?,
            end_date: row.date(10, "end date")?,
        });
    }
    Ok(out)
}

/// Read an export of any kind, labelling each row with `kind`.
///
/// All kinds use the ODS standard layout, except for primary care networks.
/// To retain trust site operators, use [`read_nhs_trust_sites_with_operators`].
pub fn read_standard<R: Read>(
    reader: R,
    kind: OrganisationKind,
) -> Result<Vec<Organisation>, Error> {
    read_organisations(reader, kind, |organisation, _, _| organisation)
}

fn read_organisations<R: Read, T>(
    reader: R,
    kind: OrganisationKind,
    project: impl Fn(Organisation, Option<OdsCode>, &str) -> T,
) -> Result<Vec<T>, Error> {
    let is_gp = kind == OrganisationKind::GpPractice;
    let has_status = matches!(
        kind,
        OrganisationKind::GpPractice | OrganisationKind::Dispensary
    );
    let is_network = kind == OrganisationKind::PrimaryCareNetwork;
    let layout = if is_network { NETWORK } else { STANDARD };
    let mut out = Vec::new();
    let mut skipped = false;
    for row in rows(reader) {
        let row = row?;
        if row.is_empty() {
            continue;
        }
        if kind == OrganisationKind::NhsEnglandRegion && !is_region(row.col(2)) {
            skipped = true;
            continue;
        }
        row.need(MIN_COLUMNS)?;
        // Empty for networks, which have other fields in these columns.
        let standard = |n: usize| if is_network { "" } else { row.col(n) };
        let organisation = Organisation {
            code: row.code(1)?,
            name: row.col(2).to_owned(),
            kind,
            national_grouping: standard(3).to_owned(),
            high_level_health_geography: standard(4).to_owned(),
            address: layout
                .address
                .clone()
                .map(|n| row.col(n))
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .collect(),
            postcode: row.col(layout.postcode).to_owned(),
            open_date: row.date(layout.open_date, "open date")?,
            close_date: row.date(layout.close_date, "close date")?,
            status: if has_status {
                Status::from_code(row.col(13))
            } else {
                None
            },
            commissioner: if is_gp || is_network {
                row.optional_code(layout.commissioner)?
            } else if kind == OrganisationKind::Dispensary {
                // "Current Care Organisation". A value that is not a code is
                // ignored, so that it cannot stop an export loading.
                OdsCode::new(row.col(24)).ok()
            } else {
                None
            },
            telephone: standard(18).to_owned(),
            prescribing_setting: if is_gp {
                prescribing_setting(row.col(26))
            } else {
                None
            },
        };
        let operator = if kind == OrganisationKind::NhsTrustSite {
            row.optional_code(15)?
        } else {
            None
        };
        out.push(project(organisation, operator, row.col(26)));
    }
    if skipped && out.is_empty() {
        return Err(Error::NoRegions);
    }
    Ok(out)
}

fn rows<R: Read>(reader: R) -> impl Iterator<Item = Result<Row, Error>> {
    let mut csv = csv::ReaderBuilder::new()
        .has_headers(false)
        .flexible(true)
        .from_reader(nhs_core::CsvInput::new(reader));
    std::iter::from_fn(move || {
        let mut record = csv::StringRecord::new();
        match csv.read_record(&mut record) {
            Ok(false) => None,
            Err(e) => Some(Err(e.into())),
            Ok(true) => {
                let end = csv.position();
                let line = csv
                    .get_ref()
                    .start_line_fields(end.byte(), end.line(), record.iter());
                record.trim();
                Some(Ok(Row { record, line }))
            }
        }
    })
}

/// A CSV row, with columns counted from 1.
struct Row {
    record: csv::StringRecord,
    line: u64,
}

impl Row {
    fn is_empty(&self) -> bool {
        self.record.iter().all(str::is_empty)
    }

    fn need(&self, expected: usize) -> Result<(), Error> {
        let found = self.record.len();
        if found < expected {
            return Err(Error::TooFewColumns {
                line: self.line,
                expected,
                found,
            });
        }
        Ok(())
    }

    /// The text of column `n`; empty if the row is shorter.
    fn col(&self, n: usize) -> &str {
        self.record.get(n - 1).unwrap_or("")
    }

    fn code(&self, n: usize) -> Result<OdsCode, Error> {
        OdsCode::new(self.col(n)).map_err(|_| Error::InvalidCodeAt {
            line: self.line,
            value: self.col(n).to_owned(),
        })
    }

    fn optional_code(&self, n: usize) -> Result<Option<OdsCode>, Error> {
        if self.col(n).is_empty() {
            Ok(None)
        } else {
            self.code(n).map(Some)
        }
    }

    fn date(&self, n: usize, column: &'static str) -> Result<Option<Date>, Error> {
        parse_date(self.col(n), self.line, column)
    }
}

fn is_region(name: &str) -> bool {
    let name = name.to_ascii_uppercase();
    name.contains("REGION") && !name.contains("GOVERNMENT OFFICE")
}

/// The prescribing setting number. Legacy files give it directly. Current
/// exports give pipe-separated ODS role ids, mapped here using the table in
/// the ODS Reference Data Catalogue (GP practices, column 26). Roles without a
/// legacy number, such as `RO268` (medicine supplier) and `RO331` (PCC
/// pharmacy), are ignored.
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
