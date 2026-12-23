//! Fake ODS exports in the current 27-column layout.

use crate::rng::Rng;
use crate::{Fake, OrganisationKind};
use std::io::{self, Write};

const PLACES: [&str; 8] = [
    "ASHFIELD",
    "BRIARWOOD",
    "CEDARHOLM",
    "DUNMOOR",
    "ELMSTEAD",
    "FOXLEY",
    "GREYSTONE",
    "HOLLOWAY",
];
const STREETS: [&str; 6] = [
    "HIGH STREET",
    "STATION ROAD",
    "MILL LANE",
    "CHURCH STREET",
    "PARK ROAD",
    "BRIDGE STREET",
];

/// One invented organisation.
pub(crate) struct Organisation {
    pub(crate) code: String,
    pub(crate) name: String,
    pub(crate) address: String,
    pub(crate) town: String,
    pub(crate) postcode: String,
    open: String,
    close: String,
    telephone: String,
}

impl Organisation {
    /// True if this was open on any day of `month`, written `YYYYMM`.
    pub(crate) fn is_open_in(&self, month: &str) -> bool {
        // Dates are `YYYYMMDD`, so text order is date order.
        &self.open[..6] <= month && (self.close.is_empty() || month <= &self.close[..6])
    }
}

impl Fake {
    pub(crate) fn organisation(&self, kind: OrganisationKind, index: usize) -> Organisation {
        use OrganisationKind::*;
        let (stream, prefix, width, suffix) = match kind {
            GpPractice => (10, "ZZ", 4, "SURGERY"),
            NhsTrust => (11, "ZT", 3, "NHS TRUST"),
            LocalHealthBoard => (12, "ZW", 3, "LOCAL HEALTH BOARD"),
            SubIcbLocation => (13, "ZS", 3, "SUB ICB LOCATION"),
            NhsEnglandRegion => (14, "ZR", 3, "COMMISSIONING REGION"),
        };
        let number = index + 1;
        let mut rng = Rng::new(self.seed, stream, index as u64);
        let place = rng.pick(&PLACES);
        let street = rng.pick(&STREETS);
        let letter = |rng: &mut Rng| char::from(b'A' + rng.below(26) as u8);
        // Every eighth organisation has closed.
        let closed = index % 8 == 7;
        Organisation {
            code: format!("{prefix}{number:0width$}"),
            name: format!("EXAMPLE {place} {suffix} {number}"),
            address: format!("{} {street}", 1 + rng.below(200)),
            town: format!("EXAMPLE {place}"),
            postcode: format!(
                "ZZ99 {}{}{}",
                rng.below(10),
                letter(&mut rng),
                letter(&mut rng)
            ),
            open: format!("{}0401", 1975 + rng.below(40)),
            close: if closed {
                format!("{}0331", 2016 + rng.below(10))
            } else {
                String::new()
            },
            telephone: format!("01632 960{:03}", rng.below(1000)),
        }
    }

    /// Write `count` organisations of `kind` as an ODS CSV export: 27 quoted
    /// columns, no header row.
    pub fn write_ods<W: Write>(
        &self,
        kind: OrganisationKind,
        count: usize,
        mut writer: W,
    ) -> io::Result<()> {
        for index in 0..count {
            let org = self.organisation(kind, index);
            let mut columns: [&str; 27] = [""; 27];
            columns[0] = &org.code;
            columns[1] = &org.name;
            columns[4] = &org.address;
            columns[7] = &org.town;
            columns[9] = &org.postcode;
            columns[10] = &org.open;
            columns[11] = &org.close;
            columns[17] = &org.telephone;
            columns[21] = "1";
            if kind == OrganisationKind::GpPractice {
                columns[12] = if org.close.is_empty() {
                    "ACTIVE"
                } else {
                    "INACTIVE"
                };
                columns[13] = "B";
                columns[25] = "RO76";
            }
            // No value contains a quote.
            writeln!(writer, "\"{}\"", columns.join("\",\""))?;
        }
        writer.flush()
    }
}
