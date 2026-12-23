//! NHS numbers.

use crate::Error;
use serde::{Deserialize, Deserializer, Serialize, de::Error as _};
use std::fmt;
use std::str::FromStr;

/// A ten digit NHS number with a valid modulus 11 check digit.
///
/// Parsing ignores spaces and hyphens, so `"999 000 0018"` is accepted.
/// `Debug` and errors hide the digits, because a real number identifies a
/// patient. `0000000000` is rejected: its check digit is valid, but it is used
/// as a placeholder.
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(into = "String")]
pub struct NhsNumber(String);

impl NhsNumber {
    /// Parse and check a number.
    pub fn new(s: &str) -> Result<Self, Error> {
        let digits: String = s
            .trim()
            .chars()
            .filter(|c| !matches!(c, ' ' | '-'))
            .collect();
        let valid = digits.len() == 10
            && digits.bytes().all(|b| b.is_ascii_digit())
            && Self::check_digit(&digits[..9]) == Some(u32::from(digits.as_bytes()[9] - b'0'));
        if valid {
            Ok(Self(digits))
        } else {
            Err(Error::InvalidNhsNumber)
        }
    }

    /// The modulus 11 check digit for the first nine digits. `None` if `stem`
    /// is not nine digits, or if no NHS number starts with it.
    pub fn check_digit(stem: &str) -> Option<u32> {
        if stem.len() != 9 || !stem.bytes().all(|b| b.is_ascii_digit()) || stem == "000000000" {
            return None;
        }
        let sum: u32 = stem
            .bytes()
            .zip((2..=10).rev())
            .map(|(b, weight)| u32::from(b - b'0') * weight)
            .sum();
        match 11 - sum % 11 {
            11 => Some(0),
            10 => None,
            digit => Some(digit),
        }
    }

    /// The ten digits, without spaces.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for NhsNumber {
    type Err = Error;
    fn from_str(s: &str) -> Result<Self, Error> {
        Self::new(s)
    }
}

impl TryFrom<String> for NhsNumber {
    type Error = Error;
    fn try_from(s: String) -> Result<Self, Error> {
        Self::new(&s)
    }
}

impl<'de> Deserialize<'de> for NhsNumber {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        // Serde's own errors quote the value, such as a number that should have
        // been a string.
        let text = String::deserialize(d)
            .map_err(|_| D::Error::custom("invalid NHS number: expected a string"))?;
        Self::new(&text).map_err(D::Error::custom)
    }
}

impl From<NhsNumber> for String {
    fn from(n: NhsNumber) -> String {
        n.0
    }
}

impl fmt::Display for NhsNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl fmt::Debug for NhsNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NhsNumber(**********)")
    }
}
