//! Fake English Prescribing Dataset rows.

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
    /// spread over the first `practices` fake GP practices.
    ///
    /// Returns [`io::ErrorKind::InvalidInput`] if `month` is not 1 to 12, or if
    /// `practices` is zero while `rows` is not.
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
        if practices == 0 && rows > 0 {
            return invalid("rows need at least one practice");
        }
        writeln!(writer, "{HEADER}")?;
        let period = u64::from(year) * 100 + u64::from(month);
        for row in 0..rows {
            let mut rng = Rng::new(self.seed ^ period, 20, row as u64);
            let practice = rng.below(practices as u64) as usize;
            let org = self.organisation(OrganisationKind::GpPractice, practice);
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
}

fn pounds(pence: u64) -> String {
    format!("{}.{:02}", pence / 100, pence % 100)
}
