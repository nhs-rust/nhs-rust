# nhs-core

The types and rules that the [nhs-rust](https://github.com/nhs-rust/nhs-rust) crates share.

- `OdsCode`: an NHS organisation code, trimmed and upper-cased.
- `NhsNumber`: a ten digit NHS number with a valid modulus 11 check digit. `0000000000` is rejected, because it is used as a placeholder. `Debug` and errors never show the digits.
- `HealthService`: one of the four devolved UK public health services — **NHS England**, **NHS Wales**, **NHS Scotland**, and **Health and Social Care in Northern Ireland** (Northern Ireland's public health service is named *Health and Social Care in Northern Ireland*, not "NHS Northern Ireland").
- `Date`: a calendar date (`jiff::civil::Date`).

```rust
use nhs_core::{HealthService, NhsNumber, OdsCode};

let code: OdsCode = " a81001 ".parse()?;
assert_eq!(code.as_str(), "A81001");

let number: NhsNumber = "999 000 0018".parse()?;
assert_eq!(number.as_str(), "9990000018");

assert_eq!(
    HealthService::HealthAndSocialCareNorthernIreland.name(),
    "Health and Social Care in Northern Ireland"
);
# Ok::<(), nhs_core::Error>(())
```

A valid check digit does not show that a number was ever issued to anyone.

Most programs can use these through the `nhs` crate.
