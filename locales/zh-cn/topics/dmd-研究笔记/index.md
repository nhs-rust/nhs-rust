# dm+d 研究笔记

研究日期：2026-12-08。Rust crate 请参见 [nhs-dmd](../nhs-药品与器械字典/)。

## dm+d 是什么

- NHS 药品与器械字典：NHS 范围内所用药品和医疗器械的描述与代码。
- NHS 信息标准 **SCCI0052**。
- 由 NHSBSA（药品数据团队）与 NHS England 合作，代表英国卫生和社会关怀部（DHSC）维护。
- 每个 dm+d 标识符都是 SNOMED CT 标识符（英国药品扩展或国际版）。部分在 dm+d 中有效的代码在 SNOMED CT 中可能已停用。

## 分发

- 在 NHS TRUD 上发布（需要注册并接受许可）。
- 每周发布完整数据：通常在周四提取，于下周一发布。
- 每周子包：7 个 XML 文件及 XSD 架构，外加一个 GTIN 压缩文件（AMPP 到 GTIN 的映射）。
- 补充子包：BNF/ATC（仅限 VMP；AMP 映射已不再发布）、历史代码、VTM 成分（自 2024 年第三季度起）以及商品系列 / 商品系列组（自 2026 年第二季度起，规范 v5.0）。
- 为保证参照完整性，加载顺序为：查找表/成分、VTM、VMP、AMP/VMPP、AMPP，然后是组合包装，最后是补充文件。
- NHSBSA 发布页面上每周提供“dm+d extract comms”发布说明（.docx）。

## XML 文件（根元素）

| 文件 | 根元素 | 部分 |
|---|---|---|
| VTM | `VIRTUAL_THERAPEUTIC_MOIETIES` | `VTM` |
| VMP | `VIRTUAL_MED_PRODUCTS` | `VMPS/VMP`, `VIRTUAL_PRODUCT_INGREDIENT/VPI`, `ONT_DRUG_FORM/ONT`, `DRUG_FORM/DFORM`, `DRUG_ROUTE/DROUTE`, `CONTROL_DRUG_INFO/CONTROL_INFO` |
| AMP | `ACTUAL_MEDICINAL_PRODUCTS` | `AMPS/AMP`, `AP_INGREDIENT/AP_ING`, `LICENSED_ROUTE/LIC_ROUTE`, `AP_INFORMATION/AP_INFO` |
| VMPP | `VIRTUAL_MED_PRODUCT_PACK` | `VMPPS/VMPP`, `DRUG_TARIFF_INFO/DTINFO`, `COMB_CONTENT/CCONTENT` |
| AMPP | `ACTUAL_MEDICINAL_PROD_PACKS` | `AMPPS/AMPP`, `APPLIANCE_PACK_INFO/PACK_INFO`, `DRUG_PRODUCT_PRESCRIB_INFO/PRESCRIB_INFO`, `MEDICINAL_PRODUCT_PRICE/PRICE_INFO`, `REIMBURSEMENT_INFO/REIMB_INFO`, `COMB_CONTENT/CCONTENT` |
| 成分 | `INGREDIENT_SUBSTANCES` | `ING` |
| 查找表 | `LOOKUP` | 26 个表，每个 `INFO` 含 `CD` 和 `DESC`（部分表另含 `CDDT`、`CDPREV`、`INVALID`） |
| GTIN | `GTIN_DETAILS` | `AMPPS/AMPP/GTINDATA` |
| BNF/ATC | `BNF_DETAILS` | `VMPS/VMP`, `AMPS/AMP` |
| 历史代码 | `HISTORY` | `VTMS`, `VMPS`, `INGS`, `SUPPS`, `FORMS`, `ROUTES`, `UOMS` |
| VTM 成分 | `VTM_INGREDIENTS` | `VTM_ING` |
| 商品系列 | `TRADE_FAMILY` | `TFS/TF`, `TFGS/TFG`, `TF_AMPS/TF_AMP` |

标签约定：`DT` = 日期 `CCYY-MM-DD`；`CD` = 查找表中的代码；`NM` = 名称；`ID` = 键。`INVALID`、`SUG_F`、`EMA` 等标志要么不存在，要么为 `1`。价格为以便士计的整数。

规范中的特殊之处：

- GTIN 表中有结束标签 `</GTINDATA>`，却没有开始标签。本 crate 将 `GTINDATA` 建模为 `AMPP` 的可重复子元素。
- `AP_INGREDIENT`（AMP 辅料）已不再填充。
- `ENURSE_F` 和 `LTD_STAB` 已不再填充。

## 其他获取途径

- NHS England 术语服务器（FHIR）收录 dm+d：https://digital.nhs.uk/services/terminology-server
- dm+d 浏览器：https://services.nhsbsa.nhs.uk/dmd-browser/

## 资料来源

- https://www.nhsbsa.nhs.uk/pharmacies-gp-practices-and-appliance-contractors/nhs-dictionary-medicines-and-devices-dmd
- https://www.nhsbsa.nhs.uk/pharmacies-gp-practices-and-appliance-contractors/nhs-dictionary-medicines-and-devices-dmd/about-dmd
- https://www.nhsbsa.nhs.uk/pharmacies-gp-practices-and-appliance-contractors/nhs-dictionary-medicines-and-devices-dmd/release-dmd-files
- Technical Specification of Data Files, R2 v5.0, July 2026: https://www.nhsbsa.nhs.uk/sites/default/files/2026-07/Technical%20Specification%20of%20Data%20Files_R2%20v5.0_Jul_26.docx
- Data Model, R2 v5.0, July 2026: https://www.nhsbsa.nhs.uk/sites/default/files/2026-07/Data%20Model_R2_v5.0_Jul_26.docx
- Editorial Policy, R2 v5.0, July 2026: https://www.nhsbsa.nhs.uk/sites/default/files/2026-07/Editorial%20Policy_R2%20v5.0_Jul_26.docx

翻译： [العربية](../../../ar-001/topics/ملاحظات-بحث-dmd/), [Cymraeg](../../../cy-001/topics/nodiadau-ymchwil-dmd/), [English](../../../en-001/topics/dmd-research-notes/), [हिन्दी](../../../hi-001/topics/dmd-शोध-टिप्पणियाँ/), [中文](../../../zh-001/topics/dmd-研究笔记/)
