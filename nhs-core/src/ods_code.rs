//! ODS codes.

use crate::Error;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

/// An ODS organisation code, such as `A81001` (a GP practice), `RJ1` (an NHS
/// trust), or `7A1` (a Welsh local health board).
///
/// Codes are 3 to 10 ASCII letters and digits. Parsing trims whitespace and
/// uppercases, so `" a81001 "` and `"A81001"` are the same code.
///
/// ```
/// use nhs_core::OdsCode;
/// let code: OdsCode = " a81001 ".parse()?;
/// assert_eq!(code.as_str(), "A81001");
/// assert!("A8-1001".parse::<OdsCode>().is_err());
/// # Ok::<(), nhs_core::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct OdsCode(String);

impl OdsCode {
    /// Shortest valid code length.
    pub const MIN_LEN: usize = 3;
    /// Longest valid code length.
    pub const MAX_LEN: usize = 10;

    /// Parse and normalise a code.
    pub fn new(s: &str) -> Result<Self, Error> {
        let s = s.trim();
        let valid = (Self::MIN_LEN..=Self::MAX_LEN).contains(&s.len())
            && s.bytes().all(|b| b.is_ascii_alphanumeric());
        if valid {
            Ok(Self(s.to_ascii_uppercase()))
        } else {
            Err(Error::InvalidOdsCode(s.to_owned()))
        }
    }

    /// The code as a string.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for OdsCode {
    type Err = Error;
    fn from_str(s: &str) -> Result<Self, Error> {
        Self::new(s)
    }
}

impl TryFrom<String> for OdsCode {
    type Error = Error;
    fn try_from(s: String) -> Result<Self, Error> {
        Self::new(&s)
    }
}

impl From<OdsCode> for String {
    fn from(c: OdsCode) -> String {
        c.0
    }
}

impl AsRef<str> for OdsCode {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for OdsCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
