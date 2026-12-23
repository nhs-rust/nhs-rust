//! Actual Medicinal Product (AMP) file: root `<ACTUAL_MEDICINAL_PRODUCTS>`.

use crate::*;
use serde::{Deserialize, Serialize};

/// The AMP file.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AmpFile {
    /// `<AMPS>`
    #[serde(rename = "AMPS")]
    pub amps: Amps,
    /// `<AP_INGREDIENT>` (excipients; no longer populated by NHSBSA).
    #[serde(rename = "AP_INGREDIENT", default)]
    pub ingredients: ActualProductIngredients,
    /// `<LICENSED_ROUTE>`
    #[serde(rename = "LICENSED_ROUTE", default)]
    pub licensed_routes: LicensedRoutes,
    /// `<AP_INFORMATION>`
    #[serde(rename = "AP_INFORMATION", default)]
    pub appliance_info: ApplianceInfos,
}

/// Collection of AMPs.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Amps {
    /// Items.
    #[serde(rename = "AMP")]
    pub items: Vec<Amp>,
}

/// An Actual Medicinal Product: a branded or supplier product, such as "Panadol 500mg tablets (GSK)".
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Amp {
    /// Identifier.
    #[serde(rename = "APID")]
    pub id: AmpId,
    /// Invalidity flag.
    #[serde(rename = "INVALID", default, deserialize_with = "crate::de::flag")]
    pub invalid: bool,
    /// Parent VMP.
    #[serde(rename = "VPID")]
    pub vmp_id: VmpId,
    /// Name (max 255 characters).
    #[serde(rename = "NM")]
    pub name: String,
    /// Abbreviated name (max 60 characters).
    #[serde(rename = "ABBREVNM", default, deserialize_with = "crate::de::optional")]
    pub abbreviated_name: Option<String>,
    /// Description (max 700 characters).
    #[serde(rename = "DESC")]
    pub description: String,
    /// Date of name applicability.
    #[serde(rename = "NMDT", default, deserialize_with = "crate::de::optional")]
    pub name_date: Option<Date>,
    /// Previous name.
    #[serde(rename = "NM_PREV", default, deserialize_with = "crate::de::optional")]
    pub name_previous: Option<String>,
    /// Supplier (lookup `SUPPLIER`).
    #[serde(rename = "SUPPCD")]
    pub supplier_id: SupplierId,
    /// Current licensing authority (lookup `LICENSING_AUTHORITY`).
    #[serde(rename = "LIC_AUTHCD")]
    pub licensing_authority_code: Code,
    /// Previous licensing authority (lookup `LICENSING_AUTHORITY`).
    #[serde(
        rename = "LIC_AUTH_PREVCD",
        default,
        deserialize_with = "crate::de::optional"
    )]
    pub licensing_authority_previous_code: Option<Code>,
    /// Reason for change of licensing authority (lookup `LICENSING_AUTHORITY_CHANGE_REASON`).
    #[serde(
        rename = "LIC_AUTHCHANGECD",
        default,
        deserialize_with = "crate::de::optional"
    )]
    pub licensing_authority_change_code: Option<Code>,
    /// Date of change of licensing authority.
    #[serde(
        rename = "LIC_AUTHCHANGEDT",
        default,
        deserialize_with = "crate::de::optional"
    )]
    pub licensing_authority_change_date: Option<Date>,
    /// Combination product indicator (lookup `COMBINATION_PROD_IND`).
    #[serde(
        rename = "COMBPRODCD",
        default,
        deserialize_with = "crate::de::optional"
    )]
    pub combination_product_code: Option<Code>,
    /// Flavour (lookup `FLAVOUR`).
    #[serde(
        rename = "FLAVOURCD",
        default,
        deserialize_with = "crate::de::optional"
    )]
    pub flavour_code: Option<Code>,
    /// EMA additional monitoring.
    #[serde(rename = "EMA", default, deserialize_with = "crate::de::flag")]
    pub ema_additional_monitoring: bool,
    /// Parallel import.
    #[serde(
        rename = "PARALLEL_IMPORT",
        default,
        deserialize_with = "crate::de::flag"
    )]
    pub parallel_import: bool,
    /// Restrictions on availability (lookup `AVAILABILITY_RESTRICTION`).
    #[serde(rename = "AVAIL_RESTRICTCD")]
    pub availability_restriction_code: Code,
}

/// Collection of AMP excipients.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ActualProductIngredients {
    /// Items.
    #[serde(rename = "AP_ING", default)]
    pub items: Vec<ActualProductIngredient>,
}

/// An AMP excipient.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActualProductIngredient {
    /// AMP.
    #[serde(rename = "APID")]
    pub amp_id: AmpId,
    /// Ingredient substance.
    #[serde(rename = "ISID")]
    pub ingredient_id: IngredientId,
    /// Strength value.
    #[serde(rename = "STRNTH", default, deserialize_with = "crate::de::optional")]
    pub strength: Option<Decimal>,
    /// Strength unit.
    #[serde(rename = "UOMCD", default, deserialize_with = "crate::de::optional")]
    pub strength_uom: Option<UnitOfMeasureId>,
}

/// Collection of AMP licensed routes.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct LicensedRoutes {
    /// Items.
    #[serde(rename = "LIC_ROUTE", default)]
    pub items: Vec<LicensedRoute>,
}

/// An AMP licensed route.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LicensedRoute {
    /// AMP.
    #[serde(rename = "APID")]
    pub amp_id: AmpId,
    /// Route (lookup `ROUTE`).
    #[serde(rename = "ROUTECD")]
    pub route_id: RouteId,
}

/// Collection of appliance product information.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ApplianceInfos {
    /// Items.
    #[serde(rename = "AP_INFO", default)]
    pub items: Vec<ApplianceInfo>,
}

/// Appliance product information for an AMP.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ApplianceInfo {
    /// AMP.
    #[serde(rename = "APID")]
    pub amp_id: AmpId,
    /// Size or weight.
    #[serde(
        rename = "SZ_WEIGHT",
        default,
        deserialize_with = "crate::de::optional"
    )]
    pub size_weight: Option<String>,
    /// Colour (lookup `COLOUR`).
    #[serde(rename = "COLOURCD", default, deserialize_with = "crate::de::optional")]
    pub colour_code: Option<Code>,
    /// Order number of product within the Drug Tariff.
    #[serde(
        rename = "PROD_ORDER_NO",
        default,
        deserialize_with = "crate::de::optional"
    )]
    pub product_order_number: Option<String>,
}
