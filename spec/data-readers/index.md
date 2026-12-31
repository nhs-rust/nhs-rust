# Data readers

Status: in force since 2026-12-22, from the [audit](https://github.com/nhs-rust/nhs-rust/blob/c45e382/docs/audits/2026-12-22.md).

These rules cover `nhs-ods`, `nhs-epd`, `nhs-wpd` and `nhs-dmd`.

## Errors, not guesses

- A damaged row is an error that gives the line and, where possible, the column. It is never a value that looks right.
- For ODS and EPD field and row validation, the line is the physical start of the record. Count blank lines and newlines in quoted fields. CRLF counts as one line ending.
- Every EPD row has the same number of columns as the header. Each recognised column may appear only once, including aliases. Ignore surrounding whitespace and ASCII case when comparing names.
- In EPD headers with `BNF_CODE`, `BNF_CHEMICAL_SUBSTANCE` aliases `BNF_CHEMICAL_SUBSTANCE_CODE`. With `BNF_PRESENTATION_CODE`, it aliases `CHEMICAL_SUBSTANCE_BNF_DESCR`. Reject both aliases of the same field appearing together.
- Fields that identify a row, such as the practice code and presentation code, must not be empty. The exception is the published Welsh `Address.csv`, which has a row for an office with no practice code: it is returned with an empty code.
- ODS CSV exports are the exception on row length: rows may be short, because published files vary. Only columns 1, 2, 11 and 12 are required.
- Text is UTF-8. A byte that is not is an error, not a replacement character.
- An optional field may be missing or empty. Both mean `None`.
- A dm+d file without its main section is an error, not an empty list. So is a region export with no regions.
- A dm+d file contains one XML document. Allow whitespace, comments and processing instructions after the root element.
- Decimals are exact. A value with too much precision is an error. EPD decimal fields reject underscores. Exponents allow one optional sign followed by one or more ASCII digits.

## Round trips

- A type with both `Serialize` and `Deserialize` reads back what it wrote in JSON. Each file type has a test for this.

## Open and closed organisations

- A `Proposed` organisation is not open, on any date.
- A `Dormant` or `Closed` organisation is not open. If it has a close date, `is_open_on` uses that date instead, because the status describes the day of the export.
- An organisation is open through its close date, and closed from the next day.
- `lookup` answers from the snapshot alone, so any close date means closed, even one in the future. The docs point to `lookup_on` for any question about a date.

## ORD XML

- An ORD search page lists codes. Read organisation details to obtain every role, including non-primary and historical roles. The primary role alone cannot identify an integrated care board.
- Keep operational and legal dates separate. For an operational role on a date, both the organisation and role must be operating on that date. Start and end dates are inclusive.
- Each detail response contains one organisation. Require one operational period per organisation and per role. A legal period is optional. Reject duplicate periods, reversed ranges, invalid dates and extra content after the root element.

## FHIR R4 JSON

- Follow the [ORD transition mapping](ord-to-fhir.md). Keep search pages, organisation details and CodeSystem lookups distinct. Reject service errors, including OperationOutcome entries inside a bundle.
- Use the same inclusive date rules as ORD. Historical queries require matching lookup versions and organisation codes. A missing period in an organisation detail stays unknown.

## Codes

- ODS codes are trimmed and uppercased.
- GTINs of 13 and 14 digits that differ only by a leading zero are the same code.
- `0000000000` is not a valid NHS number, because it is used as a placeholder.
- Chains of historic dm+d codes are followed to the current one.
