//! Supplementary Trade Family file: root `<TRADE_FAMILY>`. Added in specification version 5.0 (July 2026).

use crate::*;
use serde::{Deserialize, Serialize};

/// The Trade Family file.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TradeFamilyFile {
    /// `<TFS>`
    #[serde(rename = "TFS", default)]
    pub trade_families: TradeFamilies,
    /// `<TFGS>`
    #[serde(rename = "TFGS", default)]
    pub trade_family_groups: TradeFamilyGroups,
    /// `<TF_AMPS>`
    #[serde(rename = "TF_AMPS", default)]
    pub amps: TradeFamilyAmps,
}

/// Collection of Trade Families.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TradeFamilies {
    /// Items.
    #[serde(rename = "TF", default)]
    pub items: Vec<TradeFamily>,
}

/// A Trade Family: a brand name grouping of AMPs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TradeFamily {
    /// Identifier.
    #[serde(rename = "TFID")]
    pub id: TradeFamilyId,
    /// Date the identifier became valid.
    #[serde(rename = "TFIDDT", default, deserialize_with = "crate::de::optional")]
    pub id_date: Option<Date>,
    /// Previous identifier.
    #[serde(rename = "TFIDPREV", default, deserialize_with = "crate::de::optional")]
    pub id_previous: Option<TradeFamilyId>,
    /// Trade Family Group.
    #[serde(rename = "TFGID", default, deserialize_with = "crate::de::optional")]
    pub group_id: Option<TradeFamilyGroupId>,
    /// Invalidity flag.
    #[serde(rename = "INVALID", default, deserialize_with = "crate::de::flag")]
    pub invalid: bool,
    /// Name (max 255 characters).
    #[serde(rename = "NM")]
    pub name: String,
    /// Date of name applicability.
    #[serde(rename = "NMDT", default, deserialize_with = "crate::de::optional")]
    pub name_date: Option<Date>,
    /// Previous name.
    #[serde(rename = "NMPREV", default, deserialize_with = "crate::de::optional")]
    pub name_previous: Option<String>,
}

/// Collection of Trade Family Groups.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TradeFamilyGroups {
    /// Items.
    #[serde(rename = "TFG", default)]
    pub items: Vec<TradeFamilyGroup>,
}

/// A Trade Family Group.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TradeFamilyGroup {
    /// Identifier.
    #[serde(rename = "TFGID")]
    pub id: TradeFamilyGroupId,
    /// Date the identifier became valid.
    #[serde(rename = "TFGIDDT", default, deserialize_with = "crate::de::optional")]
    pub id_date: Option<Date>,
    /// Previous identifier.
    #[serde(
        rename = "TFGIDPREV",
        default,
        deserialize_with = "crate::de::optional"
    )]
    pub id_previous: Option<TradeFamilyGroupId>,
    /// Invalidity flag.
    #[serde(rename = "INVALID", default, deserialize_with = "crate::de::flag")]
    pub invalid: bool,
    /// Name (max 255 characters).
    #[serde(rename = "NM")]
    pub name: String,
    /// Date of name applicability.
    #[serde(rename = "NMDT", default, deserialize_with = "crate::de::optional")]
    pub name_date: Option<Date>,
    /// Previous name.
    #[serde(rename = "NMPREV", default, deserialize_with = "crate::de::optional")]
    pub name_previous: Option<String>,
}

/// Collection of Trade Family to AMP links.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TradeFamilyAmps {
    /// Items.
    #[serde(rename = "TF_AMP", default)]
    pub items: Vec<TradeFamilyAmp>,
}

/// A Trade Family to AMP link.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TradeFamilyAmp {
    /// Trade Family.
    #[serde(rename = "TFID")]
    pub trade_family_id: TradeFamilyId,
    /// AMP.
    #[serde(rename = "APID")]
    pub amp_id: AmpId,
}
