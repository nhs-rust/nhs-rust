//! Actual Medicinal Product Pack (AMPP) file: root `<ACTUAL_MEDICINAL_PROD_PACKS>`.

use crate::*;
use serde::{Deserialize, Serialize};

/// The AMPP file.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AmppFile {
    /// `<AMPPS>`
    #[serde(rename = "AMPPS")]
    pub ampps: Ampps,
    /// `<APPLIANCE_PACK_INFO>`
    #[serde(rename = "APPLIANCE_PACK_INFO", default)]
    pub appliance_pack_info: AppliancePackInfos,
    /// `<DRUG_PRODUCT_PRESCRIB_INFO>`
    #[serde(rename = "DRUG_PRODUCT_PRESCRIB_INFO", default)]
    pub prescribing_info: PrescribingInfos,
    /// `<MEDICINAL_PRODUCT_PRICE>`
    #[serde(rename = "MEDICINAL_PRODUCT_PRICE", default)]
    pub price_info: PriceInfos,
    /// `<REIMBURSEMENT_INFO>`
    #[serde(rename = "REIMBURSEMENT_INFO", default)]
    pub reimbursement_info: ReimbursementInfos,
    /// `<COMB_CONTENT>`
    #[serde(rename = "COMB_CONTENT", default)]
    pub combination_content: AmppCombinationContents,
}

/// Collection of AMPPs.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Ampps {
    /// Items.
    #[serde(rename = "AMPP")]
    pub items: Vec<Ampp>,
}

/// An Actual Medicinal Product Pack, such as "Panadol 500mg tablets (GSK) 32 tablet".
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Ampp {
    /// Identifier.
    #[serde(rename = "APPID")]
    pub id: AmppId,
    /// Invalidity flag.
    #[serde(rename = "INVALID", default, deserialize_with = "crate::de::flag")]
    pub invalid: bool,
    /// Name (max 774 characters).
    #[serde(rename = "NM")]
    pub name: String,
    /// Abbreviated name (max 60 characters).
    #[serde(rename = "ABBREVNM", default, deserialize_with = "crate::de::optional")]
    pub abbreviated_name: Option<String>,
    /// Parent VMPP.
    #[serde(rename = "VPPID")]
    pub vmpp_id: VmppId,
    /// Parent AMP.
    #[serde(rename = "APID")]
    pub amp_id: AmpId,
    /// Combination pack indicator (lookup `COMBINATION_PACK_IND`).
    #[serde(
        rename = "COMBPACKCD",
        default,
        deserialize_with = "crate::de::optional"
    )]
    pub combination_pack_code: Option<Code>,
    /// Legal category (lookup `LEGAL_CATEGORY`).
    #[serde(rename = "LEGAL_CATCD")]
    pub legal_category_code: Code,
    /// Sub pack information (max 30 characters).
    #[serde(rename = "SUBP", default, deserialize_with = "crate::de::optional")]
    pub sub_pack: Option<String>,
    /// Discontinued indicator (lookup `DISCONTINUED_IND`).
    #[serde(rename = "DISCCD", default, deserialize_with = "crate::de::optional")]
    pub discontinued_code: Option<Code>,
    /// Date of discontinuation.
    #[serde(rename = "DISCDT", default, deserialize_with = "crate::de::optional")]
    pub discontinued_date: Option<Date>,
}

/// Collection of appliance pack information.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AppliancePackInfos {
    /// Items.
    #[serde(rename = "PACK_INFO", default)]
    pub items: Vec<AppliancePackInfo>,
}

/// Appliance pack information for an AMPP.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AppliancePackInfo {
    /// AMPP.
    #[serde(rename = "APPID")]
    pub ampp_id: AmppId,
    /// Reimbursement status (lookup `REIMBURSEMENT_STATUS`).
    #[serde(rename = "REIMB_STATCD")]
    pub reimbursement_status_code: Code,
    /// Date the reimbursement status became effective.
    #[serde(
        rename = "REIMB_STATDT",
        default,
        deserialize_with = "crate::de::optional"
    )]
    pub reimbursement_status_date: Option<Date>,
    /// Previous reimbursement status (lookup `REIMBURSEMENT_STATUS`).
    #[serde(
        rename = "REIMB_STATPREVCD",
        default,
        deserialize_with = "crate::de::optional"
    )]
    pub reimbursement_status_previous_code: Option<Code>,
    /// Order number of pack within the Drug Tariff.
    #[serde(
        rename = "PACK_ORDER_NO",
        default,
        deserialize_with = "crate::de::optional"
    )]
    pub pack_order_number: Option<String>,
}

/// Collection of AMPP prescribing information.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PrescribingInfos {
    /// Items.
    #[serde(rename = "PRESCRIB_INFO", default)]
    pub items: Vec<PrescribingInfo>,
}

/// Prescribing information for an AMPP.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PrescribingInfo {
    /// AMPP.
    #[serde(rename = "APPID")]
    pub ampp_id: AmppId,
    /// Schedule 2.
    #[serde(rename = "SCHED_2", default, deserialize_with = "crate::de::flag")]
    pub schedule_2: bool,
    /// Advisory Committee on Borderline Substances.
    #[serde(rename = "ACBS", default, deserialize_with = "crate::de::flag")]
    pub acbs: bool,
    /// Personally administered.
    #[serde(rename = "PADM", default, deserialize_with = "crate::de::flag")]
    pub personally_administered: bool,
    /// FP10 MDA prescription.
    #[serde(rename = "FP10_MDA", default, deserialize_with = "crate::de::flag")]
    pub fp10_mda: bool,
    /// Schedule 1.
    #[serde(rename = "SCHED_1", default, deserialize_with = "crate::de::flag")]
    pub schedule_1: bool,
    /// Hospital.
    #[serde(rename = "HOSP", default, deserialize_with = "crate::de::flag")]
    pub hospital: bool,
    /// Nurse formulary.
    #[serde(rename = "NURSE_F", default, deserialize_with = "crate::de::flag")]
    pub nurse_formulary: bool,
    /// Nurse extended formulary (discontinued in 2006; no longer populated).
    #[serde(rename = "ENURSE_F", default, deserialize_with = "crate::de::flag")]
    pub nurse_extended_formulary: bool,
    /// Dental formulary.
    #[serde(rename = "DENT_F", default, deserialize_with = "crate::de::flag")]
    pub dental_formulary: bool,
}

/// Collection of AMPP prices.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PriceInfos {
    /// Items.
    #[serde(rename = "PRICE_INFO", default)]
    pub items: Vec<PriceInfo>,
}

/// Price of an AMPP.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PriceInfo {
    /// AMPP.
    #[serde(rename = "APPID")]
    pub ampp_id: AmppId,
    /// Price, in pence.
    #[serde(rename = "PRICE", default, deserialize_with = "crate::de::optional")]
    pub price: Option<u64>,
    /// Date of price validity.
    #[serde(rename = "PRICEDT", default, deserialize_with = "crate::de::optional")]
    pub price_date: Option<Date>,
    /// Price before the change date, in pence.
    #[serde(
        rename = "PRICE_PREV",
        default,
        deserialize_with = "crate::de::optional"
    )]
    pub price_previous: Option<u64>,
    /// Basis of price (lookup `PRICE_BASIS`).
    #[serde(rename = "PRICE_BASISCD")]
    pub price_basis_code: Code,
}

/// Collection of AMPP reimbursement information.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ReimbursementInfos {
    /// Items.
    #[serde(rename = "REIMB_INFO", default)]
    pub items: Vec<ReimbursementInfo>,
}

/// Reimbursement information for an AMPP.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReimbursementInfo {
    /// AMPP.
    #[serde(rename = "APPID")]
    pub ampp_id: AmppId,
    /// Prescription charges.
    #[serde(rename = "PX_CHRGS", default, deserialize_with = "crate::de::optional")]
    pub prescription_charges: Option<u8>,
    /// Dispensing fees.
    #[serde(
        rename = "DISP_FEES",
        default,
        deserialize_with = "crate::de::optional"
    )]
    pub dispensing_fees: Option<u8>,
    /// Broken bulk.
    #[serde(rename = "BB", default, deserialize_with = "crate::de::flag")]
    pub broken_bulk: bool,
    /// Limited stability (no longer populated).
    #[serde(rename = "LTD_STAB", default, deserialize_with = "crate::de::flag")]
    pub limited_stability: bool,
    /// Calendar pack.
    #[serde(rename = "CAL_PACK", default, deserialize_with = "crate::de::flag")]
    pub calendar_pack: bool,
    /// Special container (lookup `SPEC_CONT`).
    #[serde(
        rename = "SPEC_CONTCD",
        default,
        deserialize_with = "crate::de::optional"
    )]
    pub special_container_code: Option<Code>,
    /// Discount not deducted (lookup `DND`).
    #[serde(rename = "DND", default, deserialize_with = "crate::de::optional")]
    pub discount_not_deducted_code: Option<Code>,
    /// FP34D prescription item.
    #[serde(rename = "FP34D", default, deserialize_with = "crate::de::flag")]
    pub fp34d: bool,
}

/// Collection of AMPP combination pack pairs.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AmppCombinationContents {
    /// Items.
    #[serde(rename = "CCONTENT", default)]
    pub items: Vec<AmppCombinationContent>,
}

/// An AMPP combination pack parent and child.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AmppCombinationContent {
    /// Parent pack.
    #[serde(rename = "PRNTAPPID")]
    pub parent: AmppId,
    /// Child (sub) pack.
    #[serde(rename = "CHLDAPPID")]
    pub child: AmppId,
}
