use nhs_ods::{
    Date,
    fhir::{read_history, read_organisation, read_search},
};
use serde_json::{Value, json};

const ICB: &str = include_str!("fixtures/fhir-icb.json");
const ODS: &str = "https://fhir.nhs.uk/Id/ods-organization-code";
const INSTANCES: &str = "https://digital.nhs.uk/services/organisation-data-service/CodeSystem/organization-role-instance";

#[test]
fn pages_distinguish_absent_fields_empty_results_and_service_errors() {
    let icb: Value = serde_json::from_str(ICB).unwrap();
    let board = json!({"resourceType":"Organization","name":"EXAMPLE BOARD",
        "identifier":[{"system": ODS,"value":" zz8 "}]});
    let first = json!({"resourceType":"Bundle","type":"searchset",
        "link":[{"relation":"self","url":"first"},{"relation":"next","url":"second"}],
        "entry":[{"resource":icb},{"resource":{"resourceType":"Location"}},{"resource":board}]});
    let page = read_search(first.to_string().as_bytes()).unwrap();
    assert_eq!(page.next.as_deref(), Some("second"));
    assert_eq!(page.organisations.len(), 2);
    assert_eq!(
        page.organisations[0],
        read_organisation(ICB.as_bytes()).unwrap()
    );
    assert_eq!(page.organisations[1].code.as_str(), "ZZ8");
    assert_eq!(page.organisations[1].active, None);
    assert!(page.organisations[1].roles.is_empty());
    crate::assert_json_round_trip(&page);
    let last =
        read_search(&br#"{"resourceType":"Bundle","type":"searchset","total":0}"#[..]).unwrap();
    assert!(last.organisations.is_empty() && last.next.is_none());
    for value in [
        icb,
        json!({"resourceType":"OperationOutcome"}),
        json!({"resourceType":"Bundle","type":"collection"}),
        json!({"resourceType":"Bundle","type":"searchset","entry":{}}),
        json!({"resourceType":"Bundle","type":"searchset","entry":[{}]}),
        json!({"resourceType":"Bundle","type":"searchset","entry":[{"resource":{"resourceType":"OperationOutcome"}}]}),
        json!({"resourceType":"Bundle","type":"searchset","link":[{"relation":"next","url":""}]}),
    ] {
        assert!(read_search(value.to_string().as_bytes()).is_err());
    }
    assert!(read_organisation(first.to_string().as_bytes()).is_err());
}

#[test]
fn search_excludes_related_organisations_and_rejects_invalid_modes() {
    let board = json!({"resourceType":"Organization","name":"EXAMPLE BOARD",
        "identifier":[{"system":ODS,"value":"ZZ8"}]});
    let icb: Value = serde_json::from_str(ICB).unwrap();
    let mut bundle = json!({"resourceType":"Bundle","type":"searchset","entry":[
        {"resource":board,"search":{"mode":"include"}},
        {"resource":icb,"search":{"mode":"match"}},
        {"resource":board,"search":{"score":1}}
    ]});
    let page = read_search(bundle.to_string().as_bytes()).unwrap();
    let codes: Vec<_> = page
        .organisations
        .iter()
        .map(|org| org.code.as_str())
        .collect();
    assert_eq!(codes, ["ZZ9", "ZZ8"]);
    for search in [
        json!({"mode":"outcome"}),
        json!({"mode":"unknown"}),
        json!({"mode":null}),
        json!({"mode":false}),
        json!("match"),
    ] {
        bundle["entry"][0]["search"] = search;
        assert!(read_search(bundle.to_string().as_bytes()).is_err());
    }
    bundle["entry"][0] = json!({"resource":{"resourceType":"OperationOutcome"},
                                "search":{"mode":"include"}});
    assert!(read_search(bundle.to_string().as_bytes()).is_err());
}

#[test]
fn roles_keep_independent_dates_and_repeated_codes() {
    let org = read_organisation(ICB.as_bytes()).unwrap();
    assert_eq!(org.code.as_str(), "ZZ9");
    assert_eq!(org.active, Some(true));
    let [old, new, _] = &org.roles[..] else {
        panic!()
    };
    assert_eq!(old.code, "RO262");
    assert_eq!(old.active, Some(false));
    assert_eq!(old.legal, None);
    assert!(
        old.operational
            .unwrap()
            .contains(Date::constant(2022, 6, 30))
    );
    assert!(
        !old.operational
            .unwrap()
            .contains(Date::constant(2022, 7, 1))
    );
    assert_eq!(new.code, "RO318");
    assert_eq!(new.instance_id, 3);
    assert!(!new.legal.unwrap().contains(Date::constant(2026, 4, 1)));
    assert!(
        new.operational
            .unwrap()
            .contains(Date::constant(2026, 4, 1))
    );
    let repeated = ICB
        .replace("RO262", "RO318")
        .replace(
            "\"active\", \"valueBoolean\"",
            "\"custom\", \"valueBoolean\"",
        )
        .replace("Extension-England-TypedPeriod", "other");
    let org = read_organisation(repeated.as_bytes()).unwrap();
    assert_eq!(org.roles[0].code, org.roles[1].code);
    assert_ne!(org.roles[0].instance_id, org.roles[1].instance_id);
    assert_eq!(org.roles[0].active, None);
    assert_eq!(org.roles[0].operational, None);
}

#[test]
fn malformed_details_are_rejected() {
    for input in [
        format!("{ICB}{{}}"),
        ICB.replace("ZZ9", "!"),
        ICB.replace("ods-organization-code", "other"),
        ICB.replace("https://example.org/code", ODS),
        ICB.replace("ODSOrganisationRole", "other"),
        ICB.replace("England-PeriodType", "other"),
        ICB.replace("Legal", "Operational"),
        ICB.replace("2022-06-30", "2016-06-30"),
        ICB.replace("2022-07-01", "2022-07-01T00:00:00Z"),
        ICB.replace("2022-07-01", "2022-02-29"),
        ICB.replace("Integer\": 2", "Integer\": 3"),
        ICB.replace("Integer\": 2", "Integer\": -1"),
        ICB.replace("false", "0"),
    ] {
        assert!(read_organisation(input.as_bytes()).is_err(), "{input}");
    }
}

fn property(code: &str, mut value: Value) -> Value {
    value["name"] = json!("value");
    json!({"name":"property","part":[value,{"name":"code","valueCode":code}]})
}

fn lookup(system: &str, code: &str, properties: Vec<Value>) -> String {
    let mut params = vec![
        json!({"name":"version","valueString":"2026-12-27"}),
        json!({"name":"system","valueUri":system}),
        json!({"name":"code","valueCode":code}),
    ];
    params.extend(properties);
    json!({"resourceType":"Parameters","parameter":params}).to_string()
}

fn date(field: &str, day: &str) -> Value {
    property(field, json!({"valueDateTime":day}))
}

fn assignment(id: &str, role: &str, primary: bool, start: &str, end: Option<&str>) -> String {
    let mut properties = vec![
        property(
            "role",
            json!({"valueCoding":{"system":INSTANCES,"code":role}}),
        ),
        property(
            "orgCode",
            json!({"valueCoding":{"system":ODS,"code":"ZZ9"}}),
        ),
        property("primaryRole", json!({"valueBoolean":primary})),
        date("opStartDate", start),
    ];
    if let Some(end) = end {
        properties.push(date("opEndDate", end));
        properties.push(property("status", json!({"valueCode":"retired"})));
    } else {
        properties.push(property("status", json!({"valueCode":"active"})));
    }
    if role == "RO318" {
        properties.push(date("legStartDate", start));
        properties.push(date("legEndDate", "2026-03-31"));
    }
    lookup(INSTANCES, id, properties)
}

fn organisation() -> String {
    lookup(
        ODS,
        "ZZ9",
        vec![
            date("opStartDate", "2017-04-01"),
            date("legStartDate", "2022-07-01"),
            date("legEndDate", "2026-03-31"),
            property("status", json!({"valueCode":"active"})),
            property("role", json!({"valueCoding":{"code":"RO261"}})),
            property("role", json!({"valueCoding":{"code":"RO318"}})),
        ],
    )
}

#[test]
fn history_joins_only_matching_snapshots_and_checks_both_periods() {
    let org = organisation();
    let primary = assignment("1", "RO261", true, "2017-04-01", None);
    let former = assignment("2", "RO262", false, "2017-04-01", Some("2022-06-30"));
    let icb = assignment("3", "RO318", false, "2022-07-01", None);
    let history = read_history(
        org.as_bytes(),
        [icb.as_bytes(), primary.as_bytes(), former.as_bytes()],
    )
    .unwrap();
    assert!(history.active);
    assert!(history.roles[1].primary);
    assert!(!history.roles[2].active);
    assert_eq!(history.legal, history.roles[0].legal);
    assert!(history.has_operational_role_on("RO262", Date::constant(2022, 6, 30)));
    assert!(!history.has_operational_role_on("RO262", Date::constant(2022, 7, 1)));
    assert!(history.has_operational_role_on("RO318", Date::constant(2026, 4, 1)));
    crate::assert_json_round_trip(&history);
    let detail = read_organisation(ICB.as_bytes()).unwrap();
    history.check_against(&detail).unwrap();
    for input in [
        ICB.replace("ZZ9", "ZZ8"),
        ICB.replace("RO318", "RO319"),
        ICB.replace("2022-07-01", "2022-07-02"),
        ICB.replace("2026-03-31", "2026-04-01"),
        ICB.replace("false", "true"),
        ICB.replace("Integer\": 2", "Integer\": 42"),
    ] {
        let changed = read_organisation(input.as_bytes()).unwrap();
        assert!(history.check_against(&changed).is_err());
    }
    let partial = read_history(org.as_bytes(), [primary.as_bytes(), icb.as_bytes()]).unwrap();
    assert!(partial.check_against(&detail).is_err());
    let mut incomplete = detail;
    incomplete.roles.pop();
    assert!(history.check_against(&incomplete).is_err());

    #[cfg(feature = "ord")]
    {
        let xml =
            nhs_ods::ord::read_organisation(&include_bytes!("fixtures/ord-icb.xml")[..]).unwrap();
        assert_eq!(xml.code, history.code);
        assert_eq!(xml.operational, history.operational);
        assert_eq!(xml.legal, history.legal);
        for role in xml.roles {
            let r = history.roles.iter().find(|r| r.code == role.id).unwrap();
            assert_eq!(r.operational, role.operational);
            assert_eq!(r.legal, role.legal);
            assert_eq!(r.active, role.active);
            assert_eq!(r.primary, role.primary);
        }
    }

    let closed = lookup(
        ODS,
        "ZZ9",
        vec![
            property("status", json!({"valueCode":"retired"})),
            date("opStartDate", "2017-04-01"),
            date("opEndDate", "2020-03-31"),
        ],
    );
    let h = read_history(closed.as_bytes(), [primary.as_bytes()]).unwrap();
    assert!(!h.active);
    assert!(h.has_operational_role_on("RO261", Date::constant(2020, 3, 31)));
    assert!(!h.has_operational_role_on("RO261", Date::constant(2020, 4, 1)));
}

#[test]
fn history_rejects_missing_mismatched_and_ambiguous_data() {
    let org = organisation();
    let primary = assignment("1", "RO261", true, "2017-04-01", None);
    let other = assignment("2", "RO262", false, "2017-04-01", Some("2022-06-30"));
    for invalid in [
        other.replace("ZZ9", "ZZ8"),
        other.replace("2026-12-27", "2026-12-26"),
        other.replace("organization-role-instance", "other"),
        other.replace("ods-organization-code", "other"),
        other.replace("opStartDate", "other"),
        other.replace("opEndDate", "opStartDate"),
        other.replace("opEndDate", "legEndDate"),
        other.replace("2022-06-30", ""),
        assignment("unknown", "RO262", false, "2017-04-01", None),
        other.replace("2017-04-01", "2023-04-01"),
        other.replace("retired", "unknown"),
        assignment("2", "RO262", true, "2017-04-01", None),
        primary.clone(),
    ] {
        assert!(
            read_history(org.as_bytes(), [primary.as_bytes(), invalid.as_bytes()]).is_err(),
            "{invalid}"
        );
    }
    assert!(read_history(org.as_bytes(), [other.as_bytes()]).is_err());
    assert!(read_history(other.as_bytes(), [primary.as_bytes()]).is_err());
    assert!(read_history(org.as_bytes(), [ICB.as_bytes()]).is_err());
}
