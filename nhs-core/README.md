# nhs-core

The types and rules that the [nhs-rust](https://github.com/nhs-rust/nhs-rust) crates share.

- `OdsCode`: an NHS organisation code, trimmed and upper-cased.
- `NhsNumber`: a ten digit NHS number with a valid modulus 11 check digit. `0000000000` is rejected, because it is used as a placeholder. `Debug` and errors never show the digits.
- `Date`: a calendar date (`jiff::civil::Date`).

```rust
use nhs_core::{NhsNumber, OdsCode};

let code: OdsCode = " a81001 ".parse()?;
assert_eq!(code.as_str(), "A81001");

let number: NhsNumber = "999 000 0018".parse()?;
assert_eq!(number.as_str(), "9990000018");
# Ok::<(), nhs_core::Error>(())
```

A valid check digit does not show that a number was ever issued to anyone.

Most programs can use these through the `nhs` crate.
