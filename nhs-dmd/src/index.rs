//! Zero-copy hash indexes over a loaded [`Release`].

use crate::{
    AmpId, AmppId, Date, IngredientId, Release, VmpId, VmppId, VtmId, amp::Amp, ampp::Ampp,
    bnf::BnfVmp, gtin::Gtin, history::History, ingredient::Ingredient, vmp::Vmp, vmpp::Vmpp,
    vtm::Vtm,
};
use std::collections::{HashMap, HashSet};
use std::hash::Hash;

/// Any main dm+d concept or ingredient substance, borrowed from a [`Release`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Concept<'a> {
    /// Virtual Therapeutic Moiety (`VTM`).
    Vtm(&'a Vtm),
    /// Virtual Medicinal Product (`VMP`).
    Vmp(&'a Vmp),
    /// Actual Medicinal Product (`AMP`).
    Amp(&'a Amp),
    /// Virtual Medicinal Product Pack (`VMPP`).
    Vmpp(&'a Vmpp),
    /// Actual Medicinal Product Pack (`AMPP`).
    Ampp(&'a Ampp),
    /// Ingredient substance (`ING`).
    Ingredient(&'a Ingredient),
}

impl<'a> Concept<'a> {
    /// The SNOMED CT identifier as a raw `u64`.
    pub fn id(self) -> u64 {
        match self {
            Self::Vtm(v) => v.id.0,
            Self::Vmp(v) => v.id.0,
            Self::Amp(v) => v.id.0,
            Self::Vmpp(v) => v.id.0,
            Self::Ampp(v) => v.id.0,
            Self::Ingredient(v) => v.id.0,
        }
    }

    /// The preferred name (`NM`).
    pub fn name(self) -> &'a str {
        match self {
            Self::Vtm(v) => &v.name,
            Self::Vmp(v) => &v.name,
            Self::Amp(v) => &v.name,
            Self::Vmpp(v) => &v.name,
            Self::Ampp(v) => &v.name,
            Self::Ingredient(v) => &v.name,
        }
    }

    /// The short concept kind name (`"VTM"`, `"VMP"`, `"AMP"`, `"VMPP"`, `"AMPP"`, or `"Ingredient"`).
    pub fn kind_name(self) -> &'static str {
        match self {
            Self::Vtm(_) => "VTM",
            Self::Vmp(_) => "VMP",
            Self::Amp(_) => "AMP",
            Self::Vmpp(_) => "VMPP",
            Self::Ampp(_) => "AMPP",
            Self::Ingredient(_) => "Ingredient",
        }
    }

    /// True if the concept's `INVALID` flag is set.
    pub fn is_invalid(self) -> bool {
        match self {
            Self::Vtm(v) => v.invalid,
            Self::Vmp(v) => v.invalid,
            Self::Amp(v) => v.invalid,
            Self::Vmpp(v) => v.invalid,
            Self::Ampp(v) => v.invalid,
            Self::Ingredient(v) => v.invalid,
        }
    }

    /// The associated parent [`Vmp`], traversing `AMPP -> AMP -> VMP` or `VMPP -> VMP`.
    ///
    /// Returns `None` for [`Concept::Vtm`] and [`Concept::Ingredient`].
    pub fn vmp(self, index: &Index<'a>) -> Option<&'a Vmp> {
        match self {
            Self::Vmp(v) => Some(v),
            Self::Amp(a) => index.vmp(a.vmp_id),
            Self::Vmpp(p) => index.vmp(p.vmp_id),
            Self::Ampp(p) => index.amp(p.amp_id).and_then(|a| index.vmp(a.vmp_id)),
            Self::Vtm(_) | Self::Ingredient(_) => None,
        }
    }

    /// The associated root [`Vtm`], traversing from any product or pack through its [`Vmp`].
    ///
    /// Returns `None` for [`Concept::Ingredient`] or if the `VMP` has no parent `VTM`.
    pub fn vtm(self, index: &Index<'a>) -> Option<&'a Vtm> {
        match self {
            Self::Vtm(v) => Some(v),
            Self::Ingredient(_) => None,
            other => other
                .vmp(index)
                .and_then(|v| v.vtm_id)
                .and_then(|id| index.vtm(id)),
        }
    }
}

/// Hash indexes over a [`Release`]. Finding a key takes expected O(1) time.
/// GTIN and BNF lookups process k matching records in expected O(k) time.
#[derive(Debug, Clone)]
pub struct Index<'a> {
    vtms: HashMap<VtmId, &'a Vtm>,
    vmps: HashMap<VmpId, &'a Vmp>,
    amps: HashMap<AmpId, &'a Amp>,
    vmpps: HashMap<VmppId, &'a Vmpp>,
    ampps: HashMap<AmppId, &'a Ampp>,
    ingredients: HashMap<IngredientId, &'a Ingredient>,
    prev_vtms: HashMap<VtmId, &'a Vtm>,
    prev_vmps: HashMap<VmpId, &'a Vmp>,
    prev_ingredients: HashMap<IngredientId, &'a Ingredient>,
    gtins: HashMap<&'a str, Vec<(&'a Ampp, &'a Gtin)>>,
    bnf_by_vmp: HashMap<VmpId, &'a BnfVmp>,
    vmps_by_bnf: HashMap<&'a str, Vec<&'a Vmp>>,
}

impl<'a> Index<'a> {
    /// Build hash indexes borrowing every concept, historic mapping, GTIN, and BNF entry from `release`.
    pub fn new(release: &'a Release) -> Self {
        let vtms: HashMap<VtmId, &'a Vtm> = release.vtm.items.iter().map(|v| (v.id, v)).collect();
        let vmps: HashMap<VmpId, &'a Vmp> =
            release.vmp.vmps.items.iter().map(|v| (v.id, v)).collect();
        let amps: HashMap<AmpId, &'a Amp> =
            release.amp.amps.items.iter().map(|a| (a.id, a)).collect();
        let vmpps: HashMap<VmppId, &'a Vmpp> =
            release.vmpp.vmpps.items.iter().map(|p| (p.id, p)).collect();
        let ampps: HashMap<AmppId, &'a Ampp> =
            release.ampp.ampps.items.iter().map(|p| (p.id, p)).collect();
        let ingredients: HashMap<IngredientId, &'a Ingredient> =
            release.ingredient.items.iter().map(|i| (i.id, i)).collect();

        let mut prev_vtms: HashMap<VtmId, &'a Vtm> = release
            .vtm
            .items
            .iter()
            .filter_map(|v| v.id_previous.map(|prev| (prev, v)))
            .collect();
        let mut prev_vmps: HashMap<VmpId, &'a Vmp> = release
            .vmp
            .vmps
            .items
            .iter()
            .filter_map(|v| v.id_previous.map(|prev| (prev, v)))
            .collect();
        let mut prev_ingredients: HashMap<IngredientId, &'a Ingredient> = release
            .ingredient
            .items
            .iter()
            .filter_map(|i| i.id_previous.map(|prev| (prev, i)))
            .collect();

        if let Some(history) = &release.history {
            follow_history(&history.vtms, &vtms, &mut prev_vtms);
            follow_history(&history.vmps, &vmps, &mut prev_vmps);
            follow_history(&history.ingredients, &ingredients, &mut prev_ingredients);
        }

        let mut gtins: HashMap<&'a str, Vec<(&'a Ampp, &'a Gtin)>> = HashMap::new();
        if let Some(gtin_file) = &release.gtin {
            for item in &gtin_file.ampps.items {
                if let Some(&ampp) = ampps.get(&item.ampp_id) {
                    for g in &item.gtins {
                        gtins.entry(gtin_key(&g.gtin)).or_default().push((ampp, g));
                    }
                }
            }
        }

        let mut bnf_by_vmp: HashMap<VmpId, &'a BnfVmp> = HashMap::new();
        let mut vmps_by_bnf: HashMap<&'a str, Vec<&'a Vmp>> = HashMap::new();
        if let Some(bnf_file) = &release.bnf {
            for entry in &bnf_file.vmps.items {
                bnf_by_vmp.insert(entry.vmp_id, entry);
                if let Some(code) = entry
                    .bnf
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    && let Some(&vmp) = vmps.get(&entry.vmp_id)
                {
                    vmps_by_bnf.entry(code).or_default().push(vmp);
                }
            }
        }

        Self {
            vtms,
            vmps,
            amps,
            vmpps,
            ampps,
            ingredients,
            prev_vtms,
            prev_vmps,
            prev_ingredients,
            gtins,
            bnf_by_vmp,
            vmps_by_bnf,
        }
    }

    /// Look up a `VTM` by its current identifier.
    pub fn vtm(&self, id: VtmId) -> Option<&'a Vtm> {
        self.vtms.get(&id).copied()
    }

    /// Look up a `VMP` by its current identifier.
    pub fn vmp(&self, id: VmpId) -> Option<&'a Vmp> {
        self.vmps.get(&id).copied()
    }

    /// Look up an `AMP` by its current identifier.
    pub fn amp(&self, id: AmpId) -> Option<&'a Amp> {
        self.amps.get(&id).copied()
    }

    /// Look up a `VMPP` by its current identifier.
    pub fn vmpp(&self, id: VmppId) -> Option<&'a Vmpp> {
        self.vmpps.get(&id).copied()
    }

    /// Look up an `AMPP` by its current identifier.
    pub fn ampp(&self, id: AmppId) -> Option<&'a Ampp> {
        self.ampps.get(&id).copied()
    }

    /// Look up an ingredient substance by its current identifier.
    pub fn ingredient(&self, id: IngredientId) -> Option<&'a Ingredient> {
        self.ingredients.get(&id).copied()
    }

    /// Look up a `VTM` by current or historic identifier (`VTMIDPREV` or supplementary `HISTORY`).
    pub fn resolve_vtm(&self, id: VtmId) -> Option<&'a Vtm> {
        self.vtm(id).or_else(|| self.prev_vtms.get(&id).copied())
    }

    /// Look up a `VMP` by current or historic identifier (`VPIDPREV` or supplementary `HISTORY`).
    pub fn resolve_vmp(&self, id: VmpId) -> Option<&'a Vmp> {
        self.vmp(id).or_else(|| self.prev_vmps.get(&id).copied())
    }

    /// Look up an ingredient substance by current or historic identifier (`ISIDPREV` or `HISTORY`).
    pub fn resolve_ingredient(&self, id: IngredientId) -> Option<&'a Ingredient> {
        self.ingredient(id)
            .or_else(|| self.prev_ingredients.get(&id).copied())
    }

    /// Look up any concept by an untyped SNOMED CT `u64` identifier.
    pub fn concept(&self, snomed_id: u64) -> Option<Concept<'a>> {
        self.vmp(VmpId(snomed_id))
            .map(Concept::Vmp)
            .or_else(|| self.amp(AmpId(snomed_id)).map(Concept::Amp))
            .or_else(|| self.vmpp(VmppId(snomed_id)).map(Concept::Vmpp))
            .or_else(|| self.ampp(AmppId(snomed_id)).map(Concept::Ampp))
            .or_else(|| self.vtm(VtmId(snomed_id)).map(Concept::Vtm))
            .or_else(|| {
                self.ingredient(IngredientId(snomed_id))
                    .map(Concept::Ingredient)
            })
    }

    /// Look up any concept by current or historic SNOMED CT `u64` identifier.
    ///
    /// Follows chains: if 1 became 2 and 2 became 3, then 1 finds 3.
    pub fn resolve_concept(&self, snomed_id: u64) -> Option<Concept<'a>> {
        self.concept(snomed_id)
            .or_else(|| self.resolve_vmp(VmpId(snomed_id)).map(Concept::Vmp))
            .or_else(|| self.resolve_vtm(VtmId(snomed_id)).map(Concept::Vtm))
            .or_else(|| {
                self.resolve_ingredient(IngredientId(snomed_id))
                    .map(Concept::Ingredient)
            })
    }

    /// All `AMPP`s carrying barcode `gtin` (regardless of GTIN validity dates).
    ///
    /// Leading zeros do not matter, so a 13 digit code and the same code padded
    /// to 14 digits give the same result.
    pub fn ampps_by_gtin(&self, gtin: &str) -> Vec<&'a Ampp> {
        self.collect_ampps_by_gtin(gtin, |_| true)
    }

    /// All `AMPP`s carrying barcode `gtin` that are valid on `date` (see [`Gtin::is_valid_on`]).
    pub fn ampps_by_gtin_on(&self, gtin: &str, date: Date) -> Vec<&'a Ampp> {
        self.collect_ampps_by_gtin(gtin, |g| g.is_valid_on(date))
    }

    fn collect_ampps_by_gtin(
        &self,
        gtin: &str,
        predicate: impl Fn(&Gtin) -> bool,
    ) -> Vec<&'a Ampp> {
        let Some(entries) = self.gtins.get(gtin_key(gtin)) else {
            return Vec::new();
        };
        let mut seen = HashSet::new();
        let mut out = Vec::new();
        for &(ampp, g) in entries {
            if predicate(g) && seen.insert(ampp.id) {
                out.push(ampp);
            }
        }
        out
    }

    /// Supplementary BNF/ATC/DDD record for `VMP` `id`, if present.
    pub fn bnf_for_vmp(&self, id: VmpId) -> Option<&'a BnfVmp> {
        self.bnf_by_vmp.get(&id).copied()
    }

    /// All `VMP`s mapped to `bnf_code` in the supplementary BNF file.
    pub fn vmps_by_bnf(&self, bnf_code: &str) -> Vec<&'a Vmp> {
        self.vmps_by_bnf
            .get(bnf_code.trim())
            .cloned()
            .unwrap_or_default()
    }
}

/// Add every historic identifier that leads to a current item, following chains.
fn follow_history<'a, Id: Copy + Eq + Hash + From<u64>, T>(
    history: &History,
    current: &HashMap<Id, &'a T>,
    previous: &mut HashMap<Id, &'a T>,
) {
    // Most entries already point to a known item. Defer only unresolved
    // links, keyed by the identifier that will make them resolvable.
    let mut waiting: HashMap<Id, Vec<Id>> = HashMap::new();
    let mut ready = Vec::new();
    for entry in &history.items {
        let id = Id::from(entry.id_current);
        let prev = Id::from(entry.id_previous);
        if let Some(&item) = current.get(&id).or_else(|| previous.get(&id)) {
            ready.push((prev, item));
        } else {
            waiting.entry(id).or_default().push(prev);
        }
        while let Some((id, item)) = ready.pop() {
            if let std::collections::hash_map::Entry::Vacant(slot) = previous.entry(id) {
                slot.insert(item);
                if let Some(links) = waiting.remove(&id) {
                    ready.extend(links.into_iter().map(|prev| (prev, item)));
                }
            }
        }
    }
}

/// GTINs are compared as if padded with zeros to 14 digits, as GS1 defines.
fn gtin_key(gtin: &str) -> &str {
    gtin.trim().trim_start_matches('0')
}
