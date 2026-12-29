//! Read saved Organisation Reference Data (ORD) API XML with the `ord` feature.
//!
//! [Search](https://digital.nhs.uk/services/organisation-data-service/organisation-data-service-apis/technical-guidance-ord/search-endpoint)
//! returns a page of summaries. Read its codes with [`read_search_codes`].
//! For each code, save the [organisation](https://digital.nhs.uk/services/organisation-data-service/organisation-data-service-apis/technical-guidance-ord/organisation-endpoint)
//! response with `?_format=xml` and pass it to [`read_organisation`].
//! Neither function makes network requests. Invalid XML or missing data returns
//! [`Error::Io`] with [`std::io::ErrorKind::InvalidData`].
//!
//! ```no_run
//! use nhs_ods::{Date, ord};
//! let org = ord::read_organisation(std::fs::File::open("organisation.xml")?)?;
//! let date = Date::constant(2024, 4, 1);
//! if org.has_operational_role_on("RO318", date) {
//!     println!("{} operated as an integrated care board", org.name);
//! }
//! # Ok::<(), nhs_ods::Error>(())
//! ```

use crate::{Date, Error, OdsCode};
use serde::{Deserialize, Serialize};
use std::io::Read;

/// One organisation from the ORD detail endpoint. Its roles can have different
/// start and end dates from the organisation itself.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Organisation {
    /// ODS identifier.
    pub code: OdsCode,
    /// Organisation name.
    pub name: String,
    /// Address lines, town and county, omitting empty fields.
    pub address: Vec<String>,
    /// Postcode, if provided.
    pub postcode: Option<String>,
    /// Active status at the time of the export.
    pub active: bool,
    /// Period of operation.
    pub operational: Period,
    /// Legal existence, when published.
    pub legal: Option<Period>,
    /// All roles, including historical and non-primary roles.
    pub roles: Vec<Role>,
}

impl Organisation {
    /// Whether this organisation operated in the given role on this date.
    /// Checks both operational periods, independently of legal dates and current status.
    pub fn has_operational_role_on(&self, id: &str, date: Date) -> bool {
        self.operational.contains(date)
            && self
                .roles
                .iter()
                .any(|r| r.id == id && r.operational.contains(date))
    }
}

/// An ORD role, such as Scottish health board (`RO190`), Scottish GP practice
/// (`RO227`) or integrated care board (`RO318`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Role {
    /// Role code.
    pub id: String,
    /// Whether this is the primary role.
    pub primary: bool,
    /// Active status at the time of the export.
    pub active: bool,
    /// When the organisation operated in this role.
    pub operational: Period,
    /// Legal dates for this role, when published.
    pub legal: Option<Period>,
}

pub use crate::period::Period;
use crate::period::invalid;

/// Read the codes from one `<Organisations>` search response, in response order.
/// Follow the API's pagination headers when obtaining additional pages.
pub fn read_search_codes(reader: impl Read) -> Result<Vec<OdsCode>, Error> {
    let Document::Organisations(page) = document(reader)? else {
        return Err(invalid("expected an ORD search page"));
    };
    Ok(page.entries.into_iter().map(|entry| entry.code).collect())
}

/// Read one `<Organisation>` response, including its role history.
/// Search summaries lack the role dates and are rejected here.
pub fn read_organisation(reader: impl Read) -> Result<Organisation, Error> {
    let Document::Organisation(record) = document(reader)? else {
        return Err(invalid("expected an ORD organisation record"));
    };
    let (operational, legal) = periods(record.dates)?;
    let location = record.geo.map(|geo| geo.location).unwrap_or_default();
    let mut roles = Vec::new();
    for role in record.roles.entries {
        let (operational, legal) = periods(role.dates)?;
        roles.push(Role {
            id: required(role.id, "missing ORD role id")?,
            primary: role.primary,
            active: role.status.value == Status::Active,
            operational,
            legal,
        });
    }
    Ok(Organisation {
        code: record.id.code,
        name: required(record.name, "missing ORD organisation name")?,
        address: [
            location.line1,
            location.line2,
            location.line3,
            location.town,
            location.county,
        ]
        .into_iter()
        .flatten()
        .filter(|s| !s.is_empty())
        .collect(),
        postcode: location.postcode.filter(|s| !s.is_empty()),
        active: record.status.value == Status::Active,
        operational,
        legal,
        roles,
    })
}

fn required(value: String, message: &'static str) -> Result<String, Error> {
    if value.trim().is_empty() {
        return Err(invalid(message));
    }
    Ok(value)
}

fn document(mut reader: impl Read) -> Result<Document, Error> {
    use serde::de::{IgnoredAny, SeqAccess};

    // Validate UTF-8 even in fields skipped by the XML deserializer.
    let mut xml = String::new();
    reader.read_to_string(&mut xml)?;
    let mut de = quick_xml::de::Deserializer::from_str(&xml);
    let record = Document::deserialize(&mut de).map_err(invalid)?;
    if (&mut de)
        .next_element::<IgnoredAny>()
        .map_err(invalid)?
        .is_some()
    {
        return Err(invalid("unexpected content after the ORD root element"));
    }
    Ok(record)
}

fn periods(dates: Vec<XmlDate>) -> Result<(Period, Option<Period>), Error> {
    let (mut operational, mut legal) = (None, None);
    for date in dates {
        let target = match date.kind.value {
            Kind::Operational => &mut operational,
            Kind::Legal => &mut legal,
        };
        let period = Period::parse(
            &date.start.value,
            date.end.as_ref().map(|v| v.value.as_str()),
        )?;
        if target.replace(period).is_some() {
            return Err(invalid("duplicate ORD date type"));
        }
    }
    Ok((
        operational.ok_or_else(|| invalid("missing ORD operational period"))?,
        legal,
    ))
}

// The endpoint uses different shapes for search results and detail records.
// Deserializing the root as an enum checks its name before reading the fields.
#[derive(Deserialize)]
enum Document {
    Organisations(Page),
    Organisation(Box<Record>),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Page {
    #[serde(rename = "Organisation", default)]
    entries: Vec<Summary>,
}

#[derive(Deserialize)]
struct Summary {
    #[serde(rename = "OrgId")]
    code: OdsCode,
}

#[derive(Deserialize)]
struct Record {
    #[serde(rename = "Name")]
    name: String,
    #[serde(rename = "OrgId")]
    id: Identifier,
    #[serde(rename = "Status")]
    status: Value<Status>,
    #[serde(rename = "Date")]
    dates: Vec<XmlDate>,
    #[serde(rename = "Roles")]
    roles: Roles,
    #[serde(rename = "GeoLoc")]
    geo: Option<Geo>,
}

#[derive(Deserialize)]
struct Identifier {
    #[serde(rename = "@extension")]
    code: OdsCode,
}

#[derive(Deserialize)]
struct Roles {
    #[serde(rename = "Role")]
    entries: Vec<XmlRole>,
}

#[derive(Deserialize)]
struct XmlRole {
    #[serde(rename = "@id")]
    id: String,
    #[serde(rename = "@primaryRole", default)]
    primary: bool,
    #[serde(rename = "Status")]
    status: Value<Status>,
    #[serde(rename = "Date")]
    dates: Vec<XmlDate>,
}

#[derive(Deserialize)]
struct XmlDate {
    #[serde(rename = "Type")]
    kind: Value<Kind>,
    #[serde(rename = "Start")]
    start: Value<String>,
    #[serde(rename = "End")]
    end: Option<Value<String>>,
}

#[derive(Deserialize)]
struct Value<T> {
    #[serde(rename = "@value")]
    value: T,
}

#[derive(Deserialize, PartialEq)]
enum Status {
    Active,
    Inactive,
}

#[derive(Deserialize)]
enum Kind {
    Operational,
    Legal,
}

#[derive(Deserialize)]
struct Geo {
    #[serde(rename = "Location")]
    location: Location,
}

#[derive(Default, Deserialize)]
struct Location {
    #[serde(rename = "AddrLn1")]
    line1: Option<String>,
    #[serde(rename = "AddrLn2")]
    line2: Option<String>,
    #[serde(rename = "AddrLn3")]
    line3: Option<String>,
    #[serde(rename = "Town")]
    town: Option<String>,
    #[serde(rename = "County")]
    county: Option<String>,
    #[serde(rename = "PostCode")]
    postcode: Option<String>,
}
