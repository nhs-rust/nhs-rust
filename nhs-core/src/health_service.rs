//! The four devolved public health services of the United Kingdom.

use serde::{Deserialize, Serialize};
use std::fmt;

/// One of the four devolved public health services of the United Kingdom.
///
/// The UK has no single NHS: health is devolved, so each nation runs its own
/// public health service with its own organisations, rules, and datasets:
///
/// - [`HealthService::NhsEngland`]: **NHS England** (England)
/// - [`HealthService::NhsWales`]: **NHS Wales** / GIG Cymru (Wales)
/// - [`HealthService::NhsScotland`]: **NHS Scotland** (Scotland)
/// - [`HealthService::HealthAndSocialCareNorthernIreland`]: **Health and Social
///   Care in Northern Ireland** / HSC (Northern Ireland; not named "NHS
///   Northern Ireland")
///
/// ```
/// use nhs_core::HealthService;
///
/// assert_eq!(HealthService::NhsEngland.name(), "NHS England");
/// assert_eq!(HealthService::NhsWales.name(), "NHS Wales");
/// assert_eq!(HealthService::NhsScotland.name(), "NHS Scotland");
/// assert_eq!(
///     HealthService::HealthAndSocialCareNorthernIreland.name(),
///     "Health and Social Care in Northern Ireland"
/// );
/// assert_eq!(
///     HealthService::from_slug("hsc-northern-ireland"),
///     Some(HealthService::HealthAndSocialCareNorthernIreland)
/// );
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum HealthService {
    /// NHS England (England).
    NhsEngland,
    /// NHS Wales / GIG Cymru (Wales).
    NhsWales,
    /// NHS Scotland (Scotland).
    NhsScotland,
    /// Health and Social Care in Northern Ireland / HSC (Northern Ireland).
    HealthAndSocialCareNorthernIreland,
}

impl HealthService {
    /// All four UK public health services.
    pub const ALL: &'static [HealthService] = &[
        Self::NhsEngland,
        Self::NhsWales,
        Self::NhsScotland,
        Self::HealthAndSocialCareNorthernIreland,
    ];

    /// The official English display name of the health service.
    pub const fn name(self) -> &'static str {
        match self {
            Self::NhsEngland => "NHS England",
            Self::NhsWales => "NHS Wales",
            Self::NhsScotland => "NHS Scotland",
            Self::HealthAndSocialCareNorthernIreland => {
                "Health and Social Care in Northern Ireland"
            }
        }
    }

    /// The UK nation served by this health service.
    pub const fn nation(self) -> &'static str {
        match self {
            Self::NhsEngland => "England",
            Self::NhsWales => "Wales",
            Self::NhsScotland => "Scotland",
            Self::HealthAndSocialCareNorthernIreland => "Northern Ireland",
        }
    }

    /// The canonical kebab-case identifier for this health service.
    pub const fn slug(self) -> &'static str {
        match self {
            Self::NhsEngland => "nhs-england",
            Self::NhsWales => "nhs-wales",
            Self::NhsScotland => "nhs-scotland",
            Self::HealthAndSocialCareNorthernIreland => "hsc-northern-ireland",
        }
    }

    /// Parse a canonical kebab-case slug, ignoring ASCII case and surrounding
    /// whitespace.
    pub fn from_slug(slug: &str) -> Option<Self> {
        match slug.trim().to_ascii_lowercase().as_str() {
            "nhs-england" => Some(Self::NhsEngland),
            "nhs-wales" => Some(Self::NhsWales),
            "nhs-scotland" => Some(Self::NhsScotland),
            "hsc-northern-ireland" => Some(Self::HealthAndSocialCareNorthernIreland),
            _ => None,
        }
    }
}

impl fmt::Display for HealthService {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}
