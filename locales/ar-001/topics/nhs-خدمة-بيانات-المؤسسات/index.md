# nhs-ods

بحث دون اتصال في **خدمة بيانات المؤسسات** التابعة لـ NHS ‏(Organisation Data Service، ODS). حمّل ملفات CSV المنشورة، ثم ابحث عن مؤسسة برمز ODS الخاص بها للحصول على اسمها ونوعها وتاريخي افتتاحها وإغلاقها.

متاحة أيضًا باسم `nhs::ods`.

- الحزمة: https://crates.io/crates/nhs-ods
- التوثيق: https://docs.rs/nhs-ods

## الخدمات الصحية في المملكة المتحدة

في المملكة المتحدة أربع خدمات صحية عامة مفوَّضة يمثّلها النوع `HealthService`:

- **NHS England** ‏(`HealthService::NhsEngland`)
- **NHS Wales** ‏(`HealthService::NhsWales`)
- **NHS Scotland** ‏(`HealthService::NhsScotland`)
- **Health and Social Care in Northern Ireland** ‏(`HealthService::HealthAndSocialCareNorthernIreland`؛ تُسمّى الخدمة الصحية العامة في أيرلندا الشمالية *Health and Social Care in Northern Ireland* وليس «NHS Northern Ireland»)

استخدم `OrganisationKind::health_service` للأنواع الخاصة بخدمة واحدة، و`Organisation::health_service` لتصنيف سجلات ملفات CSV المشتركة بين إنجلترا وويلز، و`Directory::by_health_service` لتصفية الدليل حسب الخدمة الصحية. تترك الملفات المصدَّرة حاليًا رمز التجميع الوطني فارغًا في سجلات ويلز، لذا يُعرف NHS Wales من المجلس الصحي المحلي (`7A*`) الذي يكلّف عيادة الطبيب العام أو الصيدلية، أو من رمز الصندوق (`RQF` أو `RT4` أو `RYT`)؛ أما `Y54`–`Y63` فتعني NHS England. ولموقع تابع لصندوق ويلزي برمز آخر استخدم `TrustSite::health_service` الذي يتحقق من الجهة المشغِّلة.

## الملفات المدعومة

تستخدم جميعها تنسيق CSV القياسي من ODS المكوّن من 27 عمودًا، باستثناء شبكات الرعاية الأولية التي لها 12 عمودًا. ولا يوجد صف عناوين، والتواريخ بصيغة `YYYYMMDD`.

| الملف المُصدَّر | الملف | دالة القراءة |
|---|---|---|
| عيادات الأطباء العامين | `epraccur.csv` | `read_gp_practices` |
| الصيدليات / المستوصفات | `edispensary.csv` | `read_dispensaries` |
| صناديق NHS ‏(NHS trusts) | `etr.csv` | `read_nhs_trusts` |
| مجالس الصحة المحلية في ويلز | `wlhb.csv` | `read_local_health_boards` |
| مواقع Sub-ICB | `eccg.csv` | `read_sub_icb_locations` |
| مناطق NHS England | `eauth.csv` | `read_nhs_england_regions` |
| شبكات الرعاية الأولية (PCN) | `epcn.csv` | `read_primary_care_networks` |
| مواقع صناديق NHS | `ets.csv` | `read_nhs_trust_sites` |
| مواقع مجالس الصحة المحلية في ويلز | `wlhbsite.csv` | `read_local_health_board_sites` |

تتوفر دوال قراءة بيانات المواقع بدءًا من الإصدار 0.3.1. استخدم `read_nhs_trust_sites_with_operators` للاحتفاظ برمز ODS للصندوق الذي يدير الموقع من العمود 15 في `ets.csv`. لا يتضمن تقرير ويلز رمز المجلس. لا يمكن الاعتماد على بادئة رمز الموقع لتحديد الجهة التي تديره. وتُرجع `read_gp_practices_with_settings` أيضًا إعداد الوصف لكل عيادة كما نُشر، بحيث يمكن التمييز بين دور ليس له رقم قديم، مثل `RO331` (صيدلية PCC)، وبين العمود الفارغ.

تُرجع `read_nhs_england_regions` قائمة فارغة للمدخلات الفارغة أو التي لا تحتوي إلا على صفوف فارغة. إذا وُجدت صفوف غير فارغة بلا مناطق، تُرجع `Error::NoRegions`.

تقرأ `read_network_memberships` من الملف `epcncorepartnerdetails.csv` أيّ العيادات تنتمي إلى أيّ شبكة. وتتطلب شبكات الرعاية الأولية الإصدار 0.2.0 أو أحدث.

## ملفات XML لخدمة ORD وتواريخ الأدوار

بدءًا من الإصدار 0.3.1، فعّل ميزة `ord` في `nhs-ods`. احفظ ملفات XML أولًا باستخدام `_format=xml`. استخدم `ord::read_search_codes` لقراءة صفحة واحدة من نتائج البحث و`ord::read_organisation` لقراءة تفاصيل مؤسسة واحدة. تعمل الدالتان دون اتصال بالإنترنت.

استخدم `has_operational_role_on` مع ثوابت `nhs_ods::roles` للتحقق من دور مجلس صحة محلي في ويلز (`RO142`) أو موقع مجلس صحة محلي في ويلز (`RO148`) أو مجلس صحة اسكتلندي (`RO190`) أو عيادة طب عام اسكتلندية (`RO227`) أو مجلس رعاية متكاملة (`RO318`) في تاريخ محدد. تتحقق الدالة من فترتَي عمل المؤسسة والدور، بما في ذلك يوم البداية ويوم النهاية. تتوفر التواريخ القانونية بشكل منفصل.

## ملفات JSON بمعيار FHIR R4

بدءًا من الإصدار 0.3.1، فعّل ميزة `fhir` في `nhs-ods` لقراءة ملفات JSON المحفوظة دون اتصال. استخدم `fhir::read_search` لقراءة صفحة من النتائج ورابط الصفحة التالية، أو `fhir::read_organisation` لقراءة بيانات مؤسسة واحدة وأدوارها.

يحتفظ القارئ بالمؤسسات التي تكون فيها قيمة `search.mode` هي `match` أو التي لم يُحدَّد لها وضع. ويتخطّى المؤسسات المرتبطة التي تحمل علامة `include`.

للاستعلام عن السجل التاريخي، مرّر إلى `fhir::read_history` استجابات `$lookup` من CodeSystem للمؤسسة ولكل دور أُسند إليها، بما في ذلك الأدوار المنتهية. حدّد `property=*` والقيمة نفسها لـ `version` في كل طلب. استخدم `History::check_against` مع مورد Organization كامل لاكتشاف أي أدوار ثانوية مفقودة.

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
