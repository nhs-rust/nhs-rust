# nhs-trud

NHS **TRUD** (Technology Reference Update Distribution) API के लिए एक छोटा Rust क्लाइंट। सब्सक्राइबर की API कुंजी और आइटम संख्या देने पर यह आइटम की रिलीज़ की सूची देता है, कोई रिलीज़ डाउनलोड करता है, और उसके SHA-256 चेकसम की जाँच करता है।

TRUD NHS शब्दावलियाँ वितरित करता है, जैसे dm+d, SNOMED CT UK संस्करण और NHS वर्गीकरण। यह crate [nhs-dmd](../nhs-औषधि-और-उपकरण-शब्दकोश/) का साथी है: साप्ताहिक dm+d आर्काइव यहाँ से लें, फिर उसे वहाँ पार्स करें।

- Crate: https://crates.io/crates/nhs-trud
- दस्तावेज़: https://docs.rs/nhs-trud

## आपको चाहिए

- एक TRUD खाता: https://isd.digital.nhs.uk/trud/
- हर उस आइटम की सदस्यता जिसे आप चाहते हैं (उसके लाइसेंस को स्वीकार करके)
- आपकी API कुंजी, जो TRUD के "Your account" पृष्ठ पर दिखती है

## उपयोग

```rust
use nhs_trud::{Client, items};

let client = Client::new(std::env::var("TRUD_API_KEY")?);
let latest = client.latest_release(items::DMD)?;
let dir = client.download_and_unzip(&latest, "downloads")?;
```

क्लाइंट रिलीज़ की सूची तभी स्वीकार करता है जब HTTP स्थिति और `httpStatus` दोनों 2xx श्रेणी में हों। उत्तर में `releases` ऐरे होना ज़रूरी है। खाली ऐरे का मतलब है कि कोई रिलीज़ उपलब्ध नहीं है।

`download` पहले एक अस्थायी `.part` फ़ाइल लिखता है और आकार तथा SHA-256 के रिलीज़ से मेल खाने के बाद ही उसका नाम बदलता है, इसलिए विफल डाउनलोड अंतिम नाम से कोई फ़ाइल नहीं छोड़ता। अगर जाँची हुई फ़ाइल पहले से मौजूद है, तो उसे दोबारा डाउनलोड नहीं किया जाता। डिफ़ॉल्ट `unzip` फ़ीचर सक्षम होने पर `download_and_unzip` और `nhs_trud::unzip` आर्काइव (शीर्ष स्तर की नेस्टेड `.zip` फ़ाइलों सहित) को अनज़िप करते हैं और पाथ ट्रैवर्सल तथा सिमलिंक को अस्वीकार करते हैं।

रुके हुए कनेक्शन का समय समाप्त हो जाता है, रिलीज़ में बताए गए आकार से आगे बढ़ने पर डाउनलोड रुक जाता है, और अनज़िप करना 32 GiB पर रुक जाता है। इन सीमाओं को `Client::with_limits` से बदलें। कुल समय की कोई सीमा नहीं है, क्योंकि आर्काइव बड़े होते हैं।

## उदाहरण

```sh
TRUD_API_KEY=... cargo run -p nhs-trud --example download_dmd -- downloads
```

विकास संस्करण में `--parse` डाउनलोड की गई रिलीज़ को `nhs-dmd` से जाँचता है और रिकॉर्ड की संख्या दिखाता है। आर्काइव सहेजा रहता है और अस्थायी फ़ाइलें हटा दी जाती हैं। पहले कमांड के लिए `TRUD_API_KEY` एनवायरनमेंट वेरिएबल सेट करें। दूसरा कमांड पहले से निकाली गई फ़ाइलों की डायरेक्टरी ऑफ़लाइन पढ़ता है। इसमें कुंजी की ज़रूरत नहीं होती और आर्काइव की जाँच नहीं होती।

```sh
cargo run --release -p nhs-trud --features pgp --example download_dmd -- --parse downloads
cargo run --release -p nhs-trud --example download_dmd -- --parse-only path/to/extracted
```

## आइटम संख्याएँ

| स्थिरांक | आइटम | नाम |
|---|---|---|
| `DMD` | 24 | NHSBSA dm+d |
| `DMD_SUPPLEMENTARY` | 25 | NHSBSA dm+d पूरक |
| `DMD_TEST_FILES` | 272 | NHSBSA dm+d परीक्षण फ़ाइलें |
| `DMD_XML_TRANSFORMATION_TOOL` | 239 | dm+d XML रूपांतरण टूल |

संस्करण 0.3.1 से फ़ाइलें निकालते समय कुल मिलाकर अधिकतम `Limits::max_extracted_bytes` बाइट लिखे जाते हैं। इसमें अंदर की ZIP फ़ाइलों की सामग्री भी शामिल है।

## सुरक्षा

API कुंजी हर TRUD URL का हिस्सा होती है। यह crate `Debug` आउटपुट और त्रुटि संदेशों में उसे छिपा देता है।

## PGP हस्ताक्षर सत्यापन

डाउनलोड किए गए आर्काइव को TRUD के PGP हस्ताक्षर से जाँचने के लिए वैकल्पिक `pgp` Cargo फ़ीचर सक्षम करें। `verify_archive_signature_with_key` आपकी दी हुई सार्वजनिक कुंजी से चेकसम फ़ाइल के हस्ताक्षर की जाँच करता है, फिर आर्काइव का मिलान उस फ़ाइल से करता है। `verify_archive_signature` TRUD से मिली कुंजी का उपयोग करता है, इसलिए अगर TRUD की प्रतिक्रिया ही जाली हो, तो यह कोई सुरक्षा नहीं देता। `verify_checksum_signature`, `verify_checksum_signature_with_key` और `verify_pgp_signature` केवल हस्ताक्षर की जाँच करते हैं, आर्काइव की नहीं। हस्ताक्षरित फ़ाइल में आम तौर पर MD5 या SHA-1 हैश होते हैं, जो SHA-256 से कमज़ोर हैं, इसलिए यह जाँच `download` की जाँच के अतिरिक्त है, उसकी जगह नहीं लेती।

अनुवाद: [العربية](../../../ar-001/topics/nhs-عميل-trud/), [Cymraeg](../../../cy-001/topics/nhs-cleient-trud/), [English](../../../en-001/topics/nhs-trud/), [हिन्दी](../../../hi-001/topics/nhs-trud-डाउनलोड-क्लाइंट/), [中文](../../../zh-001/topics/nhs-trud-下载客户端/)
