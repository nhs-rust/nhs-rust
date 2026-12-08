# dm+d research notes

Researched 2026-12-08. For the Rust crate, see [nhs-dmd](../nhs-dmd/).

## What dm+d is

- NHS dictionary of medicines and devices: descriptions and codes for medicines and devices used across the NHS.
- NHS information standard **SCCI0052**.
- Maintained by NHSBSA (Medicines Data team) in partnership with NHS England, on behalf of the Department of Health and Social Care (DHSC).
- Every dm+d identifier is a SNOMED CT identifier (UK Drug Extension or International). Some codes valid in dm+d may be inactive in SNOMED CT.

## Distribution

- Published on NHS TRUD (registration and license required).
- Full extract weekly: extracted typically on Thursday, published the following Monday.
- Weekly subpack: 7 XML files plus XSD schemas, and a GTIN zip file (AMPP to GTIN).
- Supplementary subpack: BNF/ATC (VMP only; AMP mappings are no longer released), historic codes, VTM ingredients (from Q3 2024), and Trade Family / Trade Family Group (from Q2 2026, specification v5.0).
- Load order for referential integrity: Lookup/Ingredient, VTM, VMP, AMP/VMPP, AMPP, then combination packs, then supplementary files.
- Weekly "dm+d extract comms" release notes (.docx) on the NHSBSA release page.

## XML files (root elements)

| File | Root element | Sections |
|---|---|---|
| VTM | `VIRTUAL_THERAPEUTIC_MOIETIES` | `VTM` |
| VMP | `VIRTUAL_MED_PRODUCTS` | `VMPS/VMP`, `VIRTUAL_PRODUCT_INGREDIENT/VPI`, `ONT_DRUG_FORM/ONT`, `DRUG_FORM/DFORM`, `DRUG_ROUTE/DROUTE`, `CONTROL_DRUG_INFO/CONTROL_INFO` |
| AMP | `ACTUAL_MEDICINAL_PRODUCTS` | `AMPS/AMP`, `AP_INGREDIENT/AP_ING`, `LICENSED_ROUTE/LIC_ROUTE`, `AP_INFORMATION/AP_INFO` |
| VMPP | `VIRTUAL_MED_PRODUCT_PACK` | `VMPPS/VMPP`, `DRUG_TARIFF_INFO/DTINFO`, `COMB_CONTENT/CCONTENT` |
| AMPP | `ACTUAL_MEDICINAL_PROD_PACKS` | `AMPPS/AMPP`, `APPLIANCE_PACK_INFO/PACK_INFO`, `DRUG_PRODUCT_PRESCRIB_INFO/PRESCRIB_INFO`, `MEDICINAL_PRODUCT_PRICE/PRICE_INFO`, `REIMBURSEMENT_INFO/REIMB_INFO`, `COMB_CONTENT/CCONTENT` |
| Ingredient | `INGREDIENT_SUBSTANCES` | `ING` |
| Lookup | `LOOKUP` | 26 tables, each `INFO` with `CD` and `DESC` (and `CDDT`, `CDPREV`, `INVALID` for some) |
| GTIN | `GTIN_DETAILS` | `AMPPS/AMPP/GTINDATA` |
| BNF/ATC | `BNF_DETAILS` | `VMPS/VMP`, `AMPS/AMP` |
| Historic codes | `HISTORY` | `VTMS`, `VMPS`, `INGS`, `SUPPS`, `FORMS`, `ROUTES`, `UOMS` |
| VTM Ingredient | `VTM_INGREDIENTS` | `VTM_ING` |
| Trade Family | `TRADE_FAMILY` | `TFS/TF`, `TFGS/TFG`, `TF_AMPS/TF_AMP` |

Tag conventions: `DT` = date `CCYY-MM-DD`; `CD` = code from lookup; `NM` = name; `ID` = key. Flags such as `INVALID`, `SUG_F`, and `EMA` are either absent or `1`. Prices are integers in pence.

Specification quirks:

- The GTIN table shows a closing `</GTINDATA>` with no opening tag. The crate models `GTINDATA` as a repeated child of `AMPP`.
- `AP_INGREDIENT` (AMP excipients) is no longer populated.
- `ENURSE_F` and `LTD_STAB` are no longer populated.

## Other access routes

- NHS England Terminology Server (FHIR) holds dm+d: https://digital.nhs.uk/services/terminology-server
- dm+d browser: https://services.nhsbsa.nhs.uk/dmd-browser/

## Sources

- https://www.nhsbsa.nhs.uk/pharmacies-gp-practices-and-appliance-contractors/nhs-dictionary-medicines-and-devices-dmd
- https://www.nhsbsa.nhs.uk/pharmacies-gp-practices-and-appliance-contractors/nhs-dictionary-medicines-and-devices-dmd/about-dmd
- https://www.nhsbsa.nhs.uk/pharmacies-gp-practices-and-appliance-contractors/nhs-dictionary-medicines-and-devices-dmd/release-dmd-files
- Technical Specification of Data Files, R2 v5.0, July 2026: https://www.nhsbsa.nhs.uk/sites/default/files/2026-07/Technical%20Specification%20of%20Data%20Files_R2%20v5.0_Jul_26.docx
- Data Model, R2 v5.0, July 2026: https://www.nhsbsa.nhs.uk/sites/default/files/2026-07/Data%20Model_R2_v5.0_Jul_26.docx
- Editorial Policy, R2 v5.0, July 2026: https://www.nhsbsa.nhs.uk/sites/default/files/2026-07/Editorial%20Policy_R2%20v5.0_Jul_26.docx

Translations: [العربية](../../../ar-001/topics/ملاحظات-بحث-dmd/), [Cymraeg](../../../cy-001/topics/nodiadau-ymchwil-dmd/), [English](../../../en-001/topics/dmd-research-notes/), [हिन्दी](../../../hi-001/topics/dmd-शोध-टिप्पणियाँ/), [中文](../../../zh-001/topics/dmd-研究笔记/)
