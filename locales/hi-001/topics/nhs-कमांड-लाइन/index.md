# nhs-cli

`nhs` कमांड: कमांड लाइन से ODS कोड द्वारा NHS संगठन खोजें और काल्पनिक NHS डेटा बनाएँ।

`nhs` crate के `cli` फ़ीचर के साथ `nhs::cli` के रूप में भी उपलब्ध।

- Crate: https://crates.io/crates/nhs-cli
- दस्तावेज़: https://docs.rs/nhs-cli

## इंस्टॉल करना

```sh
brew install nhs-rust/tap/nhs   # Homebrew (macOS, Linux)
sudo apt install nhs            # apt (Debian, Ubuntu)
cargo install nhs-cli           # Cargo
podman run --rm ghcr.io/nhs-rust/nhs --help    # Podman (or docker)
```

Debian और Ubuntu (`amd64` और `arm64`) पर, हस्ताक्षरित `apt` रिपॉज़िटरी (OpenPGP कुंजी `82BF111F447042D14B08AF68D2724C1A0E3153FD`) जोड़ें और `nhs` इंस्टॉल करें:

```sh
sudo install -d -m 0755 /etc/apt/keyrings
curl -fsSL https://nhs-rust.github.io/apt/nhs.asc | sudo tee /etc/apt/keyrings/nhs.asc >/dev/null
echo "deb [arch=$(dpkg --print-architecture) signed-by=/etc/apt/keyrings/nhs.asc] https://nhs-rust.github.io/apt stable main" | sudo tee /etc/apt/sources.list.d/nhs.list >/dev/null
sudo apt update
sudo apt install nhs
```

बाद में अपडेट करने के लिए `sudo apt update` और फिर `sudo apt upgrade nhs` चलाएँ।

`nhs-cli` 0.2.6 से, प्रत्येक GitHub रिलीज़ के साथ `cargo-dist` के shell (`nhs-cli-installer.sh`) और PowerShell (`nhs-cli-installer.ps1`) इंस्टॉलर भी संलग्न हैं।

GHCR इमेज निजी है। लॉग इन करने के लिए ऐसे खाते की ज़रूरत है जिसे पैकेज पढ़ने की अनुमति हो। रिपॉज़िटरी की स्थानीय कॉपी में `bin/container build` चलाकर `nhs:latest` इस्तेमाल कर सकते हैं।

Windows पर, [नवीनतम रिलीज़](https://github.com/nhs-rust/nhs-rust/releases/latest) से अपने कंप्यूटर के लिए ZIP फ़ाइल डाउनलोड करें (ज़्यादातर के लिए `x86_64`, Arm के लिए `aarch64`) और उसके अंदर की `nhs.exe` चलाएँ। winget पैकेज को अभी Microsoft की मंज़ूरी का इंतज़ार है, और Scoop बकेट (`nhs-rust/scoop-bucket`) को पहले प्रकाशन का इंतज़ार है। इसके बाद `winget install nhs`, या `scoop install nhs-rust/nhs` (पहले `scoop bucket add nhs-rust https://github.com/nhs-rust/scoop-bucket` चलाकर) से इंस्टॉल किया जा सकेगा। `choco install nhs` अभी काम करता है, लेकिन Chocolatey हर रिलीज़ की जाँच करता है: 31 दिसंबर 2026 को वह 0.2.6 दे रहा था, जिसमें `nhs fake` के पुराने, छोटे प्रकार-नाम हैं।

## ODS कोड खोजना: `nhs ods`

`nhs-cli` 0.2.5 से `nhs ods` दो और फ़ाइलें पढ़ता है। `ets.csv` में NHS ट्रस्ट के केंद्र और `wlhbsite.csv` में वेल्स के स्थानीय स्वास्थ्य बोर्ड के केंद्र हैं। इन्हें बनाने के लिए `nhs fake nhs-england-trust-sites`, `nhs fake nhs-wales-local-health-board-sites` या `nhs fake all` का इस्तेमाल करें।

ODS निर्यात `epraccur.csv`, `edispensary.csv`, `etr.csv`, `wlhb.csv`, `ets.csv`, `wlhbsite.csv`, `eccg.csv`, `eauth.csv` और `epcn.csv` में से कोई भी फ़ाइलें एक डायरेक्टरी में रखें और उनके नाम न बदलें। फिर कमांड को एक या अधिक कोड दें। यह आज की स्थिति बताता है, या `--on` से दी गई तारीख़ की:

```sh
nhs ods --dir ods A81001 RJ1
nhs ods --dir ods --on 2020-03-31 A81001
```

हर कोड के लिए एक पंक्ति मिलती है, जिसके कॉलम टैब से अलग होते हैं: कोड, स्थिति, खुलने की तारीख़, बंद होने की तारीख़, प्रकार और नाम।

```text
ZZ0008	closed	2011-04-01	2019-03-31	GP practice	EXAMPLE ASHFIELD SURGERY 8
```

स्थिति `open` (खुला), `closed` (बंद) या `unknown` (अज्ञात) होती है। `closed` में वे संगठन भी आते हैं जो निष्क्रिय या प्रस्तावित हैं, या अभी खुले नहीं हैं। अगर कोई भी कोड अज्ञात हो, तो एग्ज़िट स्टेटस 1 होता है।

## काल्पनिक डेटा बनाना: `nhs fake`

यह डेटा [nhs-fake](../nhs-काल्पनिक-डेटा/) बनाता है। इसके प्रकार लंबे वर्णनात्मक kebab-case नामों का उपयोग करते हैं: `nhs-england-gp-practices` (डिफ़ॉल्ट), `nhs-england-and-wales-dispensaries`, `nhs-england-trusts`, `nhs-wales-local-health-boards`, `nhs-england-trust-sites`, `nhs-wales-local-health-board-sites`, `nhs-england-sub-icb-locations`, `nhs-england-regions`, `nhs-england-primary-care-networks`, `nhs-england-primary-care-network-memberships`, `nhs-england-prescribing-dataset`, `nhs-wales-prescribing-dataset`, `nhs-wales-prescribing-chemical-substances`, `nhs-wales-prescribing-addresses`, `nhs-wales-data-dictionary-organisations`, `nhs-wales-data-dictionary-specialties`, `nhs-wales-data-dictionary-administrative-categories`, `nhs-wales-data-dictionary-ethnic-groups`, `nhs-wales-data-dictionary-health-geographies`, `nhs-uk-dictionary-of-medicines-and-devices`, `nhs-numbers` और `all`:

```sh
nhs fake nhs-england-gp-practices -n 100 -o epraccur.csv
nhs fake nhs-wales-local-health-boards -n 10 -o wlhb.csv
nhs fake nhs-england-prescribing-dataset -n 1000 -o epd.csv
nhs fake nhs-uk-dictionary-of-medicines-and-devices -n 50 -o fake-dmd
nhs fake nhs-numbers -n 20 --seed 7
nhs fake all -n 100 -o fake-data
nhs ods --dir fake-data ZH001 ZB001
```

`nhs fake nhs-uk-dictionary-of-medicines-and-devices` के लिए कम से कम एक दवा ज़रूरी है।

संस्करण 0.2.1 से `nhs fake all` कम से कम छह दवाएँ और `--practices` में बताई गई सभी प्रैक्टिस के लिए पर्याप्त ODS रिकॉर्ड बनाता है। कमांड लिखने से पहले प्रिस्क्रिप्शन का महीना जाँचती है। `--force` के साथ हर सामान्य फ़ाइल को उसकी नई प्रति सफलतापूर्वक लिखने के बाद ही बदला जाता है। बदली गई फ़ाइल की अनुमतियाँ बनी रहती हैं। `--count` तीन तय कोड सूचियों (रासायनिक पदार्थ, प्रशासनिक श्रेणियाँ और जातीय समूह) पर लागू नहीं होता; वे पूरी लिखी जाती हैं।

हर बार चलाने पर अलग डेटा मिलता है। कमांड अपना चुना हुआ seed standard error पर दिखाता है; उसी रन को हूबहू दोहराने के लिए वही विकल्प दें और उस संख्या के साथ `--seed` जोड़ें। `nhs-uk-dictionary-of-medicines-and-devices` और `all` कई फ़ाइलें लिखते हैं, इसलिए उन्हें एक डायरेक्टरी चाहिए। `--force` के बिना मौजूदा फ़ाइलें बदली नहीं जातीं।

अनुवाद: [العربية](../../../ar-001/topics/nhs-سطر-الأوامر/), [Cymraeg](../../../cy-001/topics/nhs-llinell-orchymyn/), [English](../../../en-001/topics/nhs-cli/), [हिन्दी](../../../hi-001/topics/nhs-कमांड-लाइन/), [中文](../../../zh-001/topics/nhs-命令行工具/)
