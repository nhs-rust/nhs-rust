# nhs-cli

الأمر `nhs`: ابحث عن مؤسسات NHS برمز ODS، وأنشئ بيانات NHS وهمية، من سطر الأوامر.

متاح أيضًا باسم `nhs::cli`، مع الميزة `cli` في الحزمة `nhs`.

- الحزمة: https://crates.io/crates/nhs-cli
- التوثيق: https://docs.rs/nhs-cli

## التثبيت

```sh
brew install nhs-rust/tap/nhs   # Homebrew (macOS, Linux)
sudo apt install nhs            # apt (Debian, Ubuntu)
cargo install nhs-cli           # Cargo
podman run --rm ghcr.io/nhs-rust/nhs --help    # Podman (or docker)
```

على Debian وUbuntu ‏(`amd64` و`arm64`)، أضف مستودع `apt` الموقَّع (مفتاح OpenPGP ‏`82BF111F447042D14B08AF68D2724C1A0E3153FD`) وثبّت `nhs`:

```sh
sudo install -d -m 0755 /etc/apt/keyrings
curl -fsSL https://nhs-rust.github.io/apt/nhs.asc | sudo tee /etc/apt/keyrings/nhs.asc >/dev/null
echo "deb [arch=$(dpkg --print-architecture) signed-by=/etc/apt/keyrings/nhs.asc] https://nhs-rust.github.io/apt stable main" | sudo tee /etc/apt/sources.list.d/nhs.list >/dev/null
sudo apt update
sudo apt install nhs
```

ولتحديثه لاحقًا، شغّل `sudo apt update` ثم `sudo apt upgrade nhs`.

بدءًا من الإصدار 0.2.6 من `nhs-cli`، تُرفق بكل إصدار على GitHub أيضًا مثبِّتات `cargo-dist` للطرفية (`nhs-cli-installer.sh`) وPowerShell ‏(`nhs-cli-installer.ps1`).

صورة GHCR خاصة وتتطلب تسجيل الدخول بحساب لديه إذن قراءة الحزمة. يمكنك تشغيل `bin/container build` من نسخة المستودع واستخدام `nhs:latest` محليًا.

على Windows، نزّل ملف ZIP المناسب لحاسوبك من [أحدث إصدار](https://github.com/nhs-rust/nhs-rust/releases/latest) (`x86_64` لمعظم الأجهزة، و`aarch64` لأجهزة Arm)، ثم شغّل الملف `nhs.exe` الموجود بداخله. لا تزال حزمة winget في انتظار موافقة Microsoft، وينتظر مستودع Scoop ‏(`nhs-rust/scoop-bucket`) النشر الأولي، وبعدها سيثبّتها الأمر `winget install nhs` أو `scoop install nhs-rust/nhs` (بعد `scoop bucket add nhs-rust https://github.com/nhs-rust/scoop-bucket`). الأمر `choco install nhs` يعمل الآن، لكن Chocolatey يراجع كل إصدار: ففي 31 ديسمبر 2026 كان يقدّم الإصدار 0.2.6 الذي يحمل أسماء الأنواع القديمة الأقصر في `nhs fake`.

## البحث عن رموز ODS: ‏`nhs ods`

بدءًا من الإصدار 0.2.5 من `nhs-cli`، يقرأ `nhs ods` ملف `ets.csv` لمواقع صناديق NHS وملف `wlhbsite.csv` لمواقع مجالس الصحة المحلية في ويلز. لإنشاء الملفين استخدم `nhs fake nhs-england-trust-sites` أو `nhs fake nhs-wales-local-health-board-sites` أو `nhs fake all`.

ضع أيًّا من ملفات ODS المصدَّرة `epraccur.csv` و`edispensary.csv` و`etr.csv` و`wlhb.csv` و`ets.csv` و`wlhbsite.csv` و`eccg.csv` و`eauth.csv` و`epcn.csv` في مجلد واحد مع الإبقاء على أسمائها، ثم أعطِ الأمر رمزًا واحدًا أو أكثر. يتحقق الأمر من الحالة اليوم، أو في التاريخ المحدد بالخيار `--on`:

```sh
nhs ods --dir ods A81001 RJ1
nhs ods --dir ods --on 2020-03-31 A81001
```

يظهر كل رمز في سطر واحد، وتفصل بين الأعمدة علامات جدولة: الرمز، والحالة، وتاريخ الافتتاح، وتاريخ الإغلاق، والنوع، والاسم.

```text
ZZ0008	closed	2011-04-01	2019-03-31	GP practice	EXAMPLE ASHFIELD SURGERY 8
```

الحالة هي `open` (مفتوحة) أو `closed` (مغلقة) أو `unknown` (غير معروفة). وتشمل `closed` المؤسسات الخاملة أو المقترحة أو التي لم تُفتتح بعد. وتكون حالة الخروج 1 إذا كان أي رمز غير معروف.

## إنشاء بيانات وهمية: ‏`nhs fake`

تأتي البيانات من [nhs-fake](../nhs-بيانات-وهمية/). تستخدم الأنواع أسماءً وصفية طويلة بصيغة kebab-case: `nhs-england-gp-practices` (الافتراضي) و`nhs-england-and-wales-dispensaries` و`nhs-england-trusts` و`nhs-wales-local-health-boards` و`nhs-england-trust-sites` و`nhs-wales-local-health-board-sites` و`nhs-england-sub-icb-locations` و`nhs-england-regions` و`nhs-england-primary-care-networks` و`nhs-england-primary-care-network-memberships` و`nhs-england-prescribing-dataset` و`nhs-wales-prescribing-dataset` و`nhs-wales-prescribing-chemical-substances` و`nhs-wales-prescribing-addresses` و`nhs-wales-data-dictionary-organisations` و`nhs-wales-data-dictionary-specialties` و`nhs-wales-data-dictionary-administrative-categories` و`nhs-wales-data-dictionary-ethnic-groups` و`nhs-wales-data-dictionary-health-geographies` و`nhs-uk-dictionary-of-medicines-and-devices` و`nhs-numbers` و`all`:

```sh
nhs fake nhs-england-gp-practices -n 100 -o epraccur.csv
nhs fake nhs-wales-local-health-boards -n 10 -o wlhb.csv
nhs fake nhs-england-prescribing-dataset -n 1000 -o epd.csv
nhs fake nhs-uk-dictionary-of-medicines-and-devices -n 50 -o fake-dmd
nhs fake nhs-numbers -n 20 --seed 7
nhs fake all -n 100 -o fake-data
nhs ods --dir fake-data ZH001 ZB001
```

يتطلب `nhs fake nhs-uk-dictionary-of-medicines-and-devices` دواءً واحدًا على الأقل.

بدءًا من الإصدار 0.2.1، يُنشئ `nhs fake all` ستة أدوية على الأقل وسجلات ODS تكفي لجميع العيادات المحددة في `--practices`. يتحقق الأمر من شهر الوصفات قبل الكتابة. عند استخدام `--force`، لا يستبدل الأمر أي ملف عادي إلا بعد نجاح كتابة بديله. ويحتفظ الملف المستبدَل بأذوناته. ولا ينطبق `--count` على قوائم الرموز الثابتة الثلاث (المواد الكيميائية، والفئات الإدارية، والمجموعات العرقية)، فهي تُكتب كاملة.

يعطي كل تشغيل بيانات مختلفة. ويطبع الأمر البذرة التي اختارها على الخطأ القياسي (stderr)؛ ولتكرار ذلك التشغيل تمامًا، استخدم الخيارات نفسها وأضف `--seed` مع ذلك الرقم. ويكتب `nhs-uk-dictionary-of-medicines-and-devices` و`all` عدة ملفات، لذلك يحتاجان إلى مجلد. ولا تُستبدل الملفات الموجودة دون `--force`.

الترجمات: [العربية](../../../ar-001/topics/nhs-سطر-الأوامر/), [Cymraeg](../../../cy-001/topics/nhs-llinell-orchymyn/), [English](../../../en-001/topics/nhs-cli/), [हिन्दी](../../../hi-001/topics/nhs-कमांड-लाइन/), [中文](../../../zh-001/topics/nhs-命令行工具/)
