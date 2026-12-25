use crate::{Date, Error};
use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

/// A reporting month, such as September 2026.
///
/// Parses `2026-09` (EPD with SNOMED code) and `202609` (retired EPD), and
/// displays as `2026-09`.
///
/// ```
/// use nhs_epd::YearMonth;
/// let a: YearMonth = "2026-09".parse()?;
/// let b: YearMonth = "202609".parse()?;
/// assert_eq!(a, b);
/// assert_eq!(a.to_string(), "2026-09");
/// # Ok::<(), nhs_epd::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct YearMonth {
    year: u16,
    month: u8,
}

impl YearMonth {
    /// A month; `None` unless `year` is at most 9999 and `month` is 1 to 12.
    pub fn new(year: u16, month: u8) -> Option<Self> {
        (year <= 9999 && (1..=12).contains(&month)).then_some(Self { year, month })
    }

    /// The year.
    pub fn year(self) -> u16 {
        self.year
    }

    /// The month, 1 to 12.
    pub fn month(self) -> u8 {
        self.month
    }

    /// The first calendar date in this reporting month. Always `Some`, because
    /// `jiff` covers every year that a `YearMonth` can hold.
    pub fn first_day(self) -> Option<Date> {
        let year = i16::try_from(self.year).ok()?;
        Date::new(year, self.month as i8, 1).ok()
    }

    /// The last calendar date in this reporting month. Always `Some`, like
    /// [`YearMonth::first_day`].
    pub fn last_day(self) -> Option<Date> {
        self.first_day().map(Date::last_of_month)
    }

    /// True if `date` falls within this reporting month.
    pub fn contains(self, date: Date) -> bool {
        u16::try_from(date.year()).ok() == Some(self.year) && date.month() as u8 == self.month
    }
}

impl TryFrom<String> for YearMonth {
    type Error = Error;
    fn try_from(s: String) -> Result<Self, Error> {
        s.parse()
    }
}

impl From<YearMonth> for String {
    fn from(ym: YearMonth) -> Self {
        ym.to_string()
    }
}

impl TryFrom<Date> for YearMonth {
    type Error = Error;
    fn try_from(date: Date) -> Result<Self, Error> {
        let year =
            u16::try_from(date.year()).map_err(|_| Error::InvalidYearMonth(date.to_string()))?;
        // A non-negative jiff year is at most 9999 and its month is valid.
        Ok(Self {
            year,
            month: date.month() as u8,
        })
    }
}

impl FromStr for YearMonth {
    type Err = Error;
    fn from_str(s: &str) -> Result<Self, Error> {
        let invalid = || Error::InvalidYearMonth(s.to_owned());
        let (year, rest) = s.trim().split_at_checked(4).ok_or_else(invalid)?;
        let month = rest.strip_prefix('-').unwrap_or(rest);
        // Unsigned integer parsing already rejects non-digits except a leading plus.
        if month.len() != 2 || year.starts_with('+') || month.starts_with('+') {
            return Err(invalid());
        }
        let year = year.parse().map_err(|_| invalid())?;
        let month = month.parse().map_err(|_| invalid())?;
        Self::new(year, month).ok_or_else(invalid)
    }
}

impl fmt::Display for YearMonth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}", self.year, self.month)
    }
}
