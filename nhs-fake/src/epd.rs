//! Fake English Prescribing Dataset rows.

use crate::ods::Organisation;
use crate::rng::Rng;
use crate::{Fake, OrganisationKind};
use std::io::{self, Write};

const HEADER: &str = "YEAR_MONTH,PRACTICE_NAME,PRACTICE_CODE,ADDRESS_1,ADDRESS_4,POSTCODE,\
BNF_CHEMICAL_SUBSTANCE_CODE,BNF_CHEMICAL_SUBSTANCE,BNF_PRESENTATION_CODE,BNF_PRESENTATION_NAME,\
QUANTITY,ITEMS,TOTAL_QUANTITY,ADQ_USAGE,NIC,ACTUAL_COST,UNIDENTIFIED,SNOMED_CODE";

/// Invented medicine, price per unit in pence, and placeholder SNOMED code.
const PRODUCTS: [(&str, &str, u64, u64); 6] = [
    ("Examplamol", "500mg tablets", 3, 999_000_001),
    ("Fictiprofen", "200mg tablets", 4, 999_000_002),
    ("Mockicillin", "250mg capsules", 9, 999_000_003),
    ("Samplastatin", "20mg tablets", 5, 999_000_004),
    ("Testopril", "5mg tablets", 6, 999_000_005),
    ("Placeholdine", "10mg tablets", 12, 999_000_006),
];
const QUANTITIES: [u64; 5] = [7, 14, 28, 56, 84];

impl Fake {
    /// Write `rows` prescribing rows for `year` and `month`, with a header row,
    /// spread over those of the first `practices` fake GP practices that were open
    /// in that month.
    ///
    /// Returns [`io::ErrorKind::InvalidInput`], and writes nothing, if `year` is
    /// after 9999, if `month` is not 1 to 12, or if there are rows to write but
    /// none of the practices was open. The earliest open in April 1975.
    pub fn write_epd<W: Write>(
        &self,
        year: u16,
        month: u8,
        practices: usize,
        rows: usize,
        mut writer: W,
    ) -> io::Result<()> {
        let invalid = |message| Err(io::Error::new(io::ErrorKind::InvalidInput, message));
        if !(1..=12).contains(&month) {
            return invalid("month must be 1 to 12");
        }
        if year > 9999 {
            return invalid("year must be at most 9999");
        }
        let month_text = format!("{year:04}{month:02}");
        if rows > 0 && self.open_practice(&month_text, 0, practices).is_none() {
            return invalid("rows need at least one practice that was open in the month");
        }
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
            let product = rng.below(PRODUCTS.len() as u64) as usize;
            let (substance, form, unit_pence, snomed) = PRODUCTS[product];
            let quantity = *rng.pick(&QUANTITIES);
            let items = 1 + rng.below(20);
            let total = quantity * items;
            let nic = total * unit_pence;
            // A flat invented discount.
            let actual = nic * 93 / 100;
            let chemical = format!("ZZ{:07}", product + 1);
            writeln!(
                writer,
                "{year:04}-{month:02},{},{},{},{},{},{chemical},{substance},\
                 {chemical}AAAAAA,{substance} {form},{quantity},{items},{total},{total},{},{},N,{snomed}",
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
    fn open_practice(&self, month: &str, start: usize, practices: usize) -> Option<Organisation> {
        (start..practices)
            .chain(0..start)
            .map(|index| self.organisation(OrganisationKind::GpPractice, index))
            .find(|practice| practice.is_open_in(month))
    }
}

fn pounds(pence: u64) -> String {
    format!("{}.{:02}", pence / 100, pence % 100)
}
