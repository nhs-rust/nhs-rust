# nhs-epd

قارئ متدفق بلغة Rust لـ **مجموعة بيانات الوصفات الطبية في إنجلترا** الصادرة عن NHSBSA ‏(English Prescribing Dataset، EPD): كل بند وصفة كتبه واصفو الرعاية الأولية في NHS بإنجلترا وصُرف في المجتمع، مجمّعًا حسب الشهر والعيادة والمستحضر.

كل ملف شهري هو ملف CSV يضم نحو 17 مليون صف بحجم 7 GB. يحتفظ `Reader` بصف واحد في كل مرة، لذلك لا يزداد استهلاك الذاكرة مع حجم الملف، والتكاليف قيم `Decimal` دقيقة. ويدعم `Row` و`YearMonth` التسلسل عبر `serde::Serialize` و`serde::Deserialize`، كما تحوّل الدوال `YearMonth::first_day` و`YearMonth::last_day` و`YearMonth::contains` بين شهر التقرير و`Date` ‏(`jiff::civil::Date`).

- الحزمة: https://crates.io/crates/nhs-epd
- التوثيق: https://docs.rs/nhs-epd

## مجموعة البيانات

- EPD مع رمز SNOMED (من يوليو 2025): https://opendata.nhsbsa.net/dataset/english-prescribing-dataset-epd-with-snomed-code
- EPD المتقاعدة (من يناير 2014 إلى يونيو 2025): https://opendata.nhsbsa.net/dataset/english-prescribing-data-epd
- الترخيص: Open Government Licence v3.0. إذا أعدت استخدام البيانات، فأدرج العبارة "NHSBSA Copyright 2021-2026".

## الحقول

يحتوي كل `Row` على شهر التقرير، ورمز العيادة، ورمزي المادة الكيميائية والمستحضر في BNF، ورمز SNOMED CT (منتج في dm+d، لاستخدامه مع [nhs-dmd](../nhs-قاموس-الأدوية-والأجهزة/))، وعدد البنود، والكمية، والكمية الإجمالية، واستخدام ADQ، وصافي تكلفة المكونات (NIC)، والتكلفة الفعلية، وعلامة تدل على تعذّر تحديد الواصف. وتعيد `practice_ods_code()` رمز ODS لاستخدامه مع [nhs-ods](../nhs-خدمة-بيانات-المؤسسات/).

يُعثر على الأعمدة بأسماء العناوين، لذلك يعمل التنسيقان الحالي والمتقاعد كلاهما.

تُعدّ الحالات الآتية أخطاءً يُذكر فيها رقم السطر: صف عدد أعمدته أقل أو أكثر من المطلوب، ورمز عيادة أو رمز مستحضر فارغ، وقيمة `UNIDENTIFIED` ليست `Y` ولا `N` ولا فارغة.

## الاستخدام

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

## مثال: صافي تكلفة المكونات حسب العيادة

```sh
cargo run --release -p nhs-epd --example nic_by_practice -- epd_snomed_202609.csv > nic.csv
```

بدءًا من الإصدار 0.1.1، يرفض القارئ تكرار الأعمدة المعروفة ووجود شرطة سفلية في الأعداد العشرية. يقبل `nic_by_practice` بيانات شهر واحد فقط في كل ملف.

في الملفات التي تحتوي على `BNF_CODE`، يضمّ العمود `BNF_CHEMICAL_SUBSTANCE` رمزًا. وفي الملفات التي تحتوي على `BNF_PRESENTATION_CODE`، يضمّ وصفًا. ترفض نسخة التطوير تكرار أعمدة أيّ من الحقلين والأعداد التي تحتوي على أسّ بصيغة غير صحيحة مثل `2e-+1`.

يتوقف التقريران قبل كتابة CSV إذا تجاوز مقدار مجموع التكاليف 96 بت عند أدق مقياس للمدخلات (0–28 منزلة عشرية) أو تجاوز العد حد `u64`. يتحقق اختبار أداء القراءة المتدفقة من مجاميع 16,384 صفًا اصطناعيًا.

## التكاليف حسب حالة العيادة والمنتج

```sh
cargo run --release -p nhs-epd --example cost_by_product -- epd.csv epraccur.csv dmd/ > costs.csv
```

استخدم إصدار dm+d بعد فك ضغطه. يجمع التقرير صافي تكلفة المكونات (NIC) والتكلفة الفعلية حسب الشهر وحالة العيادة في ملف ODS المقدَّم (بالتحقق في تاريخ `row.year_month.last_day()` عبر `Directory::lookup_on`) والمنتج (عبر `nhs_dmd::Index::resolve_concept` ليشمل VMP وAMP ورموز SNOMED CT التاريخية). يحتفظ بالصفوف التي لا يجد لها تطابقًا ويصنّفها ضمن `unknown`، ويستخدم رمز المستحضر في BNF عند غياب رمز SNOMED.

الترجمات: [العربية](../../../ar-001/topics/nhs-مجموعة-بيانات-الوصفات-في-إنجلترا/), [Cymraeg](../../../cy-001/topics/nhs-set-ddata-rhagnodi-lloegr/), [English](../../../en-001/topics/nhs-epd/), [हिन्दी](../../../hi-001/topics/nhs-इंग्लैंड-प्रिस्क्रिप्शन-डेटासेट/), [中文](../../../zh-001/topics/nhs-英格兰处方数据集/)
