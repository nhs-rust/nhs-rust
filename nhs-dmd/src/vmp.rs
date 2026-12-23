//! Virtual Medicinal Product (VMP) file: root `<VIRTUAL_MED_PRODUCTS>`.

use crate::*;
use serde::{Deserialize, Serialize};

/// The VMP file.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct VmpFile {
    /// `<VMPS>`
    #[serde(rename = "VMPS")]
    pub vmps: Vmps,
    /// `<VIRTUAL_PRODUCT_INGREDIENT>`
    #[serde(rename = "VIRTUAL_PRODUCT_INGREDIENT", default)]
    pub ingredients: VirtualProductIngredients,
    /// `<ONT_DRUG_FORM>`
    #[serde(rename = "ONT_DRUG_FORM", default)]
    pub ontology_forms: OntologyDrugForms,
    /// `<DRUG_FORM>`
    #[serde(rename = "DRUG_FORM", default)]
    pub drug_forms: DrugForms,
    /// `<DRUG_ROUTE>`
    #[serde(rename = "DRUG_ROUTE", default)]
    pub drug_routes: DrugRoutes,
    /// `<CONTROL_DRUG_INFO>`
    #[serde(rename = "CONTROL_DRUG_INFO", default)]
    pub control_drug_info: ControlDrugInfos,
}

/// Collection of VMPs.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Vmps {
    /// Items.
    #[serde(rename = "VMP")]
    pub items: Vec<Vmp>,
}

/// A Virtual Medicinal Product: a generic product, such as "Paracetamol 500mg tablets".
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Vmp {
    /// Identifier.
    #[serde(rename = "VPID")]
    pub id: VmpId,
    /// Date the identifier became valid.
    #[serde(rename = "VPIDDT", default, deserialize_with = "crate::de::optional")]
    pub id_date: Option<Date>,
    /// Previous identifier.
    #[serde(rename = "VPIDPREV", default, deserialize_with = "crate::de::optional")]
    pub id_previous: Option<VmpId>,
    /// Parent VTM.
    #[serde(rename = "VTMID", default, deserialize_with = "crate::de::optional")]
    pub vtm_id: Option<VtmId>,
    /// Invalidity flag.
    #[serde(rename = "INVALID", default, deserialize_with = "crate::de::flag")]
    pub invalid: bool,
    /// Name (max 255 characters).
    #[serde(rename = "NM")]
    pub name: String,
    /// Abbreviated name (max 60 characters).
    #[serde(rename = "ABBREVNM", default, deserialize_with = "crate::de::optional")]
    pub abbreviated_name: Option<String>,
    /// Basis of preferred name (lookup `BASIS_OF_NAME`).
    #[serde(rename = "BASISCD")]
    pub basis_code: Code,
    /// Date of name applicability.
    #[serde(rename = "NMDT", default, deserialize_with = "crate::de::optional")]
    pub name_date: Option<Date>,
    /// Previous name.
    #[serde(rename = "NMPREV", default, deserialize_with = "crate::de::optional")]
    pub name_previous: Option<String>,
    /// Basis of previous name (lookup `BASIS_OF_NAME`).
    #[serde(
        rename = "BASIS_PREVCD",
        default,
        deserialize_with = "crate::de::optional"
    )]
    pub basis_previous_code: Option<Code>,
    /// Reason for name change (lookup `NAMECHANGE_REASON`).
    #[serde(
        rename = "NMCHANGECD",
        default,
        deserialize_with = "crate::de::optional"
    )]
    pub name_change_code: Option<Code>,
    /// Combination product indicator (lookup `COMBINATION_PROD_IND`).
    #[serde(
        rename = "COMBPRODCD",
        default,
        deserialize_with = "crate::de::optional"
    )]
    pub combination_product_code: Option<Code>,
    /// Prescribing status (lookup `VIRTUAL_PRODUCT_PRES_STATUS`).
    #[serde(rename = "PRES_STATCD")]
    pub prescribing_status_code: Code,
    /// Sugar free.
    #[serde(rename = "SUG_F", default, deserialize_with = "crate::de::flag")]
    pub sugar_free: bool,
    /// Gluten free.
    #[serde(rename = "GLU_F", default, deserialize_with = "crate::de::flag")]
    pub gluten_free: bool,
    /// Preservative free.
    #[serde(rename = "PRES_F", default, deserialize_with = "crate::de::flag")]
    pub preservative_free: bool,
    /// CFC free.
    #[serde(rename = "CFC_F", default, deserialize_with = "crate::de::flag")]
    pub cfc_free: bool,
    /// Non-availability indicator (lookup `VIRTUAL_PRODUCT_NON_AVAIL`).
    #[serde(
        rename = "NON_AVAILCD",
        default,
        deserialize_with = "crate::de::optional"
    )]
    pub non_availability_code: Option<Code>,
    /// Non-availability status date.
    #[serde(
        rename = "NON_AVAILDT",
        default,
        deserialize_with = "crate::de::optional"
    )]
    pub non_availability_date: Option<Date>,
    /// Dose form indicator (lookup `DF_INDICATOR`).
    #[serde(rename = "DF_INDCD", default, deserialize_with = "crate::de::optional")]
    pub dose_form_indicator_code: Option<Code>,
    /// Unit dose form size.
    #[serde(rename = "UDFS", default, deserialize_with = "crate::de::optional")]
    pub unit_dose_form_size: Option<Decimal>,
    /// Unit dose form units.
    #[serde(
        rename = "UDFS_UOMCD",
        default,
        deserialize_with = "crate::de::optional"
    )]
    pub unit_dose_form_size_uom: Option<UnitOfMeasureId>,
    /// Unit dose unit of measure.
    #[serde(
        rename = "UNIT_DOSE_UOMCD",
        default,
        deserialize_with = "crate::de::optional"
    )]
    pub unit_dose_uom: Option<UnitOfMeasureId>,
}

/// Collection of VMP ingredients.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct VirtualProductIngredients {
    /// Items.
    #[serde(rename = "VPI", default)]
    pub items: Vec<VirtualProductIngredient>,
}

/// A VMP to ingredient relationship, with strength.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VirtualProductIngredient {
    /// VMP.
    #[serde(rename = "VPID")]
    pub vmp_id: VmpId,
    /// Ingredient substance.
    #[serde(rename = "ISID")]
    pub ingredient_id: IngredientId,
    /// Basis of pharmaceutical strength (lookup `BASIS_OF_STRNTH`).
    #[serde(
        rename = "BASIS_STRNTCD",
        default,
        deserialize_with = "crate::de::optional"
    )]
    pub basis_of_strength_code: Option<Code>,
    /// Basis of strength substance.
    #[serde(rename = "BS_SUBID", default, deserialize_with = "crate::de::optional")]
    pub basis_of_strength_substance_id: Option<IngredientId>,
    /// Strength numerator value.
    #[serde(
        rename = "STRNT_NMRTR_VAL",
        default,
        deserialize_with = "crate::de::optional"
    )]
    pub strength_numerator_value: Option<Decimal>,
    /// Strength numerator unit.
    #[serde(
        rename = "STRNT_NMRTR_UOMCD",
        default,
        deserialize_with = "crate::de::optional"
    )]
    pub strength_numerator_uom: Option<UnitOfMeasureId>,
    /// Strength denominator value.
    #[serde(
        rename = "STRNT_DNMTR_VAL",
        default,
        deserialize_with = "crate::de::optional"
    )]
    pub strength_denominator_value: Option<Decimal>,
    /// Strength denominator unit.
    #[serde(
        rename = "STRNT_DNMTR_UOMCD",
        default,
        deserialize_with = "crate::de::optional"
    )]
    pub strength_denominator_uom: Option<UnitOfMeasureId>,
}

/// Collection of VMP ontology form and route links.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct OntologyDrugForms {
    /// Items.
    #[serde(rename = "ONT", default)]
    pub items: Vec<OntologyDrugForm>,
}

/// A VMP to ontology form and route link.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OntologyDrugForm {
    /// VMP.
    #[serde(rename = "VPID")]
    pub vmp_id: VmpId,
    /// Form and route (lookup `ONT_FORM_ROUTE`).
    #[serde(rename = "FORMCD")]
    pub form_route_code: Code,
}

/// Collection of VMP formulations.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct DrugForms {
    /// Items.
    #[serde(rename = "DFORM", default)]
    pub items: Vec<DrugForm>,
}

/// A VMP to formulation link.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DrugForm {
    /// VMP.
    #[serde(rename = "VPID")]
    pub vmp_id: VmpId,
    /// Formulation (lookup `FORM`).
    #[serde(rename = "FORMCD")]
    pub form_id: FormId,
}

/// Collection of VMP routes.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct DrugRoutes {
    /// Items.
    #[serde(rename = "DROUTE", default)]
    pub items: Vec<DrugRoute>,
}

/// A VMP to route link.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DrugRoute {
    /// VMP.
    #[serde(rename = "VPID")]
    pub vmp_id: VmpId,
    /// Route (lookup `ROUTE`).
    #[serde(rename = "ROUTECD")]
    pub route_id: RouteId,
}

/// Collection of VMP controlled drug information.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ControlDrugInfos {
    /// Items.
    #[serde(rename = "CONTROL_INFO", default)]
    pub items: Vec<ControlDrugInfo>,
}

/// Controlled drug information for a VMP.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ControlDrugInfo {
    /// VMP.
    #[serde(rename = "VPID")]
    pub vmp_id: VmpId,
    /// Controlled drug category (lookup `CONTROL_DRUG_CATEGORY`).
    #[serde(rename = "CATCD")]
    pub category_code: Code,
    /// Date of applicability.
    #[serde(rename = "CATDT", default, deserialize_with = "crate::de::optional")]
    pub category_date: Option<Date>,
    /// Previous category (lookup `CONTROL_DRUG_CATEGORY`).
    #[serde(
        rename = "CAT_PREVCD",
        default,
        deserialize_with = "crate::de::optional"
    )]
    pub category_previous_code: Option<Code>,
}
