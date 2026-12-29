# nhs-epd

NHSBSA के **इंग्लैंड प्रिस्क्रिप्शन डेटासेट** (English Prescribing Dataset, EPD) के लिए एक स्ट्रीमिंग Rust रीडर। इसमें इंग्लैंड में NHS प्राथमिक देखभाल प्रिस्क्राइबरों द्वारा लिखा गया और समुदाय में वितरित हर प्रिस्क्रिप्शन आइटम है, जो महीने, प्रैक्टिस और प्रस्तुति के अनुसार एकत्रित है।

हर मासिक फ़ाइल लगभग 1.7 करोड़ पंक्तियों और 7 GB की CSV है। `Reader` एक समय में एक ही पंक्ति रखता है, इसलिए मेमोरी का उपयोग फ़ाइल के साथ नहीं बढ़ता; लागतें सटीक `Decimal` हैं। `Row` और `YearMonth` `serde::Serialize` तथा `serde::Deserialize` लागू करते हैं, और `YearMonth::first_day`, `YearMonth::last_day` तथा `YearMonth::contains` `Date` (`jiff::civil::Date`) में व उससे रूपांतरण करते हैं।

- Crate: https://crates.io/crates/nhs-epd
- दस्तावेज़: https://docs.rs/nhs-epd

## डेटासेट

- SNOMED कोड सहित EPD (जुलाई 2025 से): https://opendata.nhsbsa.net/dataset/english-prescribing-dataset-epd-with-snomed-code
- सेवानिवृत्त EPD (जनवरी 2014 से जून 2025): https://opendata.nhsbsa.net/dataset/english-prescribing-data-epd
- लाइसेंस: Open Government Licence v3.0। डेटा का पुन: उपयोग करने पर यह कथन शामिल करें: "NHSBSA Copyright 2021-2026"।

## फ़ील्ड

हर `Row` में रिपोर्टिंग महीना, प्रैक्टिस कोड, BNF रासायनिक पदार्थ और प्रस्तुति कोड, SNOMED CT कोड (एक dm+d उत्पाद, [nhs-dmd](../nhs-औषधि-और-उपकरण-शब्दकोश/) के लिए), आइटम संख्या, मात्रा, कुल मात्रा, ADQ उपयोग, शुद्ध घटक लागत (NIC), वास्तविक लागत, और "प्रिस्क्राइबर अज्ञात" ध्वज होता है। `practice_ods_code()` [nhs-ods](../nhs-संगठन-डेटा-सेवा/) के लिए ODS कोड देता है।

कॉलम हेडर के नाम से खोजे जाते हैं, इसलिए वर्तमान और सेवानिवृत्त दोनों प्रारूप काम करते हैं।

इन स्थितियों में पंक्ति संख्या के साथ त्रुटि मिलती है: कम या ज़्यादा कॉलम वाली पंक्ति, खाली प्रैक्टिस कोड या प्रेज़ेंटेशन कोड, और ऐसा `UNIDENTIFIED` मान जो न `Y` हो, न `N`, न खाली।

## उपयोग

```rust
use nhs_epd::{Decimal, Reader};

let mut nic = Decimal::ZERO;
for row in Reader::from_path("epd_snomed_202609.csv")? {
    let value = row?.nic;
    let scale = nic.scale().max(value.scale());
    nic = nic.checked_add(value).filter(|sum| sum.scale() >= scale)
        .ok_or("NIC total outside exact decimal range")?;
}
```

## उदाहरण: प्रैक्टिस के अनुसार शुद्ध घटक लागत

```sh
cargo run --release -p nhs-epd --example nic_by_practice -- epd_snomed_202609.csv > nic.csv
```

संस्करण 0.1.1 से रीडर पहचाने गए कॉलम की पुनरावृत्ति और दशमलव संख्याओं में अंडरस्कोर को अस्वीकार करता है। `nic_by_practice` हर फ़ाइल में केवल एक महीने का डेटा स्वीकार करता है।

`BNF_CODE` वाली फ़ाइलों में `BNF_CHEMICAL_SUBSTANCE` में कोड होता है। `BNF_PRESENTATION_CODE` वाली फ़ाइलों में इसमें विवरण होता है। विकास संस्करण दोनों में से किसी भी फ़ील्ड के दोहराए गए कॉलम और `2e-+1` जैसे गलत घातांक वाले मान अस्वीकार करता है।

अगर अधिक दशमलव अंकों वाले इनपुट की सटीकता (0–28 दशमलव स्थान) पर लागत के योग को 96 बिट से ज़्यादा चाहिए या गिनती `u64` की सीमा पार करती है, तो दोनों रिपोर्ट CSV लिखने से पहले रुक जाती हैं। स्ट्रीमिंग बेंचमार्क 16,384 कृत्रिम पंक्तियों के योग जाँचता है।

## प्रैक्टिस की स्थिति और उत्पाद के अनुसार लागत

```sh
cargo run --release -p nhs-epd --example cost_by_product -- epd.csv epraccur.csv dmd/ > costs.csv
```

dm+d की अनज़िप की हुई रिलीज़ का उपयोग करें। रिपोर्ट महीने, दी गई ODS फ़ाइल में प्रैक्टिस की स्थिति (`row.year_month.last_day()` और `Directory::lookup_on` से माह-सापेक्ष जाँच) और उत्पाद (`nhs_dmd::Index::resolve_concept` से VMP, AMP व ऐतिहासिक SNOMED CT कोड सहित) के अनुसार NIC और वास्तविक लागत का योग देती है। जिन पंक्तियों का मिलान नहीं होता उन्हें `unknown` के रूप में रखा जाता है। SNOMED कोड न होने पर BNF प्रेज़ेंटेशन कोड का उपयोग होता है।

अनुवाद: [العربية](../../../ar-001/topics/nhs-مجموعة-بيانات-الوصفات-في-إنجلترا/), [Cymraeg](../../../cy-001/topics/nhs-set-ddata-rhagnodi-lloegr/), [English](../../../en-001/topics/nhs-epd/), [हिन्दी](../../../hi-001/topics/nhs-इंग्लैंड-प्रिस्क्रिप्शन-डेटासेट/), [中文](../../../zh-001/topics/nhs-英格兰处方数据集/)
