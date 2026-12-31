//! Fake ODS exports, in the current layouts.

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

/// The day that primary care networks began.
const NETWORK_START: &str = "20190701";
const PRACTICES_PER_NETWORK: usize = 5;
const NETWORKS_PER_SUB_ICB: usize = 10;
const SITES_PER_TRUST: usize = 4;

/// One invented organisation.
pub(crate) struct Organisation {
    pub(crate) code: String,
    pub(crate) name: String,
    pub(crate) address: String,
    pub(crate) town: String,
    pub(crate) postcode: String,
    pub(crate) open: String,
    pub(crate) close: String,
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
    /// Two letters and up to eight digits fit in an ODS code.
    pub const MAX_ORGANISATIONS: usize = 99_999_999;

    pub(crate) fn check_count(count: usize) -> io::Result<()> {
        if count > Self::MAX_ORGANISATIONS {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "at most 99999999 organisations fit in ODS codes",
            ));
        }
        Ok(())
    }

    pub(crate) fn organisation(&self, kind: OrganisationKind, index: usize) -> Organisation {
        use OrganisationKind::*;
        let (stream, prefix, width, suffix) = match kind {
            GpPractice => (10, "ZZ", 4, "SURGERY"),
            NhsTrust => (11, "ZT", 3, "NHS TRUST"),
            LocalHealthBoard => (12, "ZW", 3, "LOCAL HEALTH BOARD"),
            SubIcbLocation => (13, "ZS", 3, "SUB ICB LOCATION"),
            NhsEnglandRegion => (14, "ZR", 3, "COMMISSIONING REGION"),
            PrimaryCareNetwork => (15, "ZP", 4, "PCN"),
            NhsTrustSite => (17, "ZH", 3, "NHS TRUST SITE"),
            LocalHealthBoardSite => (18, "ZB", 3, "LOCAL HEALTH BOARD SITE"),
            Dispensary => (19, "ZD", 4, "PHARMACY"),
            // `OrganisationKind` can gain kinds before this crate knows them.
            _ => (16, "ZX", 3, "ORGANISATION"),
        };
        let is_network = kind == PrimaryCareNetwork;
        let number = index + 1;
        let mut rng = Rng::new(self.seed, stream, index as u64);
        let place = rng.pick(&PLACES);
        let street = rng.pick(&STREETS);
        let letter = |rng: &mut Rng| char::from(b'A' + rng.below(26) as u8);
        // Every eighth organisation has closed.
        let closed = is_closed(index);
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
            // The first networks opened in July 2019.
            open: if is_network {
                NETWORK_START.to_owned()
            } else {
                let year = 1975 + rng.below(40);
                // Welsh boards open before any month of prescribing rows, so
                // that the rows of every month name an open board.
                if kind == LocalHealthBoard {
                    "19750401".to_owned()
                } else {
                    format!("{year}0401")
                }
            },
            close: if closed && is_network {
                format!("{}0331", 2021 + rng.below(5))
            } else if closed {
                format!("{}0331", 2016 + rng.below(10))
            } else {
                String::new()
            },
            telephone: format!("01632 960{:03}", rng.below(1000)),
        }
    }

    /// Write `count` organisations of `kind` as an ODS CSV export: quoted
    /// columns, no header row. There are 27 columns, or 12 for primary care
    /// networks.
    ///
    /// Each network is commissioned by one of the first Sub-ICB locations of the
    /// same seed, so an export of as many Sub-ICB locations has them all.
    /// Trust sites (`ets.csv`) refer to an operating trust in `etr.csv` made
    /// with the same seed and count. Welsh board sites (`wlhbsite.csv`)
    /// omit the operator code, as in the published report.
    pub fn write_ods<W: Write>(
        &self,
        kind: OrganisationKind,
        count: usize,
        mut writer: W,
    ) -> io::Result<()> {
        Self::check_count(count)?;
        for index in 0..count {
            let org = self.organisation(kind, index);
            if kind == OrganisationKind::PrimaryCareNetwork {
                let sub_icb = self.commissioner(index);
                let columns = [
                    &org.code,
                    &org.name,
                    &sub_icb.code,
                    &sub_icb.name,
                    &org.open,
                    &org.close,
                    &org.address,
                    "",
                    "",
                    &org.town,
                    "",
                    &org.postcode,
                ];
                write_row(&mut writer, &columns)?;
                continue;
            }
            let mut columns: [&str; 27] = [""; 27];
            columns[0] = &org.code;
            columns[1] = &org.name;
            columns[4] = &org.address;
            columns[7] = &org.town;
            columns[9] = &org.postcode;
            columns[10] = &org.open;
            columns[11] = &org.close;
            if kind != OrganisationKind::LocalHealthBoardSite {
                columns[17] = &org.telephone;
            }
            columns[21] = "1";
            let trust;
            if kind == OrganisationKind::NhsTrustSite {
                // Pick from the same trust export even for a partial batch.
                let operator = still_open(index / SITES_PER_TRUST);
                trust = self.organisation(OrganisationKind::NhsTrust, operator);
                // YYYYMMDD sorts chronologically. A site cannot predate its operator.
                columns[10] = org.open.as_str().max(trust.open.as_str());
                columns[14] = &trust.code;
            }
            if kind == OrganisationKind::GpPractice {
                columns[12] = if org.close.is_empty() {
                    "ACTIVE"
                } else {
                    "INACTIVE"
                };
                columns[13] = "B";
                columns[25] = "RO76";
            }
            if kind == OrganisationKind::Dispensary {
                columns[12] = if org.close.is_empty() {
                    "ACTIVE"
                } else {
                    "INACTIVE"
                };
                columns[13] = "RO182";
            }
            write_row(&mut writer, &columns)?;
        }
        writer.flush()
    }

    /// Write which networks the first `practices` GP practices belong to, as the
    /// ODS core partner export (`epcncorepartnerdetails`): 11 quoted columns, no
    /// header row.
    ///
    /// Practices join to the GP practice export, and networks to the primary care
    /// network export, made with the same seed and count. A practice that closed
    /// before networks began has no row, and one that closed later has an end
    /// date. No fake practice changes network.
    pub fn write_network_memberships<W: Write>(
        &self,
        practices: usize,
        mut writer: W,
    ) -> io::Result<()> {
        Self::check_count(practices)?;
        for index in 0..practices {
            let practice = self.organisation(OrganisationKind::GpPractice, index);
            // Dates are `YYYYMMDD`, so text order is date order.
            if !practice.close.is_empty() && practice.close.as_str() < NETWORK_START {
                continue;
            }
            let network_index = still_open(index / PRACTICES_PER_NETWORK);
            let network = self.organisation(OrganisationKind::PrimaryCareNetwork, network_index);
            let sub_icb = self.commissioner(network_index);
            let columns = [
                &practice.code,
                &practice.name,
                &sub_icb.code,
                &sub_icb.name,
                &network.code,
                &network.name,
                &sub_icb.code,
                &sub_icb.name,
                NETWORK_START,
                &practice.close,
                "TRUE",
            ];
            write_row(&mut writer, &columns)?;
        }
        writer.flush()
    }

    /// The Sub-ICB location of network `index`.
    fn commissioner(&self, index: usize) -> Organisation {
        let index = still_open(index / NETWORKS_PER_SUB_ICB);
        self.organisation(OrganisationKind::SubIcbLocation, index)
    }
}

fn is_closed(index: usize) -> bool {
    index % 8 == 7
}

/// `index`, or the one before it if that organisation has closed.
fn still_open(index: usize) -> usize {
    if is_closed(index) { index - 1 } else { index }
}

fn write_row(writer: &mut impl Write, columns: &[&str]) -> io::Result<()> {
    // No value contains a quote.
    writeln!(writer, "\"{}\"", columns.join("\",\""))
}
