use super::{ODS, Organisation, Period, ROLE, boolean, document, list, required, text};
use crate::{Date, Error, OdsCode, period::invalid};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::{HashMap, HashSet},
    io::Read,
};

const INSTANCE: &str = "https://digital.nhs.uk/services/organisation-data-service/CodeSystem/organization-role-instance";

/// Organisation and role dates from one set of CodeSystem lookups.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct History {
    /// Organisation code.
    pub code: OdsCode,
    /// CodeSystem version shared by all input records.
    pub version: String,
    /// Organisation status in this snapshot.
    pub active: bool,
    /// Organisation operating period.
    pub operational: Period,
    /// Legal existence, when published.
    pub legal: Option<Period>,
    /// All supplied role assignments in input order.
    pub roles: Vec<Assignment>,
}

impl History {
    /// Check the lookup set against a complete Organization resource from
    /// the same snapshot. Reject missing or extra assignments and conflicts
    /// in the status, codes or published role dates. Order does not matter.
    pub fn check_against(&self, detail: &Organisation) -> Result<(), Error> {
        if detail.code != self.code || detail.active.is_some_and(|a| a != self.active) {
            return Err(invalid("organisation code or status differs from lookup"));
        }
        let mut assignments: HashMap<_, _> =
            self.roles.iter().map(|r| (r.instance_id, r)).collect();
        for role in &detail.roles {
            let id = role.instance_id;
            let assignment = assignments
                .remove(&id)
                .ok_or_else(|| invalid(format!("missing lookup for role instance {id}")))?;
            if role.code != assignment.code
                || role.active.is_some_and(|a| a != assignment.active)
                || role
                    .operational
                    .is_some_and(|p| p != assignment.operational)
                || role.legal.is_some_and(|p| Some(p) != assignment.legal)
            {
                return Err(invalid(format!("conflicting data for role instance {id}")));
            }
        }
        if !assignments.is_empty() || detail.roles.len() != self.roles.len() {
            return Err(invalid("unexpected role instance lookup"));
        }
        Ok(())
    }

    /// Whether the organisation and a supplied assignment both operated on
    /// this date. A missing assignment cannot be inferred from the other roles.
    pub fn has_operational_role_on(&self, code: &str, date: Date) -> bool {
        self.operational.contains(date)
            && self
                .roles
                .iter()
                .any(|r| r.code == code && r.operational.contains(date))
    }
}

/// A role-instance lookup, including historical assignments.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Assignment {
    /// Code of this instance in the role-instance CodeSystem.
    pub instance_id: u32,
    /// ODS role code.
    pub code: String,
    /// Whether the role is primary.
    pub primary: bool,
    /// Role status in this snapshot.
    pub active: bool,
    /// When the organisation operated in this role.
    pub operational: Period,
    /// Legal dates for the role, if supplied.
    pub legal: Option<Period>,
}

/// Join saved `$lookup` Parameters responses for one organisation and its
/// role instances. Request `property=*` and the same `version` on both
/// CodeSystems. Supply every instance, including inactive assignments.
/// The reader checks the organisation, version, unique instance codes and
/// exactly one primary role. To detect missing secondary roles, compare
/// the result with a saved Organization using [`History::check_against`].
///
/// ```no_run
/// use nhs_ods::{Date, fhir};
/// use std::fs::File;
/// let org = File::open("organisation-lookup.json")?;
/// let roles = [File::open("primary.json")?, File::open("icb.json")?];
/// let history = fhir::read_history(org, roles)?;
/// let date = Date::constant(2024, 4, 1);
/// println!("{}", history.has_operational_role_on("RO318", date));
/// # Ok::<(), nhs_ods::Error>(())
/// ```
pub fn read_history(
    organisation: impl Read,
    instances: impl IntoIterator<Item = impl Read>,
) -> Result<History, Error> {
    let org = document(organisation, "Parameters")?;
    let org = Lookup::parse(&org, ODS)?;
    let code: OdsCode = org.code.parse()?;
    let mut roles = Vec::new();
    let mut seen = HashSet::new();
    for reader in instances {
        let record = document(reader, "Parameters")?;
        let record = Lookup::parse(&record, INSTANCE)?;
        if record.version != org.version
            || record.coding("orgCode", ODS)?.parse::<OdsCode>()? != code
        {
            return Err(invalid(
                "role instance belongs to a different organisation or version",
            ));
        }
        let instance_id = record.code.parse::<u32>().map_err(invalid)?;
        if !seen.insert(instance_id) {
            return Err(invalid("duplicate role instance code"));
        }
        roles.push(Assignment {
            instance_id,
            code: record.coding("role", ROLE)?.to_owned(),
            primary: boolean(&record.property("primaryRole")?["valueBoolean"])?,
            active: record.active()?,
            operational: record.operational()?,
            legal: record.legal()?,
        });
    }
    if roles.iter().filter(|r| r.primary).count() != 1 {
        return Err(invalid("expected exactly one primary role"));
    }
    Ok(History {
        code,
        version: org.version.to_owned(),
        active: org.active()?,
        operational: org.operational()?,
        legal: org.legal()?,
        roles,
    })
}

struct Lookup<'a> {
    code: &'a str,
    version: &'a str,
    properties: HashMap<&'a str, &'a Value>,
}

impl<'a> Lookup<'a> {
    fn parse(value: &'a Value, system: &str) -> Result<Self, Error> {
        let params = list(value, "parameter")?;
        let parameter = |name| required(params, "name", name);
        if text(parameter("system")?, "valueUri")? != system {
            return Err(invalid("unexpected lookup CodeSystem"));
        }
        let mut properties = HashMap::new();
        for param in params.iter().filter(|p| p["name"] == "property") {
            let parts = list(param, "part")?;
            let key = text(required(parts, "name", "code")?, "valueCode")?;
            // Organisation role properties may repeat and only describe
            // recent assignments. Use the separate instance lookups instead.
            match key {
                "status" | "opStartDate" | "opEndDate" | "legStartDate" | "legEndDate" => (),
                "primaryRole" | "orgCode" | "role" if system == INSTANCE => (),
                _ => continue,
            }
            let field = required(parts, "name", "value")?;
            if properties.insert(key, field).is_some() {
                return Err(invalid(format!("duplicate lookup property {key}")));
            }
        }
        Ok(Self {
            code: text(parameter("code")?, "valueCode")?,
            version: text(parameter("version")?, "valueString")?,
            properties,
        })
    }

    fn property(&self, key: &str) -> Result<&Value, Error> {
        self.properties
            .get(key)
            .copied()
            .ok_or_else(|| invalid(format!("missing lookup property {key}")))
    }

    fn coding(&self, key: &str, system: &str) -> Result<&str, Error> {
        let coding = &self.property(key)?["valueCoding"];
        // The NHS role-instance lookup uses its own system for the role
        // code. Organization extensions use ODSOrganisationRole.
        if coding["system"] != system && !(key == "role" && coding["system"] == INSTANCE) {
            return Err(invalid(format!("wrong coding system for {key}")));
        }
        text(coding, "code")
    }

    fn active(&self) -> Result<bool, Error> {
        match text(self.property("status")?, "valueCode")? {
            "active" => Ok(true),
            "inactive" | "retired" => Ok(false),
            _ => Err(invalid("invalid lookup status")),
        }
    }

    fn period(&self, start: &str, end: &str) -> Result<Period, Error> {
        let start = text(self.property(start)?, "valueDateTime")?;
        let end = self
            .properties
            .get(end)
            .map(|v| text(v, "valueDateTime"))
            .transpose()?;
        Period::parse(start, end)
    }

    fn operational(&self) -> Result<Period, Error> {
        self.period("opStartDate", "opEndDate")
    }

    fn legal(&self) -> Result<Option<Period>, Error> {
        (self.properties.contains_key("legStartDate") || self.properties.contains_key("legEndDate"))
            .then(|| self.period("legStartDate", "legEndDate"))
            .transpose()
    }
}
