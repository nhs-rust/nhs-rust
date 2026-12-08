//! Serde helpers for dm+d conventions.

use serde::{Deserialize, Deserializer};

/// A flag that is either absent, or present and set to 1.
pub(crate) fn flag<'de, D: Deserializer<'de>>(d: D) -> Result<bool, D::Error> {
    let s = String::deserialize(d)?;
    Ok(s.trim() == "1")
}
