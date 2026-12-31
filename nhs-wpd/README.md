# nhs-wpd

A streaming reader for the NHS Wales Shared Services Partnership (NWSSP) **Monthly GP Prescribing Data Extract**: presentation-level primary care prescribing in Wales, with exact decimal costs and companion lookup readers for chemical substances and practice addresses.

Also available as `nhs::wpd`, with the `wpd` feature of the `nhs` crate.

## Usage

```rust
use nhs_wpd::{Decimal, Reader};
use std::collections::BTreeMap;

let csv = "\
HB,Locality,PracticeID,BNFCode,BNFName,Items,NIC,ActCost,Quantity,DDD,ADQ,Period
7Z1,Z01,W99001,0407010H0AAAMAM,Paracetamol 500mg tablets,3,4.20,3.90,84,21.0,28.0,202609
";
let mut nic: BTreeMap<String, Decimal> = BTreeMap::new();
for row in Reader::new(csv.as_bytes())? {
    let row = row?;
    *nic.entry(row.practice_code).or_default() += row.nic;
}
assert_eq!(nic["W99001"].to_string(), "4.20");
# Ok::<(), nhs_wpd::Error>(())
```

Each monthly NWSSP extract contains three CSV files:

| File | Reader | Type |
|---|---|---|
| `GPDataYYYYMM.csv` | `Reader::from_path` / `Reader::new` | `Row` |
| `ChemSubstance.csv` | `read_chemical_substances` | `ChemicalSubstance` |
| `Address.csv` | `read_practice_addresses` | `PracticeAddress` |

Columns are matched by header name, ignoring case and surrounding spaces. The published `Address.csv` has no practice name or health board column: the name, when NWSSP has one, is in `street`, and `Row::health_board` gives a practice's board. The archives also hold `BNF.csv`, which this crate does not read. Costs and quantities are parsed as exact `rust_decimal::Decimal` values without silent rounding. `Row::health_board_ods_code` and `Row::practice_ods_code` convert codes into `nhs_core::OdsCode` values for offline lookups in `nhs-ods`.

## Data licence

This crate contains no NHS Wales data. NWSSP publishes the Monthly GP Prescribing Data Extract under the Open Government Licence v3.0.

## License

MIT OR Apache-2.0 OR GPL-2.0 OR GPL-3.0 OR BSD-3-Clause
