use crate::Error;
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct YearMonth {
    year: u16,
    month: u8,
}

impl YearMonth {
    /// A month; `None` unless `month` is 1 to 12.
    pub fn new(year: u16, month: u8) -> Option<Self> {
        (1..=12).contains(&month).then_some(Self { year, month })
    }

    /// The year.
    pub fn year(self) -> u16 {
        self.year
    }

    /// The month, 1 to 12.
    pub fn month(self) -> u8 {
        self.month
    }
}

impl FromStr for YearMonth {
    type Err = Error;
    fn from_str(s: &str) -> Result<Self, Error> {
        let invalid = || Error::InvalidYearMonth(s.to_owned());
        let (year, rest) = s.trim().split_at_checked(4).ok_or_else(invalid)?;
        let month = rest.strip_prefix('-').unwrap_or(rest);
        if month.len() != 2
            || !year
                .bytes()
                .chain(month.bytes())
                .all(|b| b.is_ascii_digit())
        {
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
