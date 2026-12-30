//! Published ODS organisation role identifiers for ORD XML and FHIR R4 JSON.
//!
//! Pass these constants to [`ord::Organisation::has_operational_role_on`](crate::ord::Organisation::has_operational_role_on)
//! or [`fhir::History::has_operational_role_on`](crate::fhir::History::has_operational_role_on),
//! and use [`health_service`] to map single-nation roles to a [`HealthService`].

use crate::HealthService;

/// GP practice (`RO76`, England and Wales).
pub const GP_PRACTICE: &str = "RO76";

/// Dispensing appliance contractor (`RO94`, England and Wales).
pub const APPLIANCE_CONTRACTOR: &str = "RO94";

/// Welsh local health board (`RO142`, NHS Wales).
pub const WELSH_LOCAL_HEALTH_BOARD: &str = "RO142";

/// Welsh local health board site (`RO148`, NHS Wales).
pub const WELSH_LOCAL_HEALTH_BOARD_SITE: &str = "RO148";

/// Community pharmacy / dispensary (`RO182`, England and Wales).
pub const PHARMACY: &str = "RO182";

/// Scottish health board (`RO190`, NHS Scotland).
pub const SCOTTISH_HEALTH_BOARD: &str = "RO190";

/// NHS trust (`RO197`, England and Wales).
pub const NHS_TRUST: &str = "RO197";

/// NHS trust site (`RO198`, England and Wales).
pub const NHS_TRUST_SITE: &str = "RO198";

/// Scottish GP practice (`RO227`, NHS Scotland).
pub const SCOTTISH_GP_PRACTICE: &str = "RO227";

/// Strategic partnership / ICB parent primary role (`RO261`, NHS England).
pub const STRATEGIC_PARTNERSHIP: &str = "RO261";

/// Primary care network (`RO272`, NHS England).
pub const PRIMARY_CARE_NETWORK: &str = "RO272";

/// Integrated care board (`RO318`, NHS England).
pub const INTEGRATED_CARE_BOARD: &str = "RO318";

/// The UK health service for an ODS role code that belongs to a single nation.
///
/// Recognises NHS England (`RO261`, `RO272`, `RO318`), NHS Wales (`RO142`,
/// `RO148`, and legacy closed roles `RO144`, `RO149`), and NHS Scotland
/// (`RO190`, `RO227`). Returns `None` for roles shared across nations (such as
/// `RO76`, `RO182`, `RO197`) or unrecognised codes.
pub fn health_service(role_id: &str) -> Option<HealthService> {
    match role_id.trim().to_ascii_uppercase().as_str() {
        "RO261" | "RO272" | "RO318" => Some(HealthService::NhsEngland),
        "RO142" | "RO144" | "RO148" | "RO149" => Some(HealthService::NhsWales),
        "RO190" | "RO227" => Some(HealthService::NhsScotland),
        _ => None,
    }
}
