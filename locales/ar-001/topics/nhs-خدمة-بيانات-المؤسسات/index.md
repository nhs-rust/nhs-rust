# nhs-ods

بحث دون اتصال في **خدمة بيانات المؤسسات** التابعة لـ NHS ‏(Organisation Data Service، ODS). حمّل ملفات CSV المنشورة، ثم ابحث عن مؤسسة برمز ODS الخاص بها للحصول على اسمها ونوعها وتاريخي افتتاحها وإغلاقها.

متاحة أيضًا باسم `nhs::ods`.

- الحزمة: https://crates.io/crates/nhs-ods
- التوثيق: https://docs.rs/nhs-ods

## الملفات المدعومة

تستخدم جميعها تنسيق CSV القياسي من ODS المكوّن من 27 عمودًا، باستثناء شبكات الرعاية الأولية التي لها 12 عمودًا. ولا يوجد صف عناوين، والتواريخ بصيغة `YYYYMMDD`.

| الملف المُصدَّر | الملف | دالة القراءة |
|---|---|---|
| عيادات الأطباء العامين | `epraccur.csv` | `read_gp_practices` |
| صناديق NHS ‏(NHS trusts) | `etr.csv` | `read_nhs_trusts` |
| مجالس الصحة المحلية في ويلز | `wlhb.csv` | `read_local_health_boards` |
| مواقع Sub-ICB | `eccg.csv` | `read_sub_icb_locations` |
| مناطق NHS England | `eauth.csv` | `read_nhs_england_regions` |
| شبكات الرعاية الأولية (PCN) | `epcn.csv` | `read_primary_care_networks` |

تُرجع `read_nhs_england_regions` قائمة فارغة للمدخلات الفارغة أو التي لا تحتوي إلا على صفوف فارغة. إذا وُجدت صفوف غير فارغة بلا مناطق، تُرجع `Error::NoRegions`.

تقرأ `read_network_memberships` من الملف `epcncorepartnerdetails.csv` أيّ العيادات تنتمي إلى أيّ شبكة. وتتطلب شبكات الرعاية الأولية الإصدار 0.2.0 أو أحدث.

## الاستخدام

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

تزيل الدالة `lookup` المسافات من طرفي الرمز وتحوّله إلى أحرف كبيرة. تُعدّ المؤسسة مغلقة إذا كان لها تاريخ إغلاق، أو (بالنسبة إلى عيادات الأطباء العامين) إذا كانت حالتها مغلقة أو خاملة أو مقترحة. ولا تعرف الدالة `lookup` تاريخ اليوم، لذلك تعدّ المؤسسة مغلقة حتى لو كان تاريخ إغلاقها في المستقبل. وللسؤال عن تاريخ معيّن، بما في ذلك اليوم، استخدم `lookup_on(code, date)` التي تتعامل مع تاريخي الافتتاح والإغلاق بوصفهما تاريخين شاملين. والنص الذي ليس رمز ODS صالحًا يُعدّ `Unknown`. وتنشر NHS England Digital ملفات ODS بموجب رخصة الحكومة المفتوحة v3.0.

## الاختبارات

بيانات الاختبار مصطنعة. يحمّل أول اختبار قبول ملف عيادات الأطباء العامين، ويبحث عن عيادة مفتوحة وأخرى مغلقة، ويميّز كلتيهما عن رمز غير معروف.

الترجمات: [العربية](../../../ar-001/topics/nhs-خدمة-بيانات-المؤسسات/), [Cymraeg](../../../cy-001/topics/nhs-gwasanaeth-data-sefydliadau/), [English](../../../en-001/topics/nhs-ods/), [हिन्दी](../../../hi-001/topics/nhs-संगठन-डेटा-सेवा/), [中文](../../../zh-001/topics/nhs-机构数据服务/)
