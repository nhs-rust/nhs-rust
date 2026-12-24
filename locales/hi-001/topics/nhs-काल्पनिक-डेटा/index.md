# nhs-fake

परीक्षण, डेमो और बेंचमार्क के लिए काल्पनिक NHS डेटा: ODS निर्यात, dm+d रिलीज़, इंग्लैंड प्रिस्क्रिप्शन डेटासेट की पंक्तियाँ और NHS नंबर। सब कुछ काल्पनिक है: इसमें कोई असली संगठन, मरीज़, दवा या क़ीमत नहीं है।

`nhs` crate के `fake` फ़ीचर के साथ `nhs::fake` के रूप में, और कमांड लाइन पर [`nhs fake`](../nhs-कमांड-लाइन/) के रूप में भी उपलब्ध।

- Crate: https://crates.io/crates/nhs-fake
- दस्तावेज़: https://docs.rs/nhs-fake

## उपयोग

```rust
use nhs_fake::{DmdFile, Fake, OrganisationKind};

let fake = Fake::new(42);
fake.write_ods(OrganisationKind::GpPractice, 100, std::fs::File::create("epraccur.csv")?)?;
fake.write_epd(2026, 9, 100, 1_000, std::fs::File::create("epd.csv")?)?;
for file in DmdFile::ALL {
    fake.write_dmd(*file, 10, std::fs::File::create(file.file_name())?)?;
}
let numbers: Vec<String> = fake.nhs_numbers().take(10).collect();
```

एक ही seed से हमेशा एक ही डेटा मिलता है, और इसके हिस्से आपस में जुड़ते हैं। प्रिस्क्रिप्शन पंक्तियों की प्रैक्टिस उसी seed से बने प्रैक्टिस निर्यात में होती हैं। उनकी दवाएँ dm+d रिलीज़ की पहली छह दवाएँ हैं, इसलिए दोनों को जोड़ने के लिए कम से कम छह दवाएँ लिखें। हर आठवाँ संगठन बंद होता है।

`write_dmd` के लिए संस्करण 0.1.1 या उसके बाद का, और `write_network_memberships` तथा `write_trud_releases` के लिए 0.2.0 या उसके बाद का चाहिए। `write_trud_releases` रिलीज़ की सूची उसी रूप में लिखता है जिसमें TRUD API देता है, ताकि `nhs-trud` का उपयोग करने वाले कोड को आपके अपने सर्वर के साथ जाँचा जा सके।

## काल्पनिक डेटा की पहचान

| फ़ील्ड | मान |
|---|---|
| संगठन कोड | `ZZ`, `ZT`, `ZW`, `ZS`, `ZR` या `ZP` से शुरू |
| संगठन का नाम | `EXAMPLE` से शुरू |
| पोस्टकोड | `ZZ99` से शुरू |
| टेलीफ़ोन | `01632 960000` से `960999`, जिन्हें Ofcom ने नाटकों और फ़िल्मों के लिए आरक्षित रखा है |
| NHS नंबर | `999` से शुरू, जो मरीज़ों को नहीं दिए जाते; जाँच अंक मान्य |
| BNF और SNOMED CT कोड | प्लेसहोल्डर, जो किसी उत्पाद की पहचान नहीं करते |
| बारकोड (GTIN) | `952` से शुरू, जिसे GS1 उदाहरणों के लिए रखता है; जाँच अंक मान्य |

अनुवाद: [العربية](../../../ar-001/topics/nhs-بيانات-وهمية/), [Cymraeg](../../../cy-001/topics/nhs-data-ffug/), [English](../../../en-001/topics/nhs-fake/), [हिन्दी](../../../hi-001/topics/nhs-काल्पनिक-डेटा/), [中文](../../../zh-001/topics/nhs-虚构数据/)
