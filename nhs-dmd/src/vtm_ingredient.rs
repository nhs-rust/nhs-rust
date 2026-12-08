//! Supplementary VTM ingredient file: root `<VTM_INGREDIENTS>`.

use crate::*;
use serde::{Deserialize, Serialize};

/// The VTM ingredient file.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct VtmIngredientFile {
    /// Every VTM to ingredient link.
    #[serde(rename = "VTM_ING", default)]
    pub items: Vec<VtmIngredient>,
}

/// A VTM to ingredient link.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VtmIngredient {
    /// VTM.
    #[serde(rename = "VTMID")]
    pub vtm_id: VtmId,
    /// Ingredient.
    #[serde(rename = "ISID")]
    pub ingredient_id: IngredientId,
}
