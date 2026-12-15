# nhs-ods

بحث دون اتصال في **خدمة بيانات المؤسسات** التابعة لـ NHS ‏(Organisation Data Service، ODS). حمّل ملفات CSV المنشورة، ثم ابحث عن مؤسسة برمز ODS الخاص بها للحصول على اسمها ونوعها وتاريخي افتتاحها وإغلاقها.

متاحة أيضًا باسم `nhs::ods`.

- الحزمة: https://crates.io/crates/nhs-ods
- التوثيق: https://docs.rs/nhs-ods

## الملفات المدعومة

تستخدم جميعها تنسيق CSV القياسي من ODS المكوّن من 27 عمودًا، دون صف عناوين، مع تواريخ بصيغة `YYYYMMDD`.

| الملف المُصدَّر | الملف | دالة القراءة |
|---|---|---|
| عيادات الأطباء العامين | `epraccur.csv` | `read_gp_practices` |
| صناديق NHS ‏(NHS trusts) | `etr.csv` | `read_nhs_trusts` |
| مجالس الصحة المحلية في ويلز | `wlhb.csv` | `read_local_health_boards` |

## الاستخدام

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

تزيل الدالة `lookup` المسافات من طرفي الرمز وتحوّله إلى أحرف كبيرة. تُعدّ المؤسسة مغلقة إذا كان لها تاريخ إغلاق، أو (بالنسبة إلى عيادات الأطباء العامين) إذا كان رمز حالتها `C`. والنص الذي ليس رمز ODS صالحًا يُعدّ `Unknown`.

## الاختبارات

بيانات الاختبار مصطنعة. يحمّل أول اختبار قبول ملف عيادات الأطباء العامين، ويبحث عن عيادة مفتوحة وأخرى مغلقة، ويميّز كلتيهما عن رمز غير معروف.

الترجمات: [العربية](../../../ar-001/topics/nhs-خدمة-بيانات-المؤسسات/), [Cymraeg](../../../cy-001/topics/nhs-gwasanaeth-data-sefydliadau/), [English](../../../en-001/topics/nhs-ods/), [हिन्दी](../../../hi-001/topics/nhs-संगठन-डेटा-सेवा/), [中文](../../../zh-001/topics/nhs-机构数据服务/)
