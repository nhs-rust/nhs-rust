# nhs-trud

عميل صغير بلغة Rust لواجهة برمجة تطبيقات **TRUD** ‏(Technology Reference Update Distribution) التابعة لـ NHS. باستخدام مفتاح API الخاص بالمشترك ورقم العنصر، يسرد إصدارات العنصر، وينزّل إصدارًا، ويتحقق من مجموع التحقق SHA-256 الخاص به.

توزّع TRUD مصطلحات NHS مثل dm+d، والإصدار البريطاني من SNOMED CT، وتصنيفات NHS. هذه الحزمة رفيقة لـ [nhs-dmd](../nhs-قاموس-الأدوية-والأجهزة/): نزّل أرشيف dm+d الأسبوعي هنا، ثم حلّله هناك.

- الحزمة: https://crates.io/crates/nhs-trud
- التوثيق: https://docs.rs/nhs-trud

## ما تحتاج إليه

- حساب على TRUD: https://isd.digital.nhs.uk/trud/
- اشتراك في كل عنصر تريده (مع قبول ترخيصه)
- مفتاح API الخاص بك، ويظهر في صفحة "Your account" على TRUD

## الاستخدام

```rust
use nhs_trud::{Client, items};

let client = Client::new(std::env::var("TRUD_API_KEY")?);
let latest = client.latest_release(items::DMD)?;
let dir = client.download_and_unzip(&latest, "downloads")?;
```

لا يقبل العميل قائمة الإصدارات إلا إذا كانت حالة HTTP وقيمة `httpStatus` كلتاهما ضمن نطاق 2xx. يجب أن يتضمن الرد مصفوفة `releases`. وتعني المصفوفة الفارغة عدم وجود إصدارات.

تكتب الدالة `download` ملف `.part` مؤقتًا ولا تعيد تسميته إلا بعد تطابق الحجم وقيمة SHA-256 مع بيانات الإصدار، لذلك لا يترك التنزيل الفاشل أي ملف بالاسم النهائي. وإذا كان هناك ملف تم التحقق منه مسبقًا، فلا يُنزَّل مرة أخرى. ومع تفعيل الميزة الافتراضية `unzip`، تفك `download_and_unzip` و`nhs_trud::unzip` ضغط الأرشيف (بما في ذلك ملفات `.zip` المتداخلة في المستوى الأعلى) مع رفض مسارات الاجتياز والروابط الرمزية.

تنتهي مهلة الاتصالات المتوقفة، ويتوقف التنزيل إذا تجاوز الحجم المذكور في بيانات الإصدار، ويتوقف فك الضغط عند 32 GiB. غيّر هذه الحدود باستخدام `Client::with_limits`. ولا يوجد حد للوقت الإجمالي لأن ملفات الأرشيف كبيرة.

## مثال

```sh
TRUD_API_KEY=... cargo run -p nhs-trud --example download_dmd -- downloads
```

في نسخة التطوير، يفحص `--parse` الإصدار الذي نُزّل باستخدام `nhs-dmd` ويعرض عدد السجلات. يحتفظ بالأرشيف ويحذف الملفات المؤقتة بعد فك الضغط. اضبط متغير البيئة `TRUD_API_KEY` للأمر الأول. يقرأ الأمر الثاني مجلد الملفات المستخرجة مسبقًا دون اتصال، ولا يتطلب مفتاحًا ولا يتحقق من الأرشيف.

```sh
cargo run --release -p nhs-trud --features pgp --example download_dmd -- --parse downloads
cargo run --release -p nhs-trud --example download_dmd -- --parse-only path/to/extracted
```

## أرقام العناصر

| الثابت | العنصر | الاسم |
|---|---|---|
| `DMD` | 24 | NHSBSA dm+d |
| `DMD_SUPPLEMENTARY` | 25 | الملفات التكميلية لـ NHSBSA dm+d |
| `DMD_TEST_FILES` | 272 | ملفات اختبار NHSBSA dm+d |
| `DMD_XML_TRANSFORMATION_TOOL` | 239 | أداة تحويل XML لـ dm+d |

بدءًا من الإصدار 0.3.1، يكتب البرنامج عند الاستخراج ما لا يزيد على `Limits::max_extracted_bytes` بايت إجمالًا، بما في ذلك محتويات ملفات ZIP المتداخلة.

## الأمان

مفتاح API جزء من كل عنوان URL في TRUD. تُخفي هذه الحزمة المفتاح في مخرجات `Debug` وفي رسائل الخطأ.

## التحقق من توقيع PGP

فعّل ميزة Cargo الاختيارية `pgp` للتحقق من أرشيف نزّلته باستخدام توقيع PGP الخاص بـ TRUD. تتحقق `verify_archive_signature_with_key` من توقيع ملف مجموع التحقق باستخدام مفتاح عام تقدّمه أنت، ثم تقارن الأرشيف بذلك الملف. أما `verify_archive_signature` فتستخدم المفتاح الذي يقدّمه TRUD، ولذلك لا توفر حماية إذا كانت استجابة TRUD نفسها مزوّرة. وتتحقق `verify_checksum_signature` و`verify_checksum_signature_with_key` و`verify_pgp_signature` من التوقيع فقط، لا من الأرشيف. ويحتوي الملف الموقَّع عادةً على قيم MD5 أو SHA-1، وهي أضعف من SHA-256، ولذلك يُعدّ هذا التحقق إضافة إلى التحقق في `download` وليس بديلًا عنه.

الترجمات: [العربية](../../../ar-001/topics/nhs-عميل-trud/), [Cymraeg](../../../cy-001/topics/nhs-cleient-trud/), [English](../../../en-001/topics/nhs-trud/), [हिन्दी](../../../hi-001/topics/nhs-trud-डाउनलोड-क्लाइंट/), [中文](../../../zh-001/topics/nhs-trud-下载客户端/)
