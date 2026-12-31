//! # nhs-fake
//!
//! Deterministic fake NHS data for tests, demos, and benchmarks. There is no
//! real organisation, patient, medicine, or price, and everything is invented
//! except the NHS Wales Data Dictionary Administrative Category and Ethnic
//! Group lists, which are the published codes.
//!
//! The same seed always gives the same data. Practice codes and names depend
//! only on the seed and the row number, so fake prescribing rows join to the
//! fake GP practice export made with the same seed. Their medicines are in the
//! fake dm+d release.
//!
//! ```
//! use nhs_fake::{Fake, OrganisationKind};
//!
//! let fake = Fake::new(42);
//! let mut csv = Vec::new();
//! fake.write_ods(OrganisationKind::GpPractice, 3, &mut csv)?;
//! let practices = nhs_ods::read_gp_practices(csv.as_slice())?;
//! assert_eq!(practices.len(), 3);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! ## What marks the data as fake
//!
//! - Organisation codes start with `Z`, and names start with `EXAMPLE`.
//! - Postcodes start with `ZZ99`.
//! - Telephone numbers are in `01632 960000` to `960999`, which Ofcom reserves
//!   for drama.
//! - NHS numbers start with `999`, a range that is not issued to patients.
//! - BNF and SNOMED CT codes are placeholders that identify no product.
//! - Barcodes (GTINs) start with `952`, which GS1 keeps for examples.
//! - TRUD release lists have the API key `deadc0de`, which TRUD's documentation
//!   uses, and their archives are empty.

mod dmd;
mod epd;
mod nhs_number;
mod ods;
mod rng;
mod trud;
mod wales_dd;
mod wpd;

pub use dmd::DmdFile;
pub use nhs_number::NhsNumbers;
pub use nhs_ods::OrganisationKind;

/// A source of fake data, set by a seed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fake {
    seed: u64,
}

impl Fake {
    /// Fake data for `seed`.
    pub fn new(seed: u64) -> Self {
        Self { seed }
    }
}
