use crate::{Date, Error};
use serde::{Deserialize, Serialize};
use std::io;

/// An inclusive date range from an ODS response.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Period {
    /// First day.
    pub start: Date,
    /// Last day, if published.
    pub end: Option<Date>,
}

impl Period {
    pub(crate) fn parse(start: &str, end: Option<&str>) -> Result<Self, Error> {
        // The general Date parser also accepts timestamps. Require whole days.
        fn day(value: &str) -> Result<Date, Error> {
            value
                .parse::<Date>()
                .ok()
                .filter(|date| date.to_string() == value && value.len() == 10)
                .ok_or_else(|| invalid(format!("invalid date {value:?} (expected YYYY-MM-DD)")))
        }
        let start = day(start)?;
        let end = end.map(day).transpose()?;
        if end.is_some_and(|end| end < start) {
            return Err(invalid("end date precedes start date"));
        }
        Ok(Self { start, end })
    }

    /// Whether the date falls within this range, including either endpoint.
    pub fn contains(self, date: Date) -> bool {
        self.start <= date && self.end.is_none_or(|end| date <= end)
    }
}

pub(crate) fn invalid(error: impl Into<Box<dyn std::error::Error + Send + Sync>>) -> Error {
    io::Error::new(io::ErrorKind::InvalidData, error).into()
}
