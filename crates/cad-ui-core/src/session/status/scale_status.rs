//! The annotation-scale projections of `cad_status` (`scales`, `activeScale`).
//!
//! One row per stored `ACAD_SCALELIST` entry, copied verbatim from
//! `cad_db::Scale`, plus the drawing's stored `CANNOSCALE` header value. The
//! scale table is the authority; nothing here derives a replacement row or
//! invents a current scale when the header stores none.

use serde::Serialize;

/// One stored drawing annotation scale (`cad_status.scales[]`).
///
/// Additive optional projection for the Scale List dialog. `factor` is the
/// database's own paper/drawing factor (`Scale::factor`), never recomputed here.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadScaleStatus {
    /// The stored scale name (for example `1:100`).
    pub name: String,
    /// Paper units of the stored ratio.
    pub paper_units: f64,
    /// Drawing units of the stored ratio.
    pub drawing_units: f64,
    /// Paper/drawing factor as the database resolves it.
    pub factor: f64,
}

/// The drawing's active annotation scale (`cad_status.activeScale`).
///
/// Mirrors `cad_db::ActiveAnnotationScale`: the stored `CANNOSCALE` name, the
/// header value and whether the name resolved to a table row (`named`).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadActiveScaleStatus {
    /// The stored `CANNOSCALE` name.
    pub name: String,
    /// The stored `CANNOSCALEVALUE` paper/drawing factor.
    pub value: f64,
    /// Whether the name resolves to a row in the drawing's scale table.
    pub named: bool,
}

impl CadScaleStatus {
    /// Project one stored scale verbatim, or `None` when it is unusable.
    pub(crate) fn from_scale(scale: &cad_db::Scale) -> Option<Self> {
        let name = scale.name.trim();
        if name.is_empty() || !(scale.paper_units.is_finite() && scale.drawing_units.is_finite()) {
            return None;
        }
        Some(Self {
            name: scale.name.clone(),
            paper_units: scale.paper_units,
            drawing_units: scale.drawing_units,
            factor: scale.factor(),
        })
    }
}

impl CadActiveScaleStatus {
    /// Project the stored active annotation scale, or `None` when unset/unusable.
    pub(crate) fn from_active(active: &cad_db::ActiveAnnotationScale) -> Option<Self> {
        if active.name.trim().is_empty() || !active.value.is_finite() {
            return None;
        }
        Some(Self {
            name: active.name.clone(),
            value: active.value,
            named: active.named,
        })
    }
}
