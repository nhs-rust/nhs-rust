//! Read saved [NHS Organisation Data Terminology](https://digital.nhs.uk/developer/api-catalogue/organisation-data-terminology)
//! FHIR R4 JSON with the `fhir` feature. These functions make no network requests.
//!
//! Use [`read_search`] for a search bundle and [`read_organisation`] for one
//! detail response. Their role dates describe individual assignments. To
//! check both organisation and role dates, use [`read_history`] with saved
//! CodeSystem lookups from the same snapshot.
//!
//! ```no_run
//! use nhs_ods::fhir;
//! let page = fhir::read_search(std::fs::File::open("search.json")?)?;
//! for org in page.organisations {
//!     println!("{} {}", org.code, org.name);
//! }
//! # Ok::<(), nhs_ods::Error>(())
//! ```

mod history;

pub use crate::period::Period;
pub use history::{Assignment, History, read_history};

use crate::{Error, OdsCode, period::invalid};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{collections::HashSet, io::Read};

const ODS: &str = "https://fhir.nhs.uk/Id/ods-organization-code";
const ROLE: &str =
    "https://digital.nhs.uk/services/organisation-data-service/CodeSystem/ODSOrganisationRole";
const ROLE_EXT: &str =
    "https://fhir.nhs.uk/England/StructureDefinition/Extension-England-OrganisationRole";
const PERIOD_EXT: &str =
    "https://fhir.nhs.uk/England/StructureDefinition/Extension-England-TypedPeriod";
const PERIOD_TYPE: &str = "https://fhir.nhs.uk/England/CodeSystem/England-PeriodType";

/// One search result page in response order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchPage {
    /// Matching organisations, excluding entries marked as includes.
    pub organisations: Vec<Organisation>,
    /// The server's next link, if supplied. The reader never follows it.
    pub next: Option<String>,
}

/// An Organization resource. Organisation dates require a CodeSystem lookup.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Organisation {
    /// Identifier from the ODS organisation code system.
    pub code: OdsCode,
    /// Organisation name.
    pub name: String,
    /// Current organisation status, when supplied.
    pub active: Option<bool>,
    /// Each published assignment, including repeated role codes.
    pub roles: Vec<Role>,
}

/// A role extension on an Organization resource.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Role {
    /// Identifier of this assignment.
    pub instance_id: u32,
    /// Role code, for example `RO318`.
    pub code: String,
    /// Current role status, when supplied.
    pub active: Option<bool>,
    /// Operational dates if supplied.
    pub operational: Option<Period>,
    /// Legal dates if supplied.
    pub legal: Option<Period>,
}

/// Read one searchset Bundle. Keep organisations with search mode `match`
/// or no mode. Reject OperationOutcome responses even inside the bundle,
/// so errors cannot look like an empty page.
pub fn read_search(reader: impl Read) -> Result<SearchPage, Error> {
    let bundle = document(reader, "Bundle")?;
    if bundle["type"] != "searchset" {
        return Err(invalid("expected a searchset Bundle"));
    }
    let next = unique(list(&bundle, "link")?, "relation", "next")?
        .map(|link| text(link, "url").map(str::to_owned))
        .transpose()?;
    let mut organisations = Vec::new();
    for entry in list(&bundle, "entry")? {
        let resource = &entry["resource"];
        let kind = text(resource, "resourceType")?;
        if kind == "OperationOutcome" {
            return Err(invalid("OperationOutcome in search results"));
        }
        if let Some(search) = entry.get("search") {
            if !search.is_object() {
                return Err(invalid("expected a FHIR search object"));
            }
            match search.get("mode") {
                Some(mode) if mode == "include" => continue,
                Some(mode) if mode != "match" => {
                    return Err(invalid("unexpected FHIR search mode"));
                }
                _ => (),
            }
        }
        if kind == "Organization" {
            organisations.push(organisation(resource)?);
        }
    }
    Ok(SearchPage {
        organisations,
        next,
    })
}

/// Read one Organization resource, selecting identifiers and codings by system.
pub fn read_organisation(reader: impl Read) -> Result<Organisation, Error> {
    organisation(&document(reader, "Organization")?)
}

fn organisation(value: &Value) -> Result<Organisation, Error> {
    let identifier = required(list(value, "identifier")?, "system", ODS)?;
    let mut roles = Vec::new();
    let mut seen = HashSet::new();
    for extension in list(value, "extension")? {
        if text(extension, "url")? == ROLE_EXT {
            let role = role(list(extension, "extension")?)?;
            if !seen.insert(role.instance_id) {
                return Err(invalid("duplicate role instanceID"));
            }
            roles.push(role);
        }
    }
    Ok(Organisation {
        code: text(identifier, "value")?.parse()?,
        name: text(value, "name")?.to_owned(),
        active: value.get("active").map(boolean).transpose()?,
        roles,
    })
}

fn role(parts: &[Value]) -> Result<Role, Error> {
    let instance_id = required(parts, "url", "instanceID")?["valueInteger"]
        .as_u64()
        .and_then(|n| u32::try_from(n).ok())
        .ok_or_else(|| invalid("invalid role instanceID"))?;
    let concept = &required(parts, "url", "roleCode")?["valueCodeableConcept"];
    let coding = required(list(concept, "coding")?, "system", ROLE)?;
    let active = unique(parts, "url", "active")?
        .map(|part| boolean(&part["valueBoolean"]))
        .transpose()?;
    let (mut operational, mut legal) = (None, None);
    for part in parts {
        if text(part, "url")? != PERIOD_EXT {
            continue;
        }
        let fields = list(part, "extension")?;
        let kind = &required(fields, "url", "dateType")?["valueCoding"];
        let target = match (kind["system"].as_str(), kind["code"].as_str()) {
            (Some(PERIOD_TYPE), Some("Operational")) => &mut operational,
            (Some(PERIOD_TYPE), Some("Legal")) => &mut legal,
            _ => return Err(invalid("unknown role period type")),
        };
        let value = &required(fields, "url", "period")?["valuePeriod"];
        let end = value.get("end").map(|_| text(value, "end")).transpose()?;
        if target
            .replace(Period::parse(text(value, "start")?, end)?)
            .is_some()
        {
            return Err(invalid("duplicate role period type"));
        }
    }
    Ok(Role {
        instance_id,
        code: text(coding, "code")?.to_owned(),
        active,
        operational,
        legal,
    })
}

fn document(mut reader: impl Read, kind: &str) -> Result<Value, Error> {
    let mut json = String::new();
    reader.read_to_string(&mut json)?;
    let value: Value = serde_json::from_str(&json).map_err(invalid)?;
    if value["resourceType"] != kind {
        return Err(invalid(format!("expected a FHIR {kind} resource")));
    }
    Ok(value)
}

fn text<'a>(value: &'a Value, field: &str) -> Result<&'a str, Error> {
    value[field]
        .as_str()
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| invalid(format!("missing or invalid FHIR {field}")))
}

fn boolean(value: &Value) -> Result<bool, Error> {
    value
        .as_bool()
        .ok_or_else(|| invalid("expected a FHIR boolean"))
}

fn list<'a>(value: &'a Value, field: &str) -> Result<&'a [Value], Error> {
    match value.get(field) {
        None => Ok(&[]),
        Some(Value::Array(items)) => Ok(items),
        _ => Err(invalid(format!("expected an array for FHIR {field}"))),
    }
}

fn unique<'a>(list: &'a [Value], key: &str, value: &str) -> Result<Option<&'a Value>, Error> {
    let mut matching = list.iter().filter(|item| item[key] == value);
    let found = matching.next();
    if matching.next().is_some() {
        return Err(invalid(format!("duplicate FHIR {value}")));
    }
    Ok(found)
}

fn required<'a>(list: &'a [Value], key: &str, value: &str) -> Result<&'a Value, Error> {
    unique(list, key, value)?.ok_or_else(|| invalid(format!("missing FHIR {value}")))
}
