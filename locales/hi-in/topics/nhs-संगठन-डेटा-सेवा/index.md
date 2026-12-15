# nhs-ods

NHS **संगठन डेटा सेवा** (Organisation Data Service, ODS) के लिए ऑफ़लाइन खोज। प्रकाशित CSV निर्यात लोड करें, फिर किसी संगठन को उसके ODS कोड से खोजकर उसका नाम, प्रकार, और खुलने व बंद होने की तारीखें पाएँ।

`nhs::ods` के रूप में भी उपलब्ध।

- Crate: https://crates.io/crates/nhs-ods
- दस्तावेज़: https://docs.rs/nhs-ods

## समर्थित निर्यात

सभी ODS मानक 27-कॉलम CSV प्रारूप का उपयोग करते हैं, जिसमें हेडर पंक्ति नहीं होती और तारीखें `YYYYMMDD` रूप में होती हैं।

| निर्यात | फ़ाइल | रीडर |
|---|---|---|
| GP प्रैक्टिस | `epraccur.csv` | `read_gp_practices` |
| NHS ट्रस्ट | `etr.csv` | `read_nhs_trusts` |
| वेल्स के स्थानीय स्वास्थ्य बोर्ड | `wlhb.csv` | `read_local_health_boards` |

## उपयोग

```rust
use nhs_ods::{Directory, Lookup, read_gp_practices};

let mut ods = Directory::new();
ods.extend(read_gp_practices(std::fs::File::open("epraccur.csv")?)?);
match ods.lookup("A81001") {
    Lookup::Open(org) => println!("{} {:?}", org.name, org.open_date),
    Lookup::Closed(org) => println!("{} {:?}", org.name, org.close_date),
    Lookup::Unknown => println!("?"),
}
```

`lookup` कोड के आसपास की खाली जगह हटाता है और उसे बड़े अक्षरों में बदलता है। किसी संगठन को बंद माना जाता है अगर उसकी बंद होने की तारीख है, या (GP प्रैक्टिस के लिए) स्थिति कोड `C` है। जो स्ट्रिंग मान्य ODS कोड नहीं है, वह `Unknown` होती है।

## परीक्षण

परीक्षण डेटा काल्पनिक है। पहला स्वीकृति परीक्षण एक GP प्रैक्टिस निर्यात लोड करता है, एक खुली और एक बंद प्रैक्टिस खोजता है, और दोनों को किसी अज्ञात कोड से अलग पहचानता है।

अनुवाद: [العربية](../../../ar-001/topics/nhs-خدمة-بيانات-المؤسسات/), [Cymraeg](../../../cy-001/topics/nhs-gwasanaeth-data-sefydliadau/), [English](../../../en-001/topics/nhs-ods/), [हिन्दी](../../../hi-001/topics/nhs-संगठन-डेटा-सेवा/), [中文](../../../zh-001/topics/nhs-机构数据服务/)
