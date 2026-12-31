# nhs-ods

NHS **संगठन डेटा सेवा** (Organisation Data Service, ODS) के लिए ऑफ़लाइन खोज। प्रकाशित CSV निर्यात लोड करें, फिर किसी संगठन को उसके ODS कोड से खोजकर उसका नाम, प्रकार, और खुलने व बंद होने की तारीखें पाएँ।

`nhs::ods` के रूप में भी उपलब्ध।

- Crate: https://crates.io/crates/nhs-ods
- दस्तावेज़: https://docs.rs/nhs-ods

## UK की सार्वजनिक स्वास्थ्य सेवाएँ

UK की चार हस्तांतरित सार्वजनिक स्वास्थ्य सेवाएँ `HealthService` द्वारा दर्शाई जाती हैं:

- **NHS England** (`HealthService::NhsEngland`)
- **NHS Wales** (`HealthService::NhsWales`)
- **NHS Scotland** (`HealthService::NhsScotland`)
- **Health and Social Care in Northern Ireland** (`HealthService::HealthAndSocialCareNorthernIreland`; उत्तरी आयरलैंड की सार्वजनिक स्वास्थ्य सेवा का नाम *Health and Social Care in Northern Ireland* है, "NHS Northern Ireland" नहीं)

एक ही सेवा से जुड़े निर्यात प्रकारों के लिए `OrganisationKind::health_service`, इंग्लैंड और वेल्स के साझा CSV रिकॉर्ड को वर्गीकृत करने के लिए `Organisation::health_service`, और सेवा के अनुसार फ़िल्टर करने के लिए `Directory::by_health_service` का उपयोग करें। मौजूदा निर्यात वेल्स के रिकॉर्ड में राष्ट्रीय समूहन खाली छोड़ते हैं, इसलिए NHS Wales की पहचान GP प्रैक्टिस या फ़ार्मेसी को कमीशन करने वाले स्थानीय स्वास्थ्य बोर्ड (`7A*`) से, या ट्रस्ट कोड (`RQF`, `RT4` या `RYT`) से होती है; `Y54`–`Y63` का अर्थ NHS England है। किसी अन्य कोड वाले वेल्श ट्रस्ट केंद्र के लिए `TrustSite::health_service` का उपयोग करें, जो संचालक की जाँच करता है।

## समर्थित निर्यात

प्राथमिक देखभाल नेटवर्क (12 कॉलम) को छोड़कर सभी ODS मानक 27-कॉलम CSV प्रारूप का उपयोग करते हैं। इनमें हेडर पंक्ति नहीं होती और तारीखें `YYYYMMDD` रूप में होती हैं।

| निर्यात | फ़ाइल | रीडर |
|---|---|---|
| GP प्रैक्टिस | `epraccur.csv` | `read_gp_practices` |
| डिस्पेंसरी / फ़ार्मेसी | `edispensary.csv` | `read_dispensaries` |
| NHS ट्रस्ट | `etr.csv` | `read_nhs_trusts` |
| वेल्स के स्थानीय स्वास्थ्य बोर्ड | `wlhb.csv` | `read_local_health_boards` |
| Sub-ICB स्थान | `eccg.csv` | `read_sub_icb_locations` |
| NHS England क्षेत्र | `eauth.csv` | `read_nhs_england_regions` |
| प्राथमिक देखभाल नेटवर्क (PCN) | `epcn.csv` | `read_primary_care_networks` |
| NHS ट्रस्ट के केंद्र | `ets.csv` | `read_nhs_trust_sites` |
| वेल्स के स्थानीय स्वास्थ्य बोर्ड के केंद्र | `wlhbsite.csv` | `read_local_health_board_sites` |

केंद्रों का डेटा पढ़ने वाले फ़ंक्शन संस्करण 0.3.1 या बाद के संस्करण में उपलब्ध हैं। केंद्र चलाने वाले ट्रस्ट का ODS कोड `ets.csv` के कॉलम 15 से सहेजने के लिए `read_nhs_trust_sites_with_operators` का इस्तेमाल करें। वेल्स की रिपोर्ट में बोर्ड का कोड नहीं है। केंद्र के कोड के शुरुआती अक्षरों से संचालक की पहचान भरोसे से नहीं की जा सकती। `read_gp_practices_with_settings` हर प्रैक्टिस की प्रिस्क्राइबिंग सेटिंग प्रकाशित रूप में भी लौटाता है, ताकि `RO331` (PCC फ़ार्मेसी) जैसी बिना पुराने नंबर वाली भूमिका को खाली कॉलम से अलग पहचाना जा सके।

खाली इनपुट या सिर्फ़ खाली पंक्तियों के लिए `read_nhs_england_regions` खाली सूची देता है। अगर पंक्तियों में डेटा है लेकिन कोई क्षेत्र नहीं है, तो `Error::NoRegions` मिलता है।

`read_network_memberships` फ़ाइल `epcncorepartnerdetails.csv` से पढ़ता है कि कौन-सी GP प्रैक्टिस किस नेटवर्क में है। प्राथमिक देखभाल नेटवर्क के लिए संस्करण 0.2.0 या उसके बाद का चाहिए।

## ORD XML और भूमिका की तारीखें

संस्करण 0.3.1 से, `nhs-ods` का `ord` फ़ीचर चालू करें। पहले `_format=xml` से XML सहेजें। खोज परिणामों का एक पन्ना पढ़ने के लिए `ord::read_search_codes` और एक संगठन का विवरण पढ़ने के लिए `ord::read_organisation` का इस्तेमाल करें। दोनों ऑफ़लाइन काम करते हैं।

किसी तारीख पर वेल्स के स्थानीय स्वास्थ्य बोर्ड (`RO142`), वेल्स बोर्ड केंद्र (`RO148`), स्कॉटलैंड के स्वास्थ्य बोर्ड (`RO190`), स्कॉटलैंड की GP प्रैक्टिस (`RO227`) या एकीकृत देखभाल बोर्ड (`RO318`) की भूमिका जाँचने के लिए `nhs_ods::roles` के स्थिरांकों के साथ `has_operational_role_on` का इस्तेमाल करें। यह संगठन और भूमिका दोनों की संचालन अवधि जाँचता है। इसमें पहला और आखिरी दिन भी शामिल हैं। कानूनी तारीखें अलग से उपलब्ध हैं।

## FHIR R4 JSON

संस्करण 0.3.1 से, सहेजी गई JSON फ़ाइलें ऑफ़लाइन पढ़ने के लिए `nhs-ods` का `fhir` फ़ीचर चालू करें। खोज परिणामों का एक पन्ना और अगले पन्ने का लिंक पढ़ने के लिए `fhir::read_search` का उपयोग करें। किसी एक संगठन और उसकी भूमिकाओं के लिए `fhir::read_organisation` का उपयोग करें।

रीडर उन संगठनों को रखता है जिनके लिए `search.mode` का मान `match` है या मोड नहीं दिया गया है। यह `include` चिह्न वाले संबंधित संगठनों को छोड़ देता है।

इतिहास जानने के लिए संगठन और उसे दी गई हर भूमिका के CodeSystem `$lookup` उत्तर `fhir::read_history` को दें। समाप्त हो चुकी भूमिकाएँ भी शामिल करें। हर अनुरोध में `property=*` और एक ही `version` दें। छूटी हुई गौण भूमिकाओं का पता लगाने के लिए पूरे Organization संसाधन के साथ `History::check_against` का उपयोग करें।

## उपयोग

```rust
use nhs_ods::{Date, Directory, Lookup, read_gp_practices};

let mut ods = Directory::new();
ods.extend(read_gp_practices(std::fs::File::open("epraccur.csv")?)?);
match ods.lookup("A81001") {
    Lookup::Open(org) => println!("{} {:?}", org.name, org.open_date),
    Lookup::Closed(org) => println!("{} {:?}", org.name, org.close_date),
    Lookup::Unknown => println!("?"),
}
let on_date = ods.lookup_on("A81001", Date::constant(2020, 3, 31));
```

`lookup` कोड के आसपास की खाली जगह हटाता है और उसे बड़े अक्षरों में बदलता है। किसी संगठन को बंद माना जाता है अगर उसकी बंद होने की तारीख है, या (GP प्रैक्टिस के लिए) उसकी स्थिति बंद, निष्क्रिय या प्रस्तावित है। `lookup` को आज की तारीख़ पता नहीं होती, इसलिए वह भविष्य की बंद होने की तारीख़ को भी बंद मानता है। किसी तारीख़ की स्थिति जानने के लिए, आज की भी, `lookup_on(code, date)` का उपयोग करें, जो खुलने और बंद होने की तारीखों को शामिल करता है। जो स्ट्रिंग मान्य ODS कोड नहीं है, वह `Unknown` होती है। ODS निर्यात NHS England Digital द्वारा ओपन गवर्नमेंट लाइसेंस v3.0 के तहत प्रकाशित किए जाते हैं।

## परीक्षण

परीक्षण डेटा काल्पनिक है। पहला स्वीकृति परीक्षण एक GP प्रैक्टिस निर्यात लोड करता है, एक खुली और एक बंद प्रैक्टिस खोजता है, और दोनों को किसी अज्ञात कोड से अलग पहचानता है।

अनुवाद: [العربية](../../../ar-001/topics/nhs-خدمة-بيانات-المؤسسات/), [Cymraeg](../../../cy-001/topics/nhs-gwasanaeth-data-sefydliadau/), [English](../../../en-001/topics/nhs-ods/), [हिन्दी](../../../hi-001/topics/nhs-संगठन-डेटा-सेवा/), [中文](../../../zh-001/topics/nhs-机构数据服务/)
