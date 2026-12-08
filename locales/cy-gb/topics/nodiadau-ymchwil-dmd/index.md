# Nodiadau ymchwil dm+d

Ymchwiliwyd 2026-12-08. Am y crate Rust, gweler [nhs-dmd](../nhs-geiriadur-meddyginiaethau-a-dyfeisiau/).

## Beth yw dm+d

- Geiriadur meddyginiaethau a dyfeisiau'r GIG: disgrifiadau a chodau ar gyfer meddyginiaethau a dyfeisiau a ddefnyddir ar draws y GIG.
- Safon wybodaeth y GIG **SCCI0052**.
- Caiff ei gynnal gan NHSBSA (y tîm Data Meddyginiaethau) mewn partneriaeth â NHS England, ar ran yr Adran Iechyd a Gofal Cymdeithasol (DHSC).
- Mae pob dynodydd dm+d yn ddynodydd SNOMED CT (Estyniad Cyffuriau'r DU neu'r fersiwn Ryngwladol). Gall rhai codau sy'n ddilys yn dm+d fod yn anweithredol yn SNOMED CT.

## Dosbarthu

- Caiff ei gyhoeddi ar NHS TRUD (rhaid cofrestru a derbyn trwydded).
- Detholiad llawn bob wythnos: fel arfer caiff ei dynnu ddydd Iau a'i gyhoeddi'r dydd Llun canlynol.
- Is-becyn wythnosol: 7 ffeil XML ynghyd â sgemâu XSD, a ffeil zip GTIN (AMPP i GTIN).
- Is-becyn atodol: BNF/ATC (VMP yn unig; nid yw mapiau AMP yn cael eu rhyddhau mwyach), codau hanesyddol, cynhwysion VTM (o Ch3 2024), a Theulu Masnach / Grŵp Teulu Masnach (o Ch2 2026, manyleb v5.0).
- Trefn llwytho er mwyn cywirdeb cyfeiriadol: Chwilio/Cynhwysyn, VTM, VMP, AMP/VMPP, AMPP, yna pecynnau cyfuniad, yna'r ffeiliau atodol.
- Nodiadau rhyddhau wythnosol "dm+d extract comms" (.docx) ar dudalen ryddhau NHSBSA.

## Ffeiliau XML (elfennau gwraidd)

| Ffeil | Elfen wraidd | Adrannau |
|---|---|---|
| VTM | `VIRTUAL_THERAPEUTIC_MOIETIES` | `VTM` |
| VMP | `VIRTUAL_MED_PRODUCTS` | `VMPS/VMP`, `VIRTUAL_PRODUCT_INGREDIENT/VPI`, `ONT_DRUG_FORM/ONT`, `DRUG_FORM/DFORM`, `DRUG_ROUTE/DROUTE`, `CONTROL_DRUG_INFO/CONTROL_INFO` |
| AMP | `ACTUAL_MEDICINAL_PRODUCTS` | `AMPS/AMP`, `AP_INGREDIENT/AP_ING`, `LICENSED_ROUTE/LIC_ROUTE`, `AP_INFORMATION/AP_INFO` |
| VMPP | `VIRTUAL_MED_PRODUCT_PACK` | `VMPPS/VMPP`, `DRUG_TARIFF_INFO/DTINFO`, `COMB_CONTENT/CCONTENT` |
| AMPP | `ACTUAL_MEDICINAL_PROD_PACKS` | `AMPPS/AMPP`, `APPLIANCE_PACK_INFO/PACK_INFO`, `DRUG_PRODUCT_PRESCRIB_INFO/PRESCRIB_INFO`, `MEDICINAL_PRODUCT_PRICE/PRICE_INFO`, `REIMBURSEMENT_INFO/REIMB_INFO`, `COMB_CONTENT/CCONTENT` |
| Cynhwysyn | `INGREDIENT_SUBSTANCES` | `ING` |
| Chwilio | `LOOKUP` | 26 tabl, pob `INFO` gyda `CD` a `DESC` (a `CDDT`, `CDPREV`, `INVALID` i rai) |
| GTIN | `GTIN_DETAILS` | `AMPPS/AMPP/GTINDATA` |
| BNF/ATC | `BNF_DETAILS` | `VMPS/VMP`, `AMPS/AMP` |
| Codau hanesyddol | `HISTORY` | `VTMS`, `VMPS`, `INGS`, `SUPPS`, `FORMS`, `ROUTES`, `UOMS` |
| Cynhwysion VTM | `VTM_INGREDIENTS` | `VTM_ING` |
| Teulu Masnach | `TRADE_FAMILY` | `TFS/TF`, `TFGS/TFG`, `TF_AMPS/TF_AMP` |

Confensiynau tagiau: `DT` = dyddiad `CCYY-MM-DD`; `CD` = cod o'r ffeil chwilio; `NM` = enw; `ID` = allwedd. Mae baneri fel `INVALID`, `SUG_F`, ac `EMA` naill ai'n absennol neu'n `1`. Mae prisiau'n gyfanrifau mewn ceiniogau.

Hynodion y fanyleb:

- Mae tabl GTIN yn dangos tag cau `</GTINDATA>` heb dag agor. Mae'r crate yn modelu `GTINDATA` fel plentyn ailadroddus i `AMPP`.
- Nid yw `AP_INGREDIENT` (ecsipientau AMP) yn cael ei lenwi mwyach.
- Nid yw `ENURSE_F` a `LTD_STAB` yn cael eu llenwi mwyach.

## Ffyrdd eraill o gael mynediad

- Mae Gweinydd Terminoleg NHS England (FHIR) yn cynnwys dm+d: https://digital.nhs.uk/services/terminology-server
- Porwr dm+d: https://services.nhsbsa.nhs.uk/dmd-browser/

## Ffynonellau

- https://www.nhsbsa.nhs.uk/pharmacies-gp-practices-and-appliance-contractors/nhs-dictionary-medicines-and-devices-dmd
- https://www.nhsbsa.nhs.uk/pharmacies-gp-practices-and-appliance-contractors/nhs-dictionary-medicines-and-devices-dmd/about-dmd
- https://www.nhsbsa.nhs.uk/pharmacies-gp-practices-and-appliance-contractors/nhs-dictionary-medicines-and-devices-dmd/release-dmd-files
- Technical Specification of Data Files, R2 v5.0, July 2026: https://www.nhsbsa.nhs.uk/sites/default/files/2026-07/Technical%20Specification%20of%20Data%20Files_R2%20v5.0_Jul_26.docx
- Data Model, R2 v5.0, July 2026: https://www.nhsbsa.nhs.uk/sites/default/files/2026-07/Data%20Model_R2_v5.0_Jul_26.docx
- Editorial Policy, R2 v5.0, July 2026: https://www.nhsbsa.nhs.uk/sites/default/files/2026-07/Editorial%20Policy_R2%20v5.0_Jul_26.docx

Cyfieithiadau: [العربية](../../../ar-001/topics/ملاحظات-بحث-dmd/), [Cymraeg](../../../cy-001/topics/nodiadau-ymchwil-dmd/), [English](../../../en-001/topics/dmd-research-notes/), [हिन्दी](../../../hi-001/topics/dmd-शोध-टिप्पणियाँ/), [中文](../../../zh-001/topics/dmd-研究笔记/)
