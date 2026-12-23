//! Lookup file: root `<LOOKUP>`. Narrative descriptions for codes used in the other files.

use crate::*;
use serde::{Deserialize, Serialize};

/// The lookup file.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct LookupFile {
    /// AMPP/VMPP combination pack indicator.
    #[serde(rename = "COMBINATION_PACK_IND", default)]
    pub combination_pack_ind: LookupTable,
    /// AMP/VMP combination product indicator.
    #[serde(rename = "COMBINATION_PROD_IND", default)]
    pub combination_prod_ind: LookupTable,
    /// VMP name basis.
    #[serde(rename = "BASIS_OF_NAME", default)]
    pub basis_of_name: LookupTable,
    /// VMP name change reason.
    #[serde(rename = "NAMECHANGE_REASON", default)]
    pub namechange_reason: LookupTable,
    /// VMP prescribing status.
    #[serde(rename = "VIRTUAL_PRODUCT_PRES_STATUS", default)]
    pub virtual_product_pres_status: LookupTable,
    /// Controlled drug category.
    #[serde(rename = "CONTROL_DRUG_CATEGORY", default)]
    pub control_drug_category: LookupTable,
    /// Licensing authority.
    #[serde(rename = "LICENSING_AUTHORITY", default)]
    pub licensing_authority: LookupTable,
    /// Units of measure (SNOMED CT codes).
    #[serde(rename = "UNIT_OF_MEASURE")]
    pub unit_of_measure: LookupTable,
    /// Formulations (SNOMED CT codes).
    #[serde(rename = "FORM", default)]
    pub form: LookupTable,
    /// Ontology form and route combinations.
    #[serde(rename = "ONT_FORM_ROUTE", default)]
    pub ont_form_route: LookupTable,
    /// Routes of administration (SNOMED CT codes).
    #[serde(rename = "ROUTE", default)]
    pub route: LookupTable,
    /// Drug Tariff payment categories.
    #[serde(rename = "DT_PAYMENT_CATEGORY", default)]
    pub dt_payment_category: LookupTable,
    /// Suppliers (SNOMED CT codes).
    #[serde(rename = "SUPPLIER")]
    pub supplier: LookupTable,
    /// Flavours.
    #[serde(rename = "FLAVOUR", default)]
    pub flavour: LookupTable,
    /// Colours.
    #[serde(rename = "COLOUR", default)]
    pub colour: LookupTable,
    /// Basis of strength.
    #[serde(rename = "BASIS_OF_STRNTH", default)]
    pub basis_of_strnth: LookupTable,
    /// Appliance reimbursement status.
    #[serde(rename = "REIMBURSEMENT_STATUS", default)]
    pub reimbursement_status: LookupTable,
    /// Special container indicator.
    #[serde(rename = "SPEC_CONT", default)]
    pub spec_cont: LookupTable,
    /// Discount not deducted indicator.
    #[serde(rename = "DND", default)]
    pub dnd: LookupTable,
    /// VMP non-availability status.
    #[serde(rename = "VIRTUAL_PRODUCT_NON_AVAIL", default)]
    pub virtual_product_non_avail: LookupTable,
    /// Discontinued indicator.
    #[serde(rename = "DISCONTINUED_IND", default)]
    pub discontinued_ind: LookupTable,
    /// Dose form indicator.
    #[serde(rename = "DF_INDICATOR", default)]
    pub df_indicator: LookupTable,
    /// Basis of AMPP price.
    #[serde(rename = "PRICE_BASIS", default)]
    pub price_basis: LookupTable,
    /// AMPP legal category.
    #[serde(rename = "LEGAL_CATEGORY", default)]
    pub legal_category: LookupTable,
    /// AMP availability restriction.
    #[serde(rename = "AVAILABILITY_RESTRICTION", default)]
    pub availability_restriction: LookupTable,
    /// Licensing authority change reason.
    #[serde(rename = "LICENSING_AUTHORITY_CHANGE_REASON", default)]
    pub licensing_authority_change_reason: LookupTable,
}

/// One lookup table.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct LookupTable {
    /// Code and description pairs.
    #[serde(rename = "INFO", default)]
    pub items: Vec<LookupInfo>,
}

impl LookupTable {
    /// Find the description for a code.
    pub fn description(&self, code: &str) -> Option<&str> {
        self.items
            .iter()
            .find(|i| i.code.0 == code)
            .map(|i| i.description.as_str())
    }
}

/// A code and its description.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LookupInfo {
    /// Code. A 4 digit code, or a SNOMED CT identifier for
    /// `UNIT_OF_MEASURE`, `FORM`, `ROUTE`, and `SUPPLIER`.
    #[serde(rename = "CD")]
    pub code: Code,
    /// Date the code applies from.
    #[serde(rename = "CDDT", default, deserialize_with = "crate::de::optional")]
    pub code_date: Option<Date>,
    /// Previous code.
    #[serde(rename = "CDPREV", default, deserialize_with = "crate::de::optional")]
    pub code_previous: Option<Code>,
    /// Invalidity flag (`SUPPLIER` only).
    #[serde(rename = "INVALID", default, deserialize_with = "crate::de::flag")]
    pub invalid: bool,
    /// Description.
    #[serde(rename = "DESC")]
    pub description: String,
}
