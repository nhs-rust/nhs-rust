//! The lookup.

use crate::{Date, OdsCode, Organisation};
use std::collections::HashMap;

/// An in-memory index of organisations by ODS code.
///
/// Load one or more exports with [`Directory::extend`]. If a code appears
/// twice, the later organisation replaces the earlier one.
#[derive(Debug, Clone, Default)]
pub struct Directory {
    by_code: HashMap<OdsCode, Organisation>,
}

/// The result of looking a code up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lookup<'a> {
    /// A known organisation that is open (see [`Organisation::is_open`]).
    Open(&'a Organisation),
    /// A known organisation that is not open: closed, dormant, or proposed
    /// (see [`Organisation::is_closed`]).
    Closed(&'a Organisation),
    /// No organisation has this code, or it is not a valid ODS code.
    Unknown,
}

impl<'a> Lookup<'a> {
    /// The organisation, if the code is known.
    pub fn organisation(self) -> Option<&'a Organisation> {
        match self {
            Self::Open(o) | Self::Closed(o) => Some(o),
            Self::Unknown => None,
        }
    }

    /// True for [`Lookup::Open`].
    pub fn is_open(self) -> bool {
        matches!(self, Self::Open(_))
    }

    /// True for [`Lookup::Closed`].
    pub fn is_closed(self) -> bool {
        matches!(self, Self::Closed(_))
    }

    /// True for [`Lookup::Unknown`].
    pub fn is_unknown(self) -> bool {
        matches!(self, Self::Unknown)
    }
}

impl Directory {
    /// An empty directory.
    pub fn new() -> Self {
        Self::default()
    }

    /// Add organisations.
    pub fn extend(&mut self, organisations: impl IntoIterator<Item = Organisation>) {
        self.by_code
            .extend(organisations.into_iter().map(|o| (o.code.clone(), o)));
    }

    /// The organisation with this code.
    pub fn get(&self, code: &OdsCode) -> Option<&Organisation> {
        self.by_code.get(code)
    }

    /// Look a code up, trimming and uppercasing it first.
    ///
    /// Answers from the export alone, without today's date: any close date means
    /// [`Lookup::Closed`], even one in the future. To ask whether an organisation
    /// is open on a date, including today, use [`Directory::lookup_on`].
    pub fn lookup(&self, code: impl AsRef<str>) -> Lookup<'_> {
        match OdsCode::new(code.as_ref())
            .ok()
            .and_then(|c| self.by_code.get(&c))
        {
            Some(o) if o.is_closed() => Lookup::Closed(o),
            Some(o) => Lookup::Open(o),
            None => Lookup::Unknown,
        }
    }

    /// Look a code up as of `date`, trimming and uppercasing the code first.
    ///
    /// Uses [`Organisation::is_open_on`], so an organisation that closed after
    /// `date` is [`Lookup::Open`] and one that had not yet opened on `date` is
    /// [`Lookup::Closed`].
    pub fn lookup_on(&self, code: impl AsRef<str>, date: Date) -> Lookup<'_> {
        match OdsCode::new(code.as_ref())
            .ok()
            .and_then(|c| self.by_code.get(&c))
        {
            Some(o) if o.is_open_on(date) => Lookup::Open(o),
            Some(o) => Lookup::Closed(o),
            None => Lookup::Unknown,
        }
    }

    /// Number of organisations.
    pub fn len(&self) -> usize {
        self.by_code.len()
    }

    /// True if there are no organisations.
    pub fn is_empty(&self) -> bool {
        self.by_code.is_empty()
    }

    /// All organisations, in no particular order.
    pub fn iter(&self) -> impl Iterator<Item = &Organisation> {
        self.by_code.values()
    }

    /// Organisations matching `kind`, in no particular order.
    pub fn by_kind(&self, kind: crate::OrganisationKind) -> impl Iterator<Item = &Organisation> {
        self.by_code.values().filter(move |o| o.kind == kind)
    }

    /// Organisations belonging to `service` (see [`Organisation::health_service`]),
    /// in no particular order.
    pub fn by_health_service(
        &self,
        service: crate::HealthService,
    ) -> impl Iterator<Item = &Organisation> {
        self.by_code
            .values()
            .filter(move |o| o.health_service() == Some(service))
    }

    /// Organisations open on `date` (see [`Organisation::is_open_on`]), in no particular order.
    pub fn open_on(&self, date: Date) -> impl Iterator<Item = &Organisation> {
        self.by_code.values().filter(move |o| o.is_open_on(date))
    }
}

impl<'a> IntoIterator for &'a Directory {
    type Item = &'a Organisation;
    type IntoIter = std::collections::hash_map::Values<'a, OdsCode, Organisation>;

    fn into_iter(self) -> Self::IntoIter {
        self.by_code.values()
    }
}

impl IntoIterator for Directory {
    type Item = Organisation;
    type IntoIter = std::collections::hash_map::IntoValues<OdsCode, Organisation>;

    fn into_iter(self) -> Self::IntoIter {
        self.by_code.into_values()
    }
}

impl FromIterator<Organisation> for Directory {
    fn from_iter<I: IntoIterator<Item = Organisation>>(iter: I) -> Self {
        let mut d = Self::new();
        d.extend(iter);
        d
    }
}
