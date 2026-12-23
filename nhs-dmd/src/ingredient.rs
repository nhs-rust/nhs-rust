//! Ingredient file: root `<INGREDIENT_SUBSTANCES>`.

use crate::*;
use serde::{Deserialize, Serialize};

/// The ingredient file.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct IngredientFile {
    /// Every ingredient.
    #[serde(rename = "ING")]
    pub items: Vec<Ingredient>,
}

/// An ingredient substance.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Ingredient {
    /// Identifier.
    #[serde(rename = "ISID")]
    pub id: IngredientId,
    /// Date the identifier became valid.
    #[serde(rename = "ISIDDT", default, deserialize_with = "crate::de::optional")]
    pub id_date: Option<Date>,
    /// Previous identifier.
    #[serde(rename = "ISIDPREV", default, deserialize_with = "crate::de::optional")]
    pub id_previous: Option<IngredientId>,
    /// Invalidity flag.
    #[serde(rename = "INVALID", default, deserialize_with = "crate::de::flag")]
    pub invalid: bool,
    /// Name (max 255 characters).
    #[serde(rename = "NM")]
    pub name: String,
}
