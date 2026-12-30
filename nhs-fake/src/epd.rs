//! Fake English Prescribing Dataset rows.

use crate::ods::Organisation;
use crate::rng::Rng;
use crate::{Fake, OrganisationKind};
use std::io::{self, Write};

const HEADER: &str = "YEAR_MONTH,PRACTICE_NAME,PRACTICE_CODE,ADDRESS_1,ADDRESS_4,POSTCODE,\
BNF_CHEMICAL_SUBSTANCE_CODE,BNF_CHEMICAL_SUBSTANCE,BNF_PRESENTATION_CODE,BNF_PRESENTATION_NAME,\
QUANTITY,ITEMS,TOTAL_QUANTITY,ADQ_USAGE,NIC,ACTUAL_COST,UNIDENTIFIED,SNOMED_CODE";

/// Invented substance, strength in milligrams, unit, and price per unit in pence.
pub(crate) const PRODUCTS: [(&str, u64, &str, u64); 6] = [
    ("Examplamol", 500, "tablet", 3),
    ("Fictiprofen", 200, "tablet", 4),
    ("Mockicillin", 250, "capsule", 9),
    ("Samplastatin", 20, "tablet", 5),
    ("Testopril", 5, "tablet", 6),
    ("Placeholdine", 10, "tablet", 12),
];

/// One invented medicine.
pub(crate) struct Product {
    /// Placeholder SNOMED CT code of the VMP.
    pub(crate) vmp: u64,
    pub(crate) substance: String,
    /// Substance, strength, and form, such as `Examplamol 500mg tablets`.
    pub(crate) name: String,
    pub(crate) milligrams: u64,
    pub(crate) unit: &'static str,
    pub(crate) unit_pence: u64,
}

/// The first six are in the prescribing rows. Later ones, which only a dm+d
/// release has, repeat them with a number after the substance.
pub(crate) fn product(index: usize) -> Product {
    let (substance, milligrams, unit, unit_pence) = PRODUCTS[index % PRODUCTS.len()];
    let substance = match index / PRODUCTS.len() {
        0 => substance.to_owned(),
        repeat => format!("{substance} {}", repeat + 1),
    };
    Product {
        vmp: 999_000_001 + index as u64,
        name: format!("{substance} {milligrams}mg {unit}s"),
        substance,
        milligrams,
        unit,
        unit_pence,
    }
}

const QUANTITIES: [u64; 5] = [7, 14, 28, 56, 84];

impl Fake {
    /// Number of medicines needed to resolve all fake prescribing rows.
    pub const EPD_MEDICINES: usize = PRODUCTS.len();

    /// Check the arguments to [`Self::write_epd`] before creating any files.
    pub fn validate_epd(
        &self,
        year: u16,
        month: u8,
        practices: usize,
        rows: usize,
    ) -> io::Result<()> {
        let invalid = |message| Err(io::Error::new(io::ErrorKind::InvalidInput, message));
        if !(1..=12).contains(&month) {
            return invalid("month must be 1 to 12");
        }
        if year > 9999 {
            return invalid("year must be at most 9999");
        }
        Self::check_count(practices)?;
        let month_text = format!("{year:04}{month:02}");
        if rows > 0
            && ((year, month) < (1975, 4)
                || self.open_practice(&month_text, 0, practices).is_none())
        {
            return invalid("rows need at least one practice that was open in the month");
        }
        Ok(())
    }

    /// Write `rows` prescribing rows for `year` and `month`, with a header row,
    /// spread over those of the first `practices` fake GP practices that were open
    /// in that month.
    ///
    /// Returns [`io::ErrorKind::InvalidInput`], and writes nothing, if `year` is
    /// after 9999, if `month` is not 1 to 12, if `practices` exceeds
    /// [`Self::MAX_ORGANISATIONS`], or if there are rows to write but
    /// none of the practices was open. The earliest open in April 1975.
    pub fn write_epd<W: Write>(
        &self,
        year: u16,
        month: u8,
        practices: usize,
        rows: usize,
        mut writer: W,
    ) -> io::Result<()> {
        self.validate_epd(year, month, practices, rows)?;
        let month_text = format!("{year:04}{month:02}");
        writeln!(writer, "{HEADER}")?;
        let period = u64::from(year) * 100 + u64::from(month);
        // Mix the month in through the generator. Combining it with the seed
        // directly would let one seed and month repeat another's rows.
        let month_seed = Rng::new(self.seed, 20, period).next();
        for row in 0..rows {
            let mut rng = Rng::new(month_seed, 21, row as u64);
            let start = rng.below(practices as u64) as usize;
            let org = self
                .open_practice(&month_text, start, practices)
                .expect("one is open, as checked above");
            let index = rng.below(PRODUCTS.len() as u64) as usize;
            let product = product(index);
            let (substance, name, snomed) = (product.substance, product.name, product.vmp);
            let quantity = *rng.pick(&QUANTITIES);
            let items = 1 + rng.below(20);
            let total = quantity * items;
            let nic = total * product.unit_pence;
            // A flat invented discount.
            let actual = nic * 93 / 100;
            let chemical = format!("ZZ{:07}", index + 1);
            writeln!(
                writer,
                "{year:04}-{month:02},{},{},{},{},{},{chemical},{substance},\
                 {chemical}AAAAAA,{name},{quantity},{items},{total},{total},{},{},N,{snomed}",
                org.name,
                org.code,
                org.address,
                org.town,
                org.postcode,
                pounds(nic),
                pounds(actual),
            )?;
        }
        writer.flush()
    }

    /// The first practice open in `month` (`YYYYMM`), searching all `practices`
    /// from index `start` and wrapping round.
    pub(crate) fn open_practice(
        &self,
        month: &str,
        start: usize,
        practices: usize,
    ) -> Option<Organisation> {
        self.open_practice_with_index(month, start, practices)
            .map(|(_, org)| org)
    }

    pub(crate) fn open_practice_with_index(
        &self,
        month: &str,
        start: usize,
        practices: usize,
    ) -> Option<(usize, Organisation)> {
        (start..practices)
            .chain(0..start)
            .map(|index| {
                (
                    index,
                    self.organisation(OrganisationKind::GpPractice, index),
                )
            })
            .find(|(_, practice)| practice.is_open_in(month))
    }
}

pub(crate) fn pounds(pence: u64) -> String {
    format!("{}.{:02}", pence / 100, pence % 100)
}
