//! SNOMED CT identifiers used as dm+d keys.

use serde::{Deserialize, Serialize};

macro_rules! id {
    ($(#[$m:meta])* $name:ident) => {
        $(#[$m])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(pub u64);

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                self.0.fmt(f)
            }
        }

        impl From<u64> for $name {
            fn from(v: u64) -> Self {
                Self(v)
            }
        }

        impl std::str::FromStr for $name {
            type Err = std::num::ParseIntError;
            fn from_str(s: &str) -> Result<Self, Self::Err> {
                s.trim().parse().map(Self)
            }
        }
    };
}

id!(
    /// Virtual Therapeutic Moiety identifier (`VTMID`).
    VtmId
);
id!(
    /// Virtual Medicinal Product identifier (`VPID`).
    VmpId
);
id!(
    /// Actual Medicinal Product identifier (`APID`).
    AmpId
);
id!(
    /// Virtual Medicinal Product Pack identifier (`VPPID`).
    VmppId
);
id!(
    /// Actual Medicinal Product Pack identifier (`APPID`).
    AmppId
);
id!(
    /// Ingredient substance identifier (`ISID`).
    IngredientId
);
id!(
    /// Supplier identifier (lookup `SUPPLIER`).
    SupplierId
);
id!(
    /// Unit of measure identifier (lookup `UNIT_OF_MEASURE`).
    UnitOfMeasureId
);
id!(
    /// Formulation identifier (lookup `FORM`).
    FormId
);
id!(
    /// Route of administration identifier (lookup `ROUTE`).
    RouteId
);
id!(
    /// Trade Family identifier (`TFID`).
    TradeFamilyId
);
id!(
    /// Trade Family Group identifier (`TFGID`).
    TradeFamilyGroupId
);

/// A code from the lookup file, such as `0001`. Kept as text to preserve leading zeros.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Code(pub String);

impl std::fmt::Display for Code {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

impl From<&str> for Code {
    fn from(s: &str) -> Self {
        Self(s.to_owned())
    }
}
