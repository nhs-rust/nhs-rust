# nhs-ods

NHS **संगठन डेटा सेवा** (Organisation Data Service, ODS) के लिए ऑफ़लाइन खोज। प्रकाशित CSV निर्यात लोड करें, फिर किसी संगठन को उसके ODS कोड से खोजकर उसका नाम, प्रकार, और खुलने व बंद होने की तारीखें पाएँ।

`nhs::ods` के रूप में भी उपलब्ध।

- Crate: https://crates.io/crates/nhs-ods
- दस्तावेज़: https://docs.rs/nhs-ods

## समर्थित निर्यात

प्राथमिक देखभाल नेटवर्क (12 कॉलम) को छोड़कर सभी ODS मानक 27-कॉलम CSV प्रारूप का उपयोग करते हैं। इनमें हेडर पंक्ति नहीं होती और तारीखें `YYYYMMDD` रूप में होती हैं।

| निर्यात | फ़ाइल | रीडर |
|---|---|---|
| GP प्रैक्टिस | `epraccur.csv` | `read_gp_practices` |
| NHS ट्रस्ट | `etr.csv` | `read_nhs_trusts` |
| वेल्स के स्थानीय स्वास्थ्य बोर्ड | `wlhb.csv` | `read_local_health_boards` |
| Sub-ICB स्थान | `eccg.csv` | `read_sub_icb_locations` |
| NHS England क्षेत्र | `eauth.csv` | `read_nhs_england_regions` |
| प्राथमिक देखभाल नेटवर्क (PCN) | `epcn.csv` | `read_primary_care_networks` |

खाली इनपुट या सिर्फ़ खाली पंक्तियों के लिए `read_nhs_england_regions` खाली सूची देता है। अगर पंक्तियों में डेटा है लेकिन कोई क्षेत्र नहीं है, तो `Error::NoRegions` मिलता है।

`read_network_memberships` फ़ाइल `epcncorepartnerdetails.csv` से पढ़ता है कि कौन-सी GP प्रैक्टिस किस नेटवर्क में है। प्राथमिक देखभाल नेटवर्क के लिए संस्करण 0.2.0 या उसके बाद का चाहिए।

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
