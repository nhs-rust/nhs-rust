//! Which GP practices are in which primary care networks.

use crate::OdsCode;
use jiff::civil::Date;
use serde::{Deserialize, Serialize};

/// A GP practice's time as a core partner of a primary care network.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct NetworkMembership {
    /// ODS code of the GP practice.
    pub practice: OdsCode,
    /// ODS code of the primary care network.
    pub network: OdsCode,
    /// The first day in the network.
    pub start_date: Option<Date>,
    /// The last day in the network; `None` if the practice is still in it.
    pub end_date: Option<Date>,
}

impl NetworkMembership {
    /// True if the practice was in the network on `date`. Both dates are inclusive.
    pub fn is_current_on(&self, date: Date) -> bool {
        self.start_date.is_none_or(|start| start <= date)
            && self.end_date.is_none_or(|end| date <= end)
    }
}
