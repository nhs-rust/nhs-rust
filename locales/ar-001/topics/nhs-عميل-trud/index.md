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
let path = client.download(&latest, "downloads")?;
```

تكتب الدالة `download` الملف باسم `<name>.part` ولا تعيد تسميته إلا بعد تطابق الحجم وقيمة SHA-256 مع بيانات الإصدار، لذلك لا يترك التنزيل الفاشل أي ملف بالاسم النهائي. وإذا كان هناك ملف تم التحقق منه مسبقًا، فلا يُنزَّل مرة أخرى.

## مثال

```sh
TRUD_API_KEY=... cargo run -p nhs-trud --example download_dmd -- downloads
```

## أرقام العناصر

| الثابت | العنصر | الاسم |
|---|---|---|
| `DMD` | 24 | NHSBSA dm+d |
| `DMD_SUPPLEMENTARY` | 25 | الملفات التكميلية لـ NHSBSA dm+d |
| `DMD_TEST_FILES` | 272 | ملفات اختبار NHSBSA dm+d |
| `DMD_XML_TRANSFORMATION_TOOL` | 239 | أداة تحويل XML لـ dm+d |

## الأمان

مفتاح API جزء من كل عنوان URL في TRUD. تُخفي هذه الحزمة المفتاح في مخرجات `Debug` وفي رسائل الخطأ.

## غير مشمول

- التحقق من توقيع PGP لملف مجموع التحقق.
- فك ضغط الأرشيفات.

الترجمات: [العربية](../../../ar-001/topics/nhs-عميل-trud/), [Cymraeg](../../../cy-001/topics/nhs-cleient-trud/), [English](../../../en-001/topics/nhs-trud/), [हिन्दी](../../../hi-001/topics/nhs-trud-डाउनलोड-क्लाइंट/), [中文](../../../zh-001/topics/nhs-trud-下载客户端/)
