# Reading ODS role histories after the ORD API transition

Reviewed 28 December 2026 against NHS England’s [API comparison](https://digital.nhs.uk/services/organisation-data-service/organisation-data-service-apis/choosing-an-organisation-data-service-api) and the [Organisation Data Terminology specification](https://digital.nhs.uk/developer/api-catalogue/organisation-data-terminology). NHS England recommends FHIR R4 for new integrations. Its proposed September 2027 retirement date for ORD depends on feedback.

## Decision

Keep `nhs_ods::ord` for saved XML. Use the independent `nhs_ods::fhir` module for saved FHIR R4 JSON. Preserve the distinction between a search page and a single record. The caller obtains the responses and handles pagination. The production service requires application authentication, so a reader of saved files needs no API key.

## Field mapping

The [OpenAPI examples](https://digital.nhs.uk/restapi/oas/581286) for `GET /Organization` and `GET /Organization/{id}` show how the fields differ from [ORD XML](https://digital.nhs.uk/services/organisation-data-service/organisation-data-service-apis/technical-guidance-ord/organisation-endpoint).

| Question | FHIR R4 representation |
|---|---|
| Which records match? | Read `Organization` entries with [search mode](https://hl7.org/fhir/R4/bundle-definitions.html#Bundle.entry.search.mode) `match` or no mode. Skip related records marked `include`. Report the `next` link when present. |
| Which organisation? | Select the identifier with system `https://fhir.nhs.uk/Id/ods-organization-code` and validate its value with `OdsCode`. The detail endpoint uses this code as its path parameter. |
| Which roles? | Each `Extension-England-OrganisationRole` has an instance ID and a `roleCode` coding. Match by system and code. The examples use `Organization.type` for record use and class. |
| When did a role apply? | Within that role, pair each `Extension-England-TypedPeriod` value with its `dateType`. Keep legal and operational periods distinct. Preserve separate instances of the same role. |
| What is active now? | Keep the organisation’s `active` flag and each role’s `active` extension separate. Search with `roleCode` for history. `activeRoleCode` restricts matches to active roles. |

## Reconstructing history

The three example organisations in the search and detail responses show role periods but no separate organisation operating period or primary-role flag. An organisation can predate an ICB role. Copying the role dates into the organisation would give incorrect historical answers.

Use the following CodeSystems from the same snapshot as the records.

- [ods-organization-code](https://digital.nhs.uk/services/organisation-data-service/codesystem/ods-organization-code) supplies organisation dates in `opStartDate`, `opEndDate`, `legStartDate` and `legEndDate`. Its non-primary roles cover active or most recent roles only.
- [organization-role-instance](https://digital.nhs.uk/services/organisation-data-service/codesystem/organization-role-instance-info) preserves historical assignments. Join `orgCode` to the organisation and retain each instance’s `role`, `primaryRole`, `status` and four date properties separately. The instance dataset is too large for one response.
- [ODSOrganisationRole](https://digital.nhs.uk/services/organisation-data-service/codesystem/odsorganisationrole-info) describes the role codes and their `primaryRole` flag. Check for exactly one primary role when the full history is available.

## Reading a snapshot

Enable `nhs-ods` feature `fhir`. Use `read_search` for a searchset Bundle,
`read_organisation` for an Organization and `read_history` for a set of
CodeSystem `$lookup` Parameters responses. A search page exposes its next
link without following it. Neither an absent role period nor a missing
active flag is inferred from another field.

Reject `OperationOutcome` resources regardless of [search mode](https://hl7.org/fhir/R4/valueset-search-entry-mode.html).
An `outcome` entry, an unrecognised mode or malformed search metadata also
makes the page invalid. Keep the remaining matches in response order.

For history, request `property=*` on every lookup. The default response can
omit operational dates. Supply the same explicit `version` on both systems.
On 29 December the sandbox returned different default versions for the two
systems. The organisation code identifies the first lookup. Each role
extension’s `instanceID` identifies one lookup in `organization-role-instance`.

- For the role property in instance lookups, accept the instance system used
  by the sandbox as well as `ODSOrganisationRole`. In an Organization
  extension require `ODSOrganisationRole`.
- Treat `retired` and `inactive` as inactive. Reject unrecognised statuses.
- Join on the ODS code and version, rejecting repeated instance IDs. Require
  exactly one primary assignment. Use `History::check_against` with
  a complete Organization to check for missing or extra assignments,
  inconsistent dates, role codes and active flags. The lookups alone
  cannot reveal a missing secondary assignment.
- Check organisation and role operational dates together, including both
  endpoints. Keep any legal dates separate.

## Acceptance checks for an offline reader

Compare a Scottish health board, an inactive practice and an ICB that previously held a different role against ORD records from the same snapshot. Where data is missing, preserve that uncertainty and expose only the queries the data supports.

Use synthetic fixtures for multiple identifiers, roles out of order, repeated role codes, differing legal and operational end dates, a second page, and a service error. A service error must never look like an empty page. Verify the first and last days of each period against the [reader rules](index.md).

## Comparison on 29 December 2026

The published search and detail examples and a paginated sandbox search
parsed successfully. The reader also loaded 48 organisations from the
`RO318` search and 14 from the `RO190` search. Compared three public ORD XML details with their
sandbox Organization resources and with both CodeSystems at version
`2026-12-27`. ORD serves current records. All three had last changed before
that version. No response files are stored in the repository.

| Sample | Assignments checked |
|---|---|
| Scottish health board | One primary role |
| Closed Scottish practice | Two retired roles |
| Integrated care board | Primary role, retired commissioning role and current ICB role |

All three organisation codes, names, active flags and operational periods
matched. All six role assignments matched on role code, active and primary
flags and operational period. Date queries agreed on the day before, on and
after every start and published end. In all three records FHIR supplied
legal dates equal to operational dates where ORD omitted the legal period.
Preserve each response as supplied. The synthetic tests also cover cases
where the two periods differ.
