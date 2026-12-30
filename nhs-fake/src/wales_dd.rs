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

/// NHS Wales Data Dictionary Administrative Category reference codes.
const ADMIN_CATEGORIES: [(&str, &str); 6] = [
    ("01", "NHS Patient"),
    ("02", "Private Patient"),
    ("03", "Amenity Patient"),
    ("04", "Category II Patient"),
    ("98", "Not applicable"),
    ("99", "Administrative Category Code not known"),
];

/// NHS Wales Data Dictionary 2-character Ethnic Group reference codes.
const ETHNIC_GROUPS: [(&str, &str, &str); 18] = [
    (
        "AZ",
        "White",
        "Welsh / English / Scottish / Northern Irish / British",
    ),
    ("BZ", "White", "Irish"),
    ("CZ", "White", "Any other White background"),
    (
        "DZ",
        "Mixed / Multiple ethnic groups",
        "White and Black Caribbean",
    ),
    (
        "EZ",
        "Mixed / Multiple ethnic groups",
        "White and Black African",
    ),
    ("FZ", "Mixed / Multiple ethnic groups", "White and Asian"),
    (
        "GZ",
        "Mixed / Multiple ethnic groups",
        "Any other Mixed / Multiple ethnic background",
    ),
    ("HZ", "Asian or Asian British", "Indian"),
    ("JZ", "Asian or Asian British", "Pakistani"),
    ("KZ", "Asian or Asian British", "Bangladeshi"),
    ("LZ", "Asian or Asian British", "Any other Asian background"),
    (
        "MZ",
        "Black, Black British, Caribbean or African",
        "Caribbean",
    ),
    (
        "NZ",
        "Black, Black British, Caribbean or African",
        "African",
    ),
    (
        "PZ",
        "Black, Black British, Caribbean or African",
        "Any other Black, Black British, or Caribbean background",
    ),
    ("RZ", "Other ethnic group", "Chinese"),
    ("SZ", "Other ethnic group", "Any other ethnic group"),
    ("ZZ", "Not stated", "Not stated"),
    ("99", "Not known", "Not known"),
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
    /// code list (`01`..`99`).
    pub fn write_wales_dd_administrative_categories<W: Write>(
        &self,
        mut writer: W,
    ) -> io::Result<()> {
        writeln!(writer, "{ADMIN_CATEGORY_HEADER}")?;
        for (code, description) in ADMIN_CATEGORIES {
            writeln!(writer, "{code},{description},ACTIVE,2009-10-01,")?;
        }
        writer.flush()
    }

    /// Write the NHS Wales Data Dictionary 2-character Ethnic Group reference
    /// code list.
    pub fn write_wales_dd_ethnic_groups<W: Write>(&self, mut writer: W) -> io::Result<()> {
        writeln!(writer, "{ETHNIC_GROUP_HEADER}")?;
        for (code, broad, description) in ETHNIC_GROUPS {
            writeln!(
                writer,
                "\"{code}\",\"{broad}\",\"{description}\",\"ACTIVE\",\"2009-10-01\",\"\""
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
