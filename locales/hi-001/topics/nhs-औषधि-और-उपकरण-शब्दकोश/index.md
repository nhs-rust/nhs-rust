# nhs-dmd

NHS **औषधि और उपकरण शब्दकोश (dm+d)** के लिए Rust टाइप और पार्सर।

dm+d, NHS का मानक (SCCI0052) शब्दकोश है, जिसमें यूनाइटेड किंगडम की NHS में उपयोग होने वाली औषधियों और उपकरणों के विवरण और कोड हैं। NHS बिज़नेस सर्विसेज़ अथॉरिटी (NHSBSA) इसे NHS England के साथ साझेदारी में बनाए रखती है। इसे हर सप्ताह XML के रूप में [NHS TRUD](https://isd.digital.nhs.uk/trud/) पर प्रकाशित किया जाता है।

यह crate *Technical specification of data files for Release 2 of the dictionary of medicines and devices (dm+d)*, रिलीज़ 2.0 संस्करण 5.0, जुलाई 2026 का पालन करता है।

- Crate: https://crates.io/crates/nhs-dmd
- दस्तावेज़ीकरण: https://docs.rs/nhs-dmd

## मॉडल

| अवधारणा | संक्षिप्त रूप | Rust टाइप | कुंजी | मूल (पैरेंट) |
|---|---|---|---|---|
| आभासी चिकित्सीय अंश | VTM | `vtm::Vtm` | `VTMID` | |
| आभासी औषधीय उत्पाद | VMP | `vmp::Vmp` | `VPID` | VTM (वैकल्पिक) |
| वास्तविक औषधीय उत्पाद | AMP | `amp::Amp` | `APID` | VMP |
| आभासी औषधीय उत्पाद पैक | VMPP | `vmpp::Vmpp` | `VPPID` | VMP |
| वास्तविक औषधीय उत्पाद पैक | AMPP | `ampp::Ampp` | `APPID` | AMP और VMPP |

हर कुंजी एक SNOMED CT पहचानकर्ता है।

फ़ाइलें: VTM, VMP, AMP, VMPP, AMPP, घटक (Ingredient), लुकअप और GTIN। पूरक फ़ाइलें: BNF/ATC, ऐतिहासिक कोड, VTM घटक और ट्रेड फ़ैमिली।

## उपयोग

```rust
let release = nhs_dmd::Release::from_dir("path/to/unzipped/release")?;
for vmp in &release.vmp.vmps.items {
    println!("{} {}", vmp.id, vmp.name);
}
```

`Release::from_dir` हर XML फ़ाइल को उसके नाम से नहीं, बल्कि उसके रूट एलिमेंट से पहचानता है। टाइप की गई ID, SNOMED CT `u64` (`V*IDPREV` और पूरक `HISTORY` की ऐतिहासिक ID सहित), GTIN बारकोड (`ampps_by_gtin` और `ampps_by_gtin_on`) या पूरक BNF कोड (`bnf_for_vmp` और `vmps_by_bnf`) से खोज के लिए `release.index()` से `Index` बनाएँ। आप `nhs_dmd::from_str` या `nhs_dmd::from_reader` से किसी एक फ़ाइल को भी पार्स कर सकते हैं। पुराने कोड की पूरी शृंखला का पालन करके मौजूदा कोड तक पहुँचा जाता है, और GTIN शुरुआती शून्य के साथ या उसके बिना मेल खाता है। कुंजी खोजने में औसतन O(1) समय लगता है। GTIN या BNF के k मिलते हुए रिकॉर्ड संसाधित करने में औसतन O(k) समय लगता है।

मुख्य फ़ाइलों में `VTM`, `ING`, `VMPS/VMP`, `AMPS/AMP`, `VMPPS/VMPP`, `AMPPS/AMPP`, `UNIT_OF_MEASURE`, `SUPPLIER` ज़रूरी हैं। GTIN फ़ाइल में `AMPPS/AMPP` होना चाहिए। पूरक BNF फ़ाइल में `VMPS` और `AMPS` दोनों अनुपस्थित हो सकते हैं। खाली वैकल्पिक XML एलिमेंट `None` बनते हैं। JSON खाली स्ट्रिंग और रिक्त स्थान सुरक्षित रखता है।

## डेटा लाइसेंस

इस crate में कोई dm+d डेटा नहीं है। dm+d को TRUD की लाइसेंस शर्तों के तहत NHS TRUD से डाउनलोड करें। परीक्षण के लिए प्रयुक्त डेटा कृत्रिम है।

## शोध टिप्पणियाँ

देखें [dm+d शोध टिप्पणियाँ](../dmd-शोध-टिप्पणियाँ/)।

अनुवाद: [العربية](../../../ar-001/topics/nhs-قاموس-الأدوية-والأجهزة/), [Cymraeg](../../../cy-001/topics/nhs-geiriadur-meddyginiaethau-a-dyfeisiau/), [English](../../../en-001/topics/nhs-dmd/), [हिन्दी](../../../hi-001/topics/nhs-औषधि-और-उपकरण-शब्दकोश/), [中文](../../../zh-001/topics/nhs-药品与器械字典/)
