//! Fake NWSSP NHS Wales Monthly GP Prescribing Data Extract files.

use crate::epd::{PRODUCTS, pounds, product};
use crate::rng::Rng;
use crate::{Fake, OrganisationKind};
use std::io::{self, Write};

const GP_DATA_HEADER: &str =
    "HB,Locality,PracticeID,BNFCode,BNFName,Items,NIC,ActCost,Quantity,DDD,ADQ,Period";
// The space before `Chemical` is in the published file.
const CHEM_HEADER: &str = "BNFChemical, Chemical";
const ADDRESS_HEADER: &str =
    "Period,PsuPracticeCode,PracticeId,Locality,Street,Area,Posttown,County,Postcode,ClusterID";

const QUANTITIES: [u64; 5] = [7, 14, 28, 56, 84];
const PRACTICES_PER_BOARD: usize = 5;

impl Fake {
    /// Check the arguments to [`Self::write_wpd`] before creating any files.
    pub fn validate_wpd(
        &self,
        year: u16,
        month: u8,
        practices: usize,
        rows: usize,
    ) -> io::Result<()> {
        self.validate_epd(year, month, practices, rows)
    }

    /// Write `rows` fake NWSSP Welsh GP prescribing rows (`GPDataYYYYMM`
    /// layout) for `year` and `month`, with a header row.
    ///
    /// Each row references an open fake GP practice (`ZZ...`) and an open fake
    /// Welsh Local Health Board (`ZW...`) generated with the same seed, plus
    /// one of the first six invented medicines so it joins to `wlhb.csv`,
    /// `epraccur.csv`, `ChemSubstance`, `Address`, and dm+d.
    pub fn write_wpd<W: Write>(
        &self,
        year: u16,
        month: u8,
        practices: usize,
        rows: usize,
        mut writer: W,
    ) -> io::Result<()> {
        self.validate_wpd(year, month, practices, rows)?;
        let month_text = format!("{year:04}{month:02}");
        writeln!(writer, "{GP_DATA_HEADER}")?;
        let period = u64::from(year) * 100 + u64::from(month);
        let month_seed = Rng::new(self.seed, 25, period).next();
        for row in 0..rows {
            let mut rng = Rng::new(month_seed, 26, row as u64);
            let start = rng.below(practices as u64) as usize;
            let (practice_index, org) = self
                .open_practice_with_index(&month_text, start, practices)
                .expect("one is open, as checked above");
            let hb = self.welsh_board_for(practice_index);
            let locality = locality(practice_index);
            let index = rng.below(PRODUCTS.len() as u64) as usize;
            let prod = product(index);
            let quantity = *rng.pick(&QUANTITIES);
            let items = 1 + rng.below(20);
            let total = quantity * items;
            let nic = total * prod.unit_pence;
            let actual = nic * 93 / 100;
            let chemical = format!("ZZ{:07}", index + 1);
            writeln!(
                writer,
                "{},{locality},{},{chemical}AAAAAA,{},{items},{},{},{total},{total},{total},{month_text}",
                hb.code,
                org.code,
                prod.name,
                pounds(nic),
                pounds(actual),
            )?;
        }
        writer.flush()
    }

    /// Write the companion NWSSP `ChemSubstance` lookup CSV for the invented
    /// prescribing medicines.
    pub fn write_wpd_chemical_substances<W: Write>(&self, mut writer: W) -> io::Result<()> {
        writeln!(writer, "{CHEM_HEADER}")?;
        for (index, (substance, _, _, _)) in PRODUCTS.iter().enumerate() {
            writeln!(writer, "ZZ{:07},{substance}", index + 1)?;
        }
        writer.flush()
    }

    /// Write the companion NWSSP `Address` lookup CSV for `practices` fake GP
    /// practices in `year`/`month`. As in the published file, the practice name
    /// is in `Street`, and there is no health board column.
    pub fn write_wpd_addresses<W: Write>(
        &self,
        year: u16,
        month: u8,
        practices: usize,
        mut writer: W,
    ) -> io::Result<()> {
        if !(1..=12).contains(&month) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "month must be 1 to 12",
            ));
        }
        if year > 9999 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "year must be at most 9999",
            ));
        }
        Self::check_count(practices)?;
        let period = format!("{year:04}{month:02}");
        writeln!(writer, "{ADDRESS_HEADER}")?;
        for index in 0..practices {
            let org = self.organisation(OrganisationKind::GpPractice, index);
            writeln!(
                writer,
                "{period},{},{},,{},{},{},EXAMPLE WALES,{},99{:03}",
                900_000 + index,
                org.code,
                org.name,
                org.address,
                org.town,
                org.postcode,
                board_index(index) % 1000
            )?;
        }
        writer.flush()
    }

    fn welsh_board_for(&self, practice_index: usize) -> crate::ods::Organisation {
        self.organisation(
            OrganisationKind::LocalHealthBoard,
            board_index(practice_index),
        )
    }
}

/// The fake board of a practice, skipping each eighth board, which is closed.
fn board_index(practice_index: usize) -> usize {
    let index = practice_index / PRACTICES_PER_BOARD;
    if index % 8 == 7 { index - 1 } else { index }
}

/// A three-character locality code, the width NWSSP publishes.
fn locality(practice_index: usize) -> String {
    format!("Z{:02}", board_index(practice_index) % 100)
}
