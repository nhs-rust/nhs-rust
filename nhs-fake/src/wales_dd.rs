//! Fake NHS Wales Data Dictionary (`datadictionary.wales.nhs.uk`) reference
//! code lists.

use crate::rng::Rng;
use crate::{Fake, OrganisationKind};
use std::io::{self, Write};

const ORG_HEADER: &str =
    "Code,Name,OrganisationType,NationalGrouping,Status,EffectiveFrom,EffectiveTo";
const SPECIALTY_HEADER: &str = "Code,Name,CodeType,Status,EffectiveFrom,EffectiveTo";
const ADMIN_CATEGORY_HEADER: &str = "Code,Description,Status,EffectiveFrom,EffectiveTo";
const ETHNIC_GROUP_HEADER: &str = "Code,BroadCategory,Description,Status,EffectiveFrom,EffectiveTo";
const GEOGRAPHY_HEADER: &str = "ClusterCode,ClusterName,LocalHealthBoardCode,LocalHealthBoardName,NationalGrouping,Status,EffectiveFrom,EffectiveTo";

const SPECIALTY_ROOTS: [&str; 10] = [
    "General Medicine",
    "General Surgery",
    "Trauma and Orthopaedics",
    "Paediatrics",
    "Obstetrics and Gynaecology",
    "Cardiology",
    "Respiratory Medicine",
    "Neurology",
    "Emergency Medicine",
    "Clinical Oncology",
];

const CLUSTER_AREAS: [&str; 8] = [
    "NORTH", "SOUTH", "EAST", "WEST", "CENTRAL", "VALLEY", "COAST", "BAY",
];

/// The [Administrative Category] codes of the NHS Wales Data Dictionary, each
/// with the first words of its meaning. All are valid from 1 April 1999.
///
/// [Administrative Category]: https://www.datadictionary.wales.nhs.uk/WordDocuments/administrativecategory.htm
const ADMIN_CATEGORIES: [(&str, &str); 4] = [
    ("01", "NHS Patient"),
    ("02", "Private Patient"),
    ("03", "Amenity Patient"),
    ("04", "Category II patient (for diagnostic requests only)"),
];

/// The [Ethnic Group] codes of the NHS Wales Data Dictionary, in its order,
/// with the date each became valid. The second character is `Z`, for no local
/// breakdown.
///
/// [Ethnic Group]: https://www.datadictionary.wales.nhs.uk/WordDocuments/ethnicgroup.htm
const ETHNIC_GROUPS: [(&str, &str, &str, &str); 17] = [
    (
        "AZ",
        "White",
        "Any White Background, including Welsh, English, Scottish, Northern Irish, Irish, British",
        "2002-04-01",
    ),
    ("BZ", "White", "Gypsy or Irish Traveller", "2017-04-01"),
    (
        "DZ",
        "Mixed / Multiple Ethnic Group",
        "White and Black Caribbean",
        "2002-04-01",
    ),
    (
        "EZ",
        "Mixed / Multiple Ethnic Group",
        "White and Black African",
        "2002-04-01",
    ),
    (
        "FZ",
        "Mixed / Multiple Ethnic Group",
        "White and Asian",
        "2002-04-01",
    ),
    (
        "GZ",
        "Mixed / Multiple Ethnic Group",
        "Any other mixed background / multiple ethnic background",
        "2002-04-01",
    ),
    ("HZ", "Asian or Asian British", "Indian", "2002-04-01"),
    ("JZ", "Asian or Asian British", "Pakistani", "2002-04-01"),
    ("KZ", "Asian or Asian British", "Bangladeshi", "2002-04-01"),
    ("RZ", "Asian or Asian British", "Chinese", "2002-04-01"),
    (
        "LZ",
        "Asian or Asian British",
        "Any other Asian background",
        "2002-04-01",
    ),
    ("MZ", "Black or Black British", "Caribbean", "2002-04-01"),
    ("NZ", "Black or Black British", "African", "2002-04-01"),
    (
        "PZ",
        "Black or Black British",
        "Any other Black background",
        "2002-04-01",
    ),
    ("TZ", "Other Ethnic Groups", "Arab", "2017-04-01"),
    (
        "SZ",
        "Other Ethnic Groups",
        "Any other ethnic group",
        "2002-04-01",
    ),
    ("ZZ", "Not Stated", "Not stated", "2002-04-01"),
];

const CLUSTERS_PER_BOARD: usize = 6;

impl Fake {
    /// Write `count` fake NHS Wales Data Dictionary organisation reference rows
    /// (`Local Health Board`, `NHS Trust`, and `Special Health Authority`).
    ///
    /// Local Health Board rows reuse the exact codes and names of
    /// [`OrganisationKind::LocalHealthBoard`] for the same seed so they join
    /// directly to `wlhb.csv` and `wpd.csv`.
    pub fn write_wales_dd_organisations<W: Write>(
        &self,
        count: usize,
        mut writer: W,
    ) -> io::Result<()> {
        Self::check_count(count)?;
        writeln!(writer, "{ORG_HEADER}")?;
        let mut board_index = 0usize;
        let mut trust_index = 0usize;
        let mut sha_index = 0usize;
        for index in 0..count {
            let (code, name, kind, open, close) = match index % 5 {
                0..=2 => {
                    let org = self.organisation(OrganisationKind::LocalHealthBoard, board_index);
                    board_index += 1;
                    (
                        org.code,
                        org.name,
                        "Local Health Board",
                        iso_date(&org.open),
                        iso_date(&org.close),
                    )
                }
                3 => {
                    trust_index += 1;
                    let mut rng = Rng::new(self.seed, 30, trust_index as u64);
                    let closed = trust_index.is_multiple_of(8);
                    let open = format!("{}-04-01", 1995 + rng.below(20));
                    let close = if closed {
                        format!("{}-03-31", 2018 + rng.below(8))
                    } else {
                        String::new()
                    };
                    (
                        format!("ZWT{trust_index:03}"),
                        format!("EXAMPLE WELSH NHS TRUST {trust_index}"),
                        "NHS Trust",
                        open,
                        close,
                    )
                }
                _ => {
                    sha_index += 1;
                    let mut rng = Rng::new(self.seed, 31, sha_index as u64);
                    let closed = sha_index.is_multiple_of(8);
                    let open = format!("{}-04-01", 2018 + rng.below(7));
                    let close = if closed {
                        format!("{}-03-31", 2025 + rng.below(2))
                    } else {
                        String::new()
                    };
                    (
                        format!("ZWA{sha_index:03}"),
                        format!("EXAMPLE WELSH SPECIAL HEALTH AUTHORITY {sha_index}"),
                        "Special Health Authority",
                        open,
                        close,
                    )
                }
            };
            let status = if close.is_empty() {
                "ACTIVE"
            } else {
                "INACTIVE"
            };
            writeln!(writer, "{code},{name},{kind},W00,{status},{open},{close}")?;
        }
        writer.flush()
    }

    /// Write `count` fake NHS Wales Data Dictionary Main Specialty / Treatment
    /// Function reference code rows.
    pub fn write_wales_dd_specialties<W: Write>(
        &self,
        count: usize,
        mut writer: W,
    ) -> io::Result<()> {
        Self::check_count(count)?;
        writeln!(writer, "{SPECIALTY_HEADER}")?;
        for index in 0..count {
            let number = index + 1;
            let mut rng = Rng::new(self.seed, 32, index as u64);
            let root = rng.pick(&SPECIALTY_ROOTS);
            let code_type = if index.is_multiple_of(2) {
                "Main Specialty"
            } else {
                "Treatment Function"
            };
            let closed = index % 8 == 7;
            let open = format!("{}-04-01", 2000 + rng.below(20));
            let close = if closed {
                format!("{}-03-31", 2021 + rng.below(5))
            } else {
                String::new()
            };
            let status = if closed { "INACTIVE" } else { "ACTIVE" };
            writeln!(
                writer,
                "Z{number:03},Example {root} {number},{code_type},{status},{open},{close}"
            )?;
        }
        writer.flush()
    }

    /// Write the NHS Wales Data Dictionary Administrative Category reference
    /// code list (`01` to `04`).
    /// These are the published codes, not invented ones.
    pub fn write_wales_dd_administrative_categories<W: Write>(
        &self,
        mut writer: W,
    ) -> io::Result<()> {
        writeln!(writer, "{ADMIN_CATEGORY_HEADER}")?;
        for (code, description) in ADMIN_CATEGORIES {
            writeln!(writer, "{code},{description},ACTIVE,1999-04-01,")?;
        }
        writer.flush()
    }

    /// Write the NHS Wales Data Dictionary 2-character Ethnic Group reference
    /// code list. These are the published codes, not invented ones.
    pub fn write_wales_dd_ethnic_groups<W: Write>(&self, mut writer: W) -> io::Result<()> {
        writeln!(writer, "{ETHNIC_GROUP_HEADER}")?;
        for (code, broad, description, from) in ETHNIC_GROUPS {
            writeln!(
                writer,
                "\"{code}\",\"{broad}\",\"{description}\",\"ACTIVE\",\"{from}\",\"\""
            )?;
        }
        writer.flush()
    }

    /// Write `count` fake NHS Wales Data Dictionary Primary Care Cluster /
    /// Welsh health geography mapping rows, each linked to an open fake Welsh
    /// Local Health Board (`ZW...`) from the same seed.
    pub fn write_wales_dd_health_geographies<W: Write>(
        &self,
        count: usize,
        mut writer: W,
    ) -> io::Result<()> {
        Self::check_count(count)?;
        writeln!(writer, "{GEOGRAPHY_HEADER}")?;
        for index in 0..count {
            let number = index + 1;
            let mut rng = Rng::new(self.seed, 33, index as u64);
            let mut board_index = index / CLUSTERS_PER_BOARD;
            if board_index % 8 == 7 {
                board_index -= 1;
            }
            let board = self.organisation(OrganisationKind::LocalHealthBoard, board_index);
            let area = rng.pick(&CLUSTER_AREAS);
            let closed = index % 8 == 7;
            let open = format!("{}-04-01", 2014 + rng.below(6));
            let close = if closed {
                format!("{}-03-31", 2022 + rng.below(4))
            } else {
                String::new()
            };
            let status = if closed { "INACTIVE" } else { "ACTIVE" };
            writeln!(
                writer,
                "ZC{number:04},EXAMPLE {area} CLUSTER {number},{},{},W00,{status},{open},{close}",
                board.code, board.name
            )?;
        }
        writer.flush()
    }
}

fn iso_date(yyyymmdd: &str) -> String {
    if yyyymmdd.len() == 8 {
        format!("{}-{}-{}", &yyyymmdd[..4], &yyyymmdd[4..6], &yyyymmdd[6..8])
    } else {
        String::new()
    }
}
