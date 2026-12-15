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

`download` पहले `<name>.part` लिखता है और आकार तथा SHA-256 के रिलीज़ से मेल खाने के बाद ही उसका नाम बदलता है, इसलिए विफल डाउनलोड अंतिम नाम से कोई फ़ाइल नहीं छोड़ता। अगर जाँची हुई फ़ाइल पहले से मौजूद है, तो उसे दोबारा डाउनलोड नहीं किया जाता। डिफ़ॉल्ट `unzip` फ़ीचर सक्षम होने पर `download_and_unzip` और `nhs_trud::unzip` आर्काइव (शीर्ष स्तर की नेस्टेड `.zip` फ़ाइलों सहित) को अनज़िप करते हैं और पाथ ट्रैवर्सल तथा सिमलिंक को अस्वीकार करते हैं।

## उदाहरण

```sh
TRUD_API_KEY=... cargo run -p nhs-trud --example download_dmd -- downloads
```

## आइटम संख्याएँ

| स्थिरांक | आइटम | नाम |
|---|---|---|
| `DMD` | 24 | NHSBSA dm+d |
| `DMD_SUPPLEMENTARY` | 25 | NHSBSA dm+d पूरक |
| `DMD_TEST_FILES` | 272 | NHSBSA dm+d परीक्षण फ़ाइलें |
| `DMD_XML_TRANSFORMATION_TOOL` | 239 | dm+d XML रूपांतरण टूल |

## सुरक्षा

API कुंजी हर TRUD URL का हिस्सा होती है। यह crate `Debug` आउटपुट और त्रुटि संदेशों में उसे छिपा देता है।

## PGP हस्ताक्षर सत्यापन

रिलीज़ की चेकसम फ़ाइल पर अलग PGP हस्ताक्षर सत्यापित करने के लिए वैकल्पिक `pgp` Cargo फ़ीचर सक्षम करें (`verify_checksum_signature`, `verify_checksum_signature_with_key`, और `verify_pgp_signature`)। TRUD की सार्वजनिक कुंजी को अलग से पिन करने से उसी HTTP प्रतिक्रिया में मिले `publicKeyFileUrl` पर निर्भर नहीं रहना पड़ता।

अनुवाद: [العربية](../../../ar-001/topics/nhs-عميل-trud/), [Cymraeg](../../../cy-001/topics/nhs-cleient-trud/), [English](../../../en-001/topics/nhs-trud/), [हिन्दी](../../../hi-001/topics/nhs-trud-डाउनलोड-क्लाइंट/), [中文](../../../zh-001/topics/nhs-trud-下载客户端/)
