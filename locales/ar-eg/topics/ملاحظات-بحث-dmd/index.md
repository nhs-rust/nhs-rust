# ملاحظات بحث dm+d

تاريخ البحث: 2026-12-08. للاطلاع على حزمة Rust، انظر [nhs-dmd](../nhs-قاموس-الأدوية-والأجهزة/).

## ما هو dm+d

- قاموس NHS للأدوية والأجهزة: أوصاف ورموز للأدوية والأجهزة المستخدمة في NHS.
- معيار المعلومات **SCCI0052** لدى NHS.
- تتولى صيانته NHSBSA (فريق بيانات الأدوية) بالشراكة مع NHS England، نيابةً عن وزارة الصحة والرعاية الاجتماعية (DHSC).
- كل معرّف في dm+d هو معرّف SNOMED CT (امتداد الأدوية البريطاني أو النسخة الدولية). قد تكون بعض الرموز الصالحة في dm+d غير نشطة في SNOMED CT.

## التوزيع

- يُنشر على NHS TRUD (يتطلب التسجيل والموافقة على الترخيص).
- مستخرج كامل أسبوعيًا: يُستخرج عادةً يوم الخميس ويُنشر يوم الاثنين التالي.
- الحزمة الفرعية الأسبوعية: 7 ملفات XML مع مخططات XSD، وملف GTIN مضغوط (من AMPP إلى GTIN).
- الحزمة الفرعية التكميلية: BNF/ATC (لـ VMP فقط؛ لم تعد روابط AMP تُنشر)، والرموز التاريخية، ومكوّنات VTM (منذ الربع الثالث من 2024)، والعائلة التجارية / مجموعة العائلة التجارية (منذ الربع الثاني من 2026، المواصفة v5.0).
- ترتيب التحميل للحفاظ على السلامة المرجعية: الجداول المرجعية/المكوّنات، ثم VTM، ثم VMP، ثم AMP/VMPP، ثم AMPP، ثم العبوات المركّبة، ثم الملفات التكميلية.
- ملاحظات إصدار أسبوعية بعنوان "dm+d extract comms" ‏(.docx) على صفحة الإصدارات لدى NHSBSA.

## ملفات XML (العناصر الجذرية)

| الملف | العنصر الجذري | الأقسام |
|---|---|---|
| VTM | `VIRTUAL_THERAPEUTIC_MOIETIES` | `VTM` |
| VMP | `VIRTUAL_MED_PRODUCTS` | `VMPS/VMP`, `VIRTUAL_PRODUCT_INGREDIENT/VPI`, `ONT_DRUG_FORM/ONT`, `DRUG_FORM/DFORM`, `DRUG_ROUTE/DROUTE`, `CONTROL_DRUG_INFO/CONTROL_INFO` |
| AMP | `ACTUAL_MEDICINAL_PRODUCTS` | `AMPS/AMP`, `AP_INGREDIENT/AP_ING`, `LICENSED_ROUTE/LIC_ROUTE`, `AP_INFORMATION/AP_INFO` |
| VMPP | `VIRTUAL_MED_PRODUCT_PACK` | `VMPPS/VMPP`, `DRUG_TARIFF_INFO/DTINFO`, `COMB_CONTENT/CCONTENT` |
| AMPP | `ACTUAL_MEDICINAL_PROD_PACKS` | `AMPPS/AMPP`, `APPLIANCE_PACK_INFO/PACK_INFO`, `DRUG_PRODUCT_PRESCRIB_INFO/PRESCRIB_INFO`, `MEDICINAL_PRODUCT_PRICE/PRICE_INFO`, `REIMBURSEMENT_INFO/REIMB_INFO`, `COMB_CONTENT/CCONTENT` |
| المكوّنات | `INGREDIENT_SUBSTANCES` | `ING` |
| الجداول المرجعية | `LOOKUP` | 26 جدولًا، كل `INFO` فيه `CD` و`DESC` (و`CDDT` و`CDPREV` و`INVALID` في بعضها) |
| GTIN | `GTIN_DETAILS` | `AMPPS/AMPP/GTINDATA` |
| BNF/ATC | `BNF_DETAILS` | `VMPS/VMP`, `AMPS/AMP` |
| الرموز التاريخية | `HISTORY` | `VTMS`, `VMPS`, `INGS`, `SUPPS`, `FORMS`, `ROUTES`, `UOMS` |
| مكوّنات VTM | `VTM_INGREDIENTS` | `VTM_ING` |
| العائلة التجارية | `TRADE_FAMILY` | `TFS/TF`, `TFGS/TFG`, `TF_AMPS/TF_AMP` |

اصطلاحات الوسوم: `DT` = تاريخ بصيغة `CCYY-MM-DD`؛ `CD` = رمز من الجداول المرجعية؛ `NM` = اسم؛ `ID` = مفتاح. الأعلام مثل `INVALID` و`SUG_F` و`EMA` إما غائبة وإما قيمتها `1`. الأسعار أعداد صحيحة بالبنس.

خصائص غير مألوفة في المواصفة:

- يُظهر جدول GTIN وسم إغلاق `</GTINDATA>` بلا وسم فتح. تمثّل الحزمة `GTINDATA` عنصرًا فرعيًا متكررًا داخل `AMPP`.
- لم يعد `AP_INGREDIENT` (السواغات في AMP) يُعبّأ.
- لم يعد `ENURSE_F` و`LTD_STAB` يُعبّآن.

## طرق وصول أخرى

- يحتوي خادم المصطلحات التابع لـ NHS England ‏(FHIR) على dm+d: https://digital.nhs.uk/services/terminology-server
- متصفح dm+d: https://services.nhsbsa.nhs.uk/dmd-browser/

## المصادر

- https://www.nhsbsa.nhs.uk/pharmacies-gp-practices-and-appliance-contractors/nhs-dictionary-medicines-and-devices-dmd
- https://www.nhsbsa.nhs.uk/pharmacies-gp-practices-and-appliance-contractors/nhs-dictionary-medicines-and-devices-dmd/about-dmd
- https://www.nhsbsa.nhs.uk/pharmacies-gp-practices-and-appliance-contractors/nhs-dictionary-medicines-and-devices-dmd/release-dmd-files
- Technical Specification of Data Files, R2 v5.0, July 2026: https://www.nhsbsa.nhs.uk/sites/default/files/2026-07/Technical%20Specification%20of%20Data%20Files_R2%20v5.0_Jul_26.docx
- Data Model, R2 v5.0, July 2026: https://www.nhsbsa.nhs.uk/sites/default/files/2026-07/Data%20Model_R2_v5.0_Jul_26.docx
- Editorial Policy, R2 v5.0, July 2026: https://www.nhsbsa.nhs.uk/sites/default/files/2026-07/Editorial%20Policy_R2%20v5.0_Jul_26.docx

الترجمات: [العربية](../../../ar-001/topics/ملاحظات-بحث-dmd/), [Cymraeg](../../../cy-001/topics/nodiadau-ymchwil-dmd/), [English](../../../en-001/topics/dmd-research-notes/), [हिन्दी](../../../hi-001/topics/dmd-शोध-टिप्पणियाँ/), [中文](../../../zh-001/topics/dmd-研究笔记/)
