//! Virtual Medicinal Product Pack (VMPP) file: root `<VIRTUAL_MED_PRODUCT_PACK>`.

use crate::*;
use serde::{Deserialize, Serialize};

/// The VMPP file.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct VmppFile {
    /// `<VMPPS>`
    #[serde(rename = "VMPPS")]
    pub vmpps: Vmpps,
    /// `<DRUG_TARIFF_INFO>`
    #[serde(rename = "DRUG_TARIFF_INFO", default)]
    pub drug_tariff_info: DrugTariffInfos,
    /// `<COMB_CONTENT>`
    #[serde(rename = "COMB_CONTENT", default)]
    pub combination_content: VmppCombinationContents,
}

/// Collection of VMPPs.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Vmpps {
    /// Items.
    #[serde(rename = "VMPP")]
    pub items: Vec<Vmpp>,
}

/// A Virtual Medicinal Product Pack, such as "Paracetamol 500mg tablets 32 tablet".
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Vmpp {
    /// Identifier.
    #[serde(rename = "VPPID")]
    pub id: VmppId,
    /// Invalidity flag.
    #[serde(rename = "INVALID", default, deserialize_with = "crate::de::flag")]
    pub invalid: bool,
    /// Name (max 420 characters).
    #[serde(rename = "NM")]
    pub name: String,
    /// Parent VMP.
    #[serde(rename = "VPID")]
    pub vmp_id: VmpId,
    /// Quantity value.
    #[serde(rename = "QTYVAL", default, deserialize_with = "crate::de::optional")]
    pub quantity_value: Option<Decimal>,
    /// Quantity unit.
    #[serde(
        rename = "QTY_UOMCD",
        default,
        deserialize_with = "crate::de::optional"
    )]
    pub quantity_uom: Option<UnitOfMeasureId>,
    /// Combination pack indicator (lookup `COMBINATION_PACK_IND`).
    #[serde(
        rename = "COMBPACKCD",
        default,
        deserialize_with = "crate::de::optional"
    )]
    pub combination_pack_code: Option<Code>,
}

/// Collection of VMPP Drug Tariff information.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct DrugTariffInfos {
    /// Items.
    #[serde(rename = "DTINFO", default)]
    pub items: Vec<DrugTariffInfo>,
}

/// Drug Tariff information for a VMPP.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DrugTariffInfo {
    /// VMPP.
    #[serde(rename = "VPPID")]
    pub vmpp_id: VmppId,
    /// Drug Tariff payment category (lookup `DT_PAYMENT_CATEGORY`).
    #[serde(rename = "PAY_CATCD")]
    pub payment_category_code: Code,
    /// Drug Tariff price, in pence.
    #[serde(rename = "PRICE", default, deserialize_with = "crate::de::optional")]
    pub price: Option<u64>,
    /// Date from which the price applies.
    #[serde(rename = "DT", default, deserialize_with = "crate::de::optional")]
    pub date: Option<Date>,
    /// Previous price, in pence.
    #[serde(
        rename = "PREVPRICE",
        default,
        deserialize_with = "crate::de::optional"
    )]
    pub price_previous: Option<u64>,
}

/// Collection of VMPP combination pack pairs.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct VmppCombinationContents {
    /// Items.
    #[serde(rename = "CCONTENT", default)]
    pub items: Vec<VmppCombinationContent>,
}

/// A VMPP combination pack parent and child.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VmppCombinationContent {
    /// Parent pack.
    #[serde(rename = "PRNTVPPID")]
    pub parent: VmppId,
    /// Child (constituent) pack.
    #[serde(rename = "CHLDVPPID")]
    pub child: VmppId,
}
