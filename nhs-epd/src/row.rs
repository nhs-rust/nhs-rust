use crate::{Decimal, OdsCode, YearMonth};
use serde::{Deserialize, Serialize};

/// One EPD row: what one practice prescribed of one presentation in one month,
/// at one quantity per item.
///
/// Rows are aggregates: `items` prescriptions of `quantity` each, so
/// `total_quantity` is `items × quantity`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Row {
    /// Reporting month (`YEAR_MONTH`).
    pub year_month: YearMonth,
    /// Practice or cost centre code (`PRACTICE_CODE`). Usually an ODS code;
    /// for unidentified prescribers it can be `-` or a placeholder.
    pub practice_code: String,
    /// Practice name (`PRACTICE_NAME`), or empty if the column is absent.
    pub practice_name: String,
    /// BNF chemical substance code (`BNF_CHEMICAL_SUBSTANCE_CODE`; in the
    /// retired EPD, `BNF_CHEMICAL_SUBSTANCE`), or empty if absent.
    pub bnf_chemical_substance_code: String,
    /// BNF presentation code (`BNF_PRESENTATION_CODE`; in the retired EPD, `BNF_CODE`).
    pub bnf_presentation_code: String,
    /// BNF presentation name (`BNF_PRESENTATION_NAME`; in the retired EPD,
    /// `BNF_DESCRIPTION`), or empty if absent.
    pub bnf_presentation_name: String,
    /// SNOMED CT code of the dm+d product (`SNOMED_CODE`): a VMP or AMP id
    /// that `nhs-dmd` can look up. `None` in the retired EPD or when empty.
    pub snomed_code: Option<u64>,
    /// Number of prescription items (`ITEMS`).
    pub items: u64,
    /// Quantity per item (`QUANTITY`).
    pub quantity: Decimal,
    /// `items × quantity` (`TOTAL_QUANTITY`).
    pub total_quantity: Decimal,
    /// Average daily quantities (`ADQ_USAGE`; in the retired EPD, `ADQUSAGE`).
    pub adq_usage: Option<Decimal>,
    /// Net ingredient cost in pounds (`NIC`): the basic price before discounts.
    pub nic: Decimal,
    /// Actual cost in pounds (`ACTUAL_COST`): NIC less discount, plus container allowances.
    pub actual_cost: Decimal,
    /// True when the prescriber could not be identified (`UNIDENTIFIED` is `Y`).
    /// False for `N`, or if the column is empty or absent; any other value is an error.
    pub unidentified: bool,
}

impl Row {
    /// The practice code as an ODS code, if it is a valid one (so not `-`).
    pub fn practice_ods_code(&self) -> Option<OdsCode> {
        OdsCode::new(&self.practice_code).ok()
    }
}
