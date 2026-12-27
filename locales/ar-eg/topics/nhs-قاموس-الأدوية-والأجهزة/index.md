# nhs-dmd

أنواع ومحللات بلغة Rust لـ **قاموس الأدوية والأجهزة (dm+d)** التابع لـ NHS.

‏dm+d هو القاموس المعياري لـ NHS ‏(SCCI0052)، ويضم أوصافًا ورموزًا للأدوية والأجهزة المستخدمة في NHS في المملكة المتحدة. تتولى هيئة خدمات الأعمال التابعة لـ NHS ‏(NHSBSA) صيانته بالشراكة مع NHS England. يُنشر أسبوعيًا بصيغة XML على [NHS TRUD](https://isd.digital.nhs.uk/trud/).

تتبع هذه الحزمة المواصفة *Technical specification of data files for Release 2 of the dictionary of medicines and devices (dm+d)*، الإصدار 2.0، النسخة 5.0، يوليو 2026.

- الحزمة: https://crates.io/crates/nhs-dmd
- التوثيق: https://docs.rs/nhs-dmd

## النموذج

| المفهوم | الاختصار | نوع Rust | المفتاح | الأصل |
|---|---|---|---|---|
| الجزء العلاجي الافتراضي | VTM | `vtm::Vtm` | `VTMID` | |
| المنتج الدوائي الافتراضي | VMP | `vmp::Vmp` | `VPID` | VTM (اختياري) |
| المنتج الدوائي الفعلي | AMP | `amp::Amp` | `APID` | VMP |
| عبوة المنتج الدوائي الافتراضي | VMPP | `vmpp::Vmpp` | `VPPID` | VMP |
| عبوة المنتج الدوائي الفعلي | AMPP | `ampp::Ampp` | `APPID` | AMP و VMPP |

كل مفتاح هو معرّف SNOMED CT.

الملفات: VTM وVMP وAMP وVMPP وAMPP والمكوّنات والجداول المرجعية (Lookup) وGTIN. الملفات التكميلية: BNF/ATC، والرموز التاريخية، ومكوّنات VTM، والعائلة التجارية (Trade Family).

## الاستخدام

```rust
let release = nhs_dmd::Release::from_dir("path/to/unzipped/release")?;
for vmp in &release.vmp.vmps.items {
    println!("{} {}", vmp.id, vmp.name);
}
```

تتعرّف `Release::from_dir` على كل ملف XML من عنصره الجذري، لا من اسمه. استدعِ `release.index()` لبناء `Index` للبحث حسب المعرّف المخصّص، أو رمز SNOMED CT ‏`u64` (بما في ذلك المعرّفات التاريخية من `V*IDPREV` و`HISTORY`)، أو رمز GTIN (`ampps_by_gtin` و`ampps_by_gtin_on`)، أو رمز BNF التكميلي (`bnf_for_vmp` و`vmps_by_bnf`). ويمكنك أيضًا تحليل ملف واحد باستخدام `nhs_dmd::from_str` أو `nhs_dmd::from_reader`. تُتبَّع سلاسل الرموز التاريخية حتى الرمز الحالي، ويتطابق رمز GTIN مع الصفر البادئ أو بدونه. يستغرق العثور على مفتاح وقتًا متوقعًا قدره O(1)، ومعالجة k من سجلات GTIN أو BNF المطابقة وقتًا متوقعًا قدره O(k).

تتطلب الملفات الأساسية الأقسام `VTM`, `ING`, `VMPS/VMP`, `AMPS/AMP`, `VMPPS/VMPP`, `AMPPS/AMPP`, `UNIT_OF_MEASURE`, `SUPPLIER`. يتطلب ملف GTIN القسم `AMPPS/AMPP`. يمكن أن يخلو ملف BNF التكميلي من `VMPS` و`AMPS` معًا. تصبح عناصر XML الاختيارية الفارغة `None`، بينما تحتفظ JSON بالنصوص الفارغة والمسافات.

## ترخيص البيانات

لا تحتوي هذه الحزمة على أي بيانات من dm+d. نزّل dm+d من NHS TRUD وفق شروط ترخيص TRUD. بيانات الاختبار اصطناعية.

## ملاحظات البحث

انظر [ملاحظات بحث dm+d](../ملاحظات-بحث-dmd/).

الترجمات: [العربية](../../../ar-001/topics/nhs-قاموس-الأدوية-والأجهزة/), [Cymraeg](../../../cy-001/topics/nhs-geiriadur-meddyginiaethau-a-dyfeisiau/), [English](../../../en-001/topics/nhs-dmd/), [हिन्दी](../../../hi-001/topics/nhs-औषधि-और-उपकरण-शब्दकोश/), [中文](../../../zh-001/topics/nhs-药品与器械字典/)
