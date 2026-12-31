# nhs-ods

NHS **机构数据服务**（Organisation Data Service，ODS）的离线查询工具。加载已发布的 CSV 导出文件，然后按 ODS 代码查询机构，获取其名称、类型以及开业和关闭日期。

也可以通过 `nhs::ods` 使用。

- Crate: https://crates.io/crates/nhs-ods
- 文档: https://docs.rs/nhs-ods

## 英国四大公共医疗服务体系

英国有四个各自下放运营的公共医疗服务体系，由 `HealthService` 表示：

- **NHS England**（`HealthService::NhsEngland`）
- **NHS Wales**（`HealthService::NhsWales`）
- **NHS Scotland**（`HealthService::NhsScotland`）
- **Health and Social Care in Northern Ireland**（`HealthService::HealthAndSocialCareNorthernIreland`；北爱尔兰的公共医疗服务体系名称为 *Health and Social Care in Northern Ireland*，而非“NHS Northern Ireland”）

单一服务体系的导出类别可使用 `OrganisationKind::health_service`；对于英格兰和威尔士共用的 CSV 导出记录，可使用 `Organisation::health_service` 判定归属；使用 `Directory::by_health_service` 可按医疗服务体系筛选目录。当前的导出文件中，威尔士记录的国家分组代码为空，因此 NHS Wales 依据委托该全科诊所或药房的地方卫生委员会（`7A*`）或信托代码（`RQF`、`RT4`、`RYT`）来识别；`Y54`–`Y63` 表示 NHS England。对于代码不以此开头的威尔士信托站点，请使用 `TrustSite::health_service`，它会检查运营机构。

## 支持的导出文件

除初级保健网络（12 列）外，全部采用 ODS 标准的 27 列 CSV 格式。文件没有标题行，日期格式为 `YYYYMMDD`。

| 导出 | 文件 | 读取函数 |
|---|---|---|
| 全科诊所（GP practices） | `epraccur.csv` | `read_gp_practices` |
| 药房 / 配药机构（Dispensaries） | `edispensary.csv` | `read_dispensaries` |
| NHS 信托（NHS trusts） | `etr.csv` | `read_nhs_trusts` |
| 威尔士地方卫生委员会 | `wlhb.csv` | `read_local_health_boards` |
| Sub-ICB 机构（Sub-ICB locations） | `eccg.csv` | `read_sub_icb_locations` |
| NHS England 区域 | `eauth.csv` | `read_nhs_england_regions` |
| 初级保健网络（PCN） | `epcn.csv` | `read_primary_care_networks` |
| NHS 信托下属站点 | `ets.csv` | `read_nhs_trust_sites` |
| 威尔士地方卫生委员会下属站点 | `wlhbsite.csv` | `read_local_health_board_sites` |

站点读取函数需要 0.3.1 或更高版本。使用 `read_nhs_trust_sites_with_operators` 可保留 `ets.csv` 第 15 列中负责运营该站点的信托的 ODS 代码。威尔士的报表不含卫生委员会代码。仅凭站点代码的前缀无法可靠地确定运营机构。`read_gp_practices_with_settings` 还会按原样返回每个诊所的处方环境（prescribing setting），这样就能把没有旧版编号的角色（例如 `RO331`，PCC pharmacy）与空列区分开。

如果输入为空或只有空行，`read_nhs_england_regions` 返回空列表。如果有非空行但没有区域，则返回 `Error::NoRegions`。

`read_network_memberships` 从 `epcncorepartnerdetails.csv` 读取各全科诊所所属的网络。初级保健网络需要 0.2.0 或更高版本。

## ORD XML 与角色日期

自 0.3.1 版起，可为 `nhs-ods` 启用 `ord` 功能。先用 `_format=xml` 保存 XML，再用 `ord::read_search_codes` 读取一页搜索结果，或用 `ord::read_organisation` 读取单个机构的详细信息。两个函数均可离线使用。

使用 `has_operational_role_on` 配合 `nhs_ods::roles` 中的常量，可查询机构在指定日期是否承担威尔士地方卫生委员会（`RO142`）、威尔士卫生委员会站点（`RO148`）、苏格兰卫生委员会（`RO190`）、苏格兰全科诊所（`RO227`）或综合护理委员会（`RO318`）的角色。该方法同时检查机构和角色的实际运营期，包含起止两日。法定日期另行提供。

## FHIR R4 JSON

自 0.3.1 版起，为 `nhs-ods` 启用 `fhir` 功能即可离线读取已保存的 JSON。使用 `fhir::read_search` 读取一页搜索结果及下一页链接，或使用 `fhir::read_organisation` 读取单个机构及其角色。

读取器保留 `search.mode` 为 `match` 或未指定模式的机构，跳过标记为 `include` 的关联机构。

查询历史记录时，将机构及其所有角色分配（包括已失效的角色）的 CodeSystem `$lookup` 响应传给 `fhir::read_history`。每次查询都要指定 `property=*` 和相同的 `version`。使用 `History::check_against` 与完整的 Organization 资源进行比对，可发现遗漏的非主要角色。

## 用法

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

`lookup` 会去除代码两端的空白并转为大写。如果机构有关闭日期，或（对全科诊所而言）状态为已关闭、休眠或拟议，则视为已关闭。`lookup` 不知道今天的日期，因此会把将来的关闭日期视为已关闭。如需查询某一天（包括今天）的状态，请使用 `lookup_on(code, date)`，它把开业与关闭日期当天都算作开业。不是有效 ODS 代码的字符串返回 `Unknown`。ODS 导出文件由 NHS England Digital 依据开放政府许可（Open Government Licence）v3.0 发布。

## 测试

测试数据是虚构的。第一个验收测试加载一个全科诊所导出文件，查询一家仍在运营的诊所和一家已关闭的诊所，并将两者与未知代码区分开。

翻译： [العربية](../../../ar-001/topics/nhs-خدمة-بيانات-المؤسسات/), [Cymraeg](../../../cy-001/topics/nhs-gwasanaeth-data-sefydliadau/), [English](../../../en-001/topics/nhs-ods/), [हिन्दी](../../../hi-001/topics/nhs-संगठन-डेटा-सेवा/), [中文](../../../zh-001/topics/nhs-机构数据服务/)
