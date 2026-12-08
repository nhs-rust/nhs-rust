# dm+d शोध टिप्पणियाँ

शोध की तिथि: 2026-12-08। Rust crate के लिए देखें [nhs-dmd](../nhs-औषधि-और-उपकरण-शब्दकोश/)।

## dm+d क्या है

- NHS औषधि और उपकरण शब्दकोश: NHS में उपयोग होने वाली औषधियों और उपकरणों के विवरण और कोड।
- NHS सूचना मानक **SCCI0052**।
- NHSBSA (मेडिसिन्स डेटा टीम) इसे NHS England के साथ साझेदारी में, स्वास्थ्य एवं सामाजिक देखभाल विभाग (DHSC) की ओर से बनाए रखती है।
- हर dm+d पहचानकर्ता एक SNOMED CT पहचानकर्ता है (UK ड्रग एक्सटेंशन या अंतरराष्ट्रीय)। dm+d में मान्य कुछ कोड SNOMED CT में निष्क्रिय हो सकते हैं।

## वितरण

- NHS TRUD पर प्रकाशित (पंजीकरण और लाइसेंस आवश्यक)।
- हर सप्ताह पूरा डेटा: आम तौर पर गुरुवार को निकाला जाता है और अगले सोमवार को प्रकाशित होता है।
- साप्ताहिक उप-पैक: 7 XML फ़ाइलें और उनके XSD स्कीमा, तथा एक GTIN ज़िप फ़ाइल (AMPP से GTIN)।
- पूरक उप-पैक: BNF/ATC (केवल VMP; AMP मैपिंग अब जारी नहीं होती), ऐतिहासिक कोड, VTM घटक (2024 की तीसरी तिमाही से), और ट्रेड फ़ैमिली / ट्रेड फ़ैमिली ग्रुप (2026 की दूसरी तिमाही से, विनिर्देश v5.0)।
- संदर्भात्मक अखंडता के लिए लोड करने का क्रम: लुकअप/घटक, VTM, VMP, AMP/VMPP, AMPP, फिर संयोजन पैक, फिर पूरक फ़ाइलें।
- NHSBSA के रिलीज़ पेज पर हर सप्ताह "dm+d extract comms" रिलीज़ नोट्स (.docx)।

## XML फ़ाइलें (रूट एलिमेंट)

| फ़ाइल | रूट एलिमेंट | खंड |
|---|---|---|
| VTM | `VIRTUAL_THERAPEUTIC_MOIETIES` | `VTM` |
| VMP | `VIRTUAL_MED_PRODUCTS` | `VMPS/VMP`, `VIRTUAL_PRODUCT_INGREDIENT/VPI`, `ONT_DRUG_FORM/ONT`, `DRUG_FORM/DFORM`, `DRUG_ROUTE/DROUTE`, `CONTROL_DRUG_INFO/CONTROL_INFO` |
| AMP | `ACTUAL_MEDICINAL_PRODUCTS` | `AMPS/AMP`, `AP_INGREDIENT/AP_ING`, `LICENSED_ROUTE/LIC_ROUTE`, `AP_INFORMATION/AP_INFO` |
| VMPP | `VIRTUAL_MED_PRODUCT_PACK` | `VMPPS/VMPP`, `DRUG_TARIFF_INFO/DTINFO`, `COMB_CONTENT/CCONTENT` |
| AMPP | `ACTUAL_MEDICINAL_PROD_PACKS` | `AMPPS/AMPP`, `APPLIANCE_PACK_INFO/PACK_INFO`, `DRUG_PRODUCT_PRESCRIB_INFO/PRESCRIB_INFO`, `MEDICINAL_PRODUCT_PRICE/PRICE_INFO`, `REIMBURSEMENT_INFO/REIMB_INFO`, `COMB_CONTENT/CCONTENT` |
| घटक | `INGREDIENT_SUBSTANCES` | `ING` |
| लुकअप | `LOOKUP` | 26 तालिकाएँ, हर `INFO` में `CD` और `DESC` (कुछ में `CDDT`, `CDPREV`, `INVALID` भी) |
| GTIN | `GTIN_DETAILS` | `AMPPS/AMPP/GTINDATA` |
| BNF/ATC | `BNF_DETAILS` | `VMPS/VMP`, `AMPS/AMP` |
| ऐतिहासिक कोड | `HISTORY` | `VTMS`, `VMPS`, `INGS`, `SUPPS`, `FORMS`, `ROUTES`, `UOMS` |
| VTM घटक | `VTM_INGREDIENTS` | `VTM_ING` |
| ट्रेड फ़ैमिली | `TRADE_FAMILY` | `TFS/TF`, `TFGS/TFG`, `TF_AMPS/TF_AMP` |

टैग की परिपाटी: `DT` = तिथि `CCYY-MM-DD`; `CD` = लुकअप से कोड; `NM` = नाम; `ID` = कुंजी। `INVALID`, `SUG_F` और `EMA` जैसे फ़्लैग या तो अनुपस्थित होते हैं या `1` होते हैं। मूल्य पेंस में पूर्णांक होते हैं।

विनिर्देश की विशेषताएँ:

- GTIN तालिका में समापन टैग `</GTINDATA>` है, पर आरंभिक टैग नहीं है। यह crate `GTINDATA` को `AMPP` के दोहराए जाने वाले चाइल्ड एलिमेंट के रूप में मॉडल करता है।
- `AP_INGREDIENT` (AMP सहायक पदार्थ) अब भरा नहीं जाता।
- `ENURSE_F` और `LTD_STAB` अब भरे नहीं जाते।

## उपलब्धता के अन्य माध्यम

- NHS England टर्मिनोलॉजी सर्वर (FHIR) में dm+d उपलब्ध है: https://digital.nhs.uk/services/terminology-server
- dm+d ब्राउज़र: https://services.nhsbsa.nhs.uk/dmd-browser/

## स्रोत

- https://www.nhsbsa.nhs.uk/pharmacies-gp-practices-and-appliance-contractors/nhs-dictionary-medicines-and-devices-dmd
- https://www.nhsbsa.nhs.uk/pharmacies-gp-practices-and-appliance-contractors/nhs-dictionary-medicines-and-devices-dmd/about-dmd
- https://www.nhsbsa.nhs.uk/pharmacies-gp-practices-and-appliance-contractors/nhs-dictionary-medicines-and-devices-dmd/release-dmd-files
- Technical Specification of Data Files, R2 v5.0, July 2026: https://www.nhsbsa.nhs.uk/sites/default/files/2026-07/Technical%20Specification%20of%20Data%20Files_R2%20v5.0_Jul_26.docx
- Data Model, R2 v5.0, July 2026: https://www.nhsbsa.nhs.uk/sites/default/files/2026-07/Data%20Model_R2_v5.0_Jul_26.docx
- Editorial Policy, R2 v5.0, July 2026: https://www.nhsbsa.nhs.uk/sites/default/files/2026-07/Editorial%20Policy_R2%20v5.0_Jul_26.docx

अनुवाद: [العربية](../../../ar-001/topics/ملاحظات-بحث-dmd/), [Cymraeg](../../../cy-001/topics/nodiadau-ymchwil-dmd/), [English](../../../en-001/topics/dmd-research-notes/), [हिन्दी](../../../hi-001/topics/dmd-शोध-टिप्पणियाँ/), [中文](../../../zh-001/topics/dmd-研究笔记/)
