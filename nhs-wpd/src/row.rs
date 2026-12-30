use crate::{Decimal, OdsCode, YearMonth};
use serde::{Deserialize, Serialize};

/// One NWSSP Welsh GP prescribing row (`GPDataFileYYYYMM.csv`): what one
/// practice prescribed of one BNF presentation in one reporting month.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Row {
    /// Welsh Local Health Board code (`HB`), such as `7A1` or `7A4`.
    pub health_board: String,
    /// Locality / primary care cluster code (`Locality`), or empty if absent.
    pub locality: String,
    /// GP practice code (`PracticeID`), such as `W97001`.
    pub practice_code: String,
    /// 15-character BNF presentation code (`BNFCode`).
    pub bnf_code: String,
    /// BNF presentation name (`BNFName`), or empty if absent.
    pub bnf_name: String,
    /// Number of prescription items dispensed (`Items`).
    pub items: u64,
    /// Net ingredient cost in pounds (`NIC`): basic drug/appliance price before discounts.
    pub nic: Decimal,
    /// Actual cost in pounds (`ActCost`): net cost to NHS Wales after discounts and allowances.
    pub actual_cost: Decimal,
    /// Total quantity dispensed (`Quantity`).
    pub quantity: Decimal,
    /// Defined Daily Dose (`DDD`), if supplied.
    pub ddd: Option<Decimal>,
    /// Average Daily Quantity (`ADQ`), if supplied.
    pub adq: Option<Decimal>,
    /// Reporting month (`Period`, e.g. `202609`).
    pub period: YearMonth,
}

impl Row {
    /// The Welsh Local Health Board code as an [`OdsCode`], if valid.
    pub fn health_board_ods_code(&self) -> Option<OdsCode> {
        OdsCode::new(&self.health_board).ok()
    }

    /// The GP practice code as an [`OdsCode`], if valid.
    pub fn practice_ods_code(&self) -> Option<OdsCode> {
        OdsCode::new(&self.practice_code).ok()
    }

    /// The 9-character BNF chemical substance prefix used to join to the
    /// companion `ChemSubstance` lookup file (or the full code if shorter).
    pub fn chemical_substance_code(&self) -> &str {
        self.bnf_code.get(..9).unwrap_or(&self.bnf_code)
    }
}

/// One row from the companion `ChemSubstanceYYYYMM.csv` file, mapping a BNF
/// chemical substance code (first 9 characters) to its name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChemicalSubstance {
    /// BNF chemical substance code (`ChemSub` or `BNFCode`).
    pub code: String,
    /// Chemical substance name (`ChemName` or `Name`).
    pub name: String,
}

/// One row from the companion `AddressYYYYMM.csv` file, giving a Welsh GP
/// practice's name, locality, health board, and postal address.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PracticeAddress {
    /// Reporting month (`Period`), if present in the file.
    pub period: Option<YearMonth>,
    /// GP practice code (`PracticeID`).
    pub practice_code: String,
    /// Surgery / practice name (`SurgeryName` or `PracticeName`).
    pub practice_name: String,
    /// Locality / primary care cluster (`Locality`), or empty if absent.
    pub locality: String,
    /// Street address (`Street`), or empty if absent.
    pub street: String,
    /// Area (`Area`), or empty if absent.
    pub area: String,
    /// Post town (`Posttown`), or empty if absent.
    pub posttown: String,
    /// County (`County`), or empty if absent.
    pub county: String,
    /// Postcode (`Postcode`), or empty if absent.
    pub postcode: String,
    /// Welsh Local Health Board code (`HB`), or empty if absent.
    pub health_board: String,
}

impl PracticeAddress {
    /// The GP practice code as an [`OdsCode`], if valid.
    pub fn practice_ods_code(&self) -> Option<OdsCode> {
        OdsCode::new(&self.practice_code).ok()
    }

    /// The Welsh Local Health Board code as an [`OdsCode`], if valid.
    pub fn health_board_ods_code(&self) -> Option<OdsCode> {
        OdsCode::new(&self.health_board).ok()
    }
}
