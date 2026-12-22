//! The read-only selected-hatch projection behind `cad_status.hatchEdit`.
//!
//! One fact is projected: the stored state of the **one** selected `HATCH` that
//! the Hatch Edit dialog seeds its fields from. Every value is copied from the
//! authoritative database — the domain's [`HatchGeometry`] (fill variant, pattern
//! name/angle/scale, pattern type, island style, gradient), the entity row (own
//! layer) and its display attributes (colour, transparency) — so the dialog never
//! has to mirror or guess a field.
//!
//! The projection is deliberately **narrow**: it reports what this build can
//! also *write* through the typed `HATCHEDIT` grammar, plus the handful of real
//! facts the dialog's rows explain themselves with (`loopCount` for the
//! boundary edits, `associative` for the stored association record the
//! `HATCHEDIT ASSOCIATE`/`DISASSOCIATE` edits act on). It never invents a field:
//!
//! * `angle`/`scale`/`pattern` are only present for a [`HatchFill::Pattern`] (a
//!   solid or gradient fill stores neither, and `HATCHEDIT ANGLE`/`SCALE`/
//!   `PATTERN` refuse those fills by name);
//! * `gradient` is only present for a [`HatchFill::Gradient`];
//! * `color`/`transparency` carry the **stored** variant (`ByLayer`, `ByBlock` or
//!   an explicit value). The explicit colour also reports the canonical ACI index
//!   when the sRGB triple has one, because `HATCHEDIT COLOR` is an ACI-only
//!   grammar: a true colour with no palette index is reported with `aci: None`
//!   instead of a nearest-index approximation;
//! * `associative` is `true` when the stored hatch carries a boundary
//!   association record (`HatchGeometry::assoc`): the record is provenance only
//!   (this build does not rebuild a hatch when its boundary entities change),
//!   and `HATCHEDIT ASSOCIATE`/`DISASSOCIATE` edit that record;
//! * `pattern_origin` is the stored **pattern phase displacement**
//!   (`HatchGeometry::pattern_origin`) of a pattern fill: the point the
//!   `HATCHEDIT ORIGIN <x> <y>` option writes back verbatim. A solid/gradient
//!   fill has no definition rows to move and projects `None`;
//! * an empty pattern name projects `None` (there is no name to show).
//!
//! The projection never mutates the database, never opens a transaction and never
//! writes: it is a read model for the chrome.

use cad_db::{DrawingDatabase, EntityColor, EntityTransparency};
use cad_domain::{
    DocumentId, HatchFill, HatchGeometry, HatchGradient, HatchPatternType, HatchStyle,
    SelectionRef, SemanticGeometry,
};

/// The fill variant of the selected hatch (which fields apply to it).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HatchEditFillKind {
    /// A solid fill: no pattern rows, no gradient block.
    Solid,
    /// A pattern fill: the pattern name/angle/scale apply.
    Pattern,
    /// A gradient fill: only the gradient block applies.
    Gradient,
}

/// The stored colour of the selected hatch.
///
/// `Explicit` carries the real sRGB triple; `aci` is the **canonical** index of
/// that exact triple when the ACI table has one, and `None` for a true colour
/// (never a nearest-index guess).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HatchEditColorRow {
    /// `ByLayer` — the owning layer's colour (the entity stores no colour).
    ByLayer,
    /// `ByBlock` — the containing block reference's colour.
    ByBlock,
    /// An explicit colour.
    Explicit { rgb: [u8; 3], aci: Option<u16> },
}

/// The stored opacity of the selected hatch, as the `TRANSPARENCY` unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HatchEditTransparencyRow {
    /// `ByLayer` — the owning layer's opacity.
    ByLayer,
    /// `ByBlock` — the containing block reference's opacity.
    ByBlock,
    /// An explicit percent transparent (`0..=100`, the rounded stored opacity).
    Explicit { percent: u8 },
}

/// The stored gradient block of a gradient fill.
#[derive(Debug, Clone, PartialEq)]
pub struct HatchEditGradientRow {
    /// The stored gradient kind name (`LINEAR`, `SPHERICAL`, …).
    pub name: String,
    /// Whether the ramp is two-colour (`true`) or single-colour/tinted.
    pub two_color: bool,
}

/// The stored state of the one selected hatch (`cad_status.hatchEdit`).
#[derive(Debug, Clone, PartialEq)]
pub struct SelectedHatchEdit {
    /// The entity id as a decimal string.
    pub entity_id: String,
    /// The name of the layer the entity row owns.
    pub layer: String,
    /// The fill variant.
    pub fill: HatchEditFillKind,
    /// DXF group 76 (`HATCHEDIT PATTERNTYPE`).
    pub pattern_type: HatchPatternType,
    /// The stored pattern name (pattern fill with a non-empty name only).
    pub pattern: Option<String>,
    /// The stored pattern scale (DXF group 41, pattern fill only).
    pub scale: Option<f64>,
    /// The stored pattern angle **in degrees**, the `HATCHEDIT ANGLE` unit.
    ///
    /// Converted from the stored radians and rounded to `1e-9` degrees so a
    /// `45`-degree hatch reads back as `45` instead of `45.00000000000001`; the
    /// rounding is the only transformation and it is far below any drawing
    /// precision.
    pub angle: Option<f64>,
    /// The island-detection style (DXF group 75, `HATCHEDIT STYLE`).
    pub style: HatchStyle,
    /// The stored display colour.
    pub color: HatchEditColorRow,
    /// The stored display opacity.
    pub transparency: HatchEditTransparencyRow,
    /// The stored gradient block (gradient fill only).
    pub gradient: Option<HatchEditGradientRow>,
    /// The stored pattern phase displacement `[x, y]` in hatch-plane
    /// coordinates (pattern fill only), the value `HATCHEDIT ORIGIN` writes.
    pub pattern_origin: Option<[f64; 2]>,
    /// The number of stored boundary loops (the scope of the boundary edits).
    pub loop_count: u64,
    /// Whether the hatch carries a recorded boundary association. The record
    /// is provenance only: boundary edits do not update the hatch automatically.
    pub associative: bool,
}

/// The one selected hatch and its stored state, or `None`.
///
/// Requirements (never relaxed): exactly one selection reference, it belongs to
/// `document`, it is a direct top-level entity (no instance path, no
/// sub-element) and that entity is a real [`SemanticGeometry::Hatch`]. Anything
/// else — no selection, two references, a block-instance member, a non-hatch
/// entity, a `HATCH` in a block definition — projects `None` instead of guessing
/// which reference was meant.
pub fn selected_hatch_edit(
    drawing: &DrawingDatabase,
    document: DocumentId,
    selection: &[SelectionRef],
) -> Option<SelectedHatchEdit> {
    if selection.len() != 1 {
        return None;
    }
    let reference = &selection[0];
    if reference.document != document
        || !reference.instance.0.is_empty()
        || reference.sub_element.is_some()
    {
        return None;
    }
    let entity = drawing.entity(reference.entity)?;
    let SemanticGeometry::Hatch(hatch) = &entity.geometry else {
        return None;
    };
    let attributes = drawing.entity_render_attributes(entity.id);
    Some(SelectedHatchEdit {
        entity_id: entity.id.0.to_string(),
        layer: drawing
            .layer(entity.layer)
            .map(|layer| layer.name.clone())
            .unwrap_or_default(),
        fill: fill_kind(hatch),
        pattern_type: hatch.pattern_type(),
        pattern: pattern_name(hatch),
        scale: pattern_scale(hatch),
        angle: pattern_angle_degrees(hatch),
        style: hatch.style(),
        color: color_row(attributes.color),
        transparency: transparency_row(attributes.transparency),
        gradient: gradient_row(hatch),
        pattern_origin: pattern_origin(hatch),
        loop_count: hatch.loops().len() as u64,
        associative: hatch.assoc().is_some(),
    })
}

fn fill_kind(hatch: &HatchGeometry) -> HatchEditFillKind {
    match hatch.fill() {
        HatchFill::Solid => HatchEditFillKind::Solid,
        HatchFill::Pattern(_) => HatchEditFillKind::Pattern,
        HatchFill::Gradient(_) => HatchEditFillKind::Gradient,
    }
}

fn pattern_name(hatch: &HatchGeometry) -> Option<String> {
    let HatchFill::Pattern(pattern) = hatch.fill() else {
        return None;
    };
    let name = pattern.name.trim();
    (!name.is_empty()).then(|| pattern.name.clone())
}

fn pattern_scale(hatch: &HatchGeometry) -> Option<f64> {
    let HatchFill::Pattern(pattern) = hatch.fill() else {
        return None;
    };
    pattern.scale.is_finite().then_some(pattern.scale)
}

/// The stored pattern angle in degrees (`HATCHEDIT ANGLE`'s unit), rounded to
/// `1e-9` degrees so a radian round-trip does not surface as float noise.
fn pattern_angle_degrees(hatch: &HatchGeometry) -> Option<f64> {
    let HatchFill::Pattern(pattern) = hatch.fill() else {
        return None;
    };
    let degrees = pattern.angle.to_degrees();
    degrees.is_finite().then(|| (degrees * 1e9).round() / 1e9)
}

fn gradient_row(hatch: &HatchGeometry) -> Option<HatchEditGradientRow> {
    let HatchFill::Gradient(gradient) = hatch.fill() else {
        return None;
    };
    Some(HatchEditGradientRow {
        name: gradient.name().to_string(),
        two_color: matches!(gradient, HatchGradient::TwoColor { .. }),
    })
}

/// The stored pattern phase displacement of a pattern fill, or `None` for a
/// fill with no pattern rows (or a non-finite stored value, which the command
/// grammar cannot express and the dialog must not invent).
fn pattern_origin(hatch: &HatchGeometry) -> Option<[f64; 2]> {
    let HatchFill::Pattern(_) = hatch.fill() else {
        return None;
    };
    let origin = hatch.pattern_origin();
    (origin[0].is_finite() && origin[1].is_finite()).then_some(origin)
}

fn color_row(color: EntityColor) -> HatchEditColorRow {
    match color {
        EntityColor::ByLayer => HatchEditColorRow::ByLayer,
        EntityColor::ByBlock => HatchEditColorRow::ByBlock,
        EntityColor::Explicit(rgb) => HatchEditColorRow::Explicit {
            rgb,
            // `HATCHEDIT COLOR` is an ACI grammar; report the canonical index of
            // this exact triple, or nothing for a true colour (never a nearest
            // match).
            aci: crate::property_value::aci_for_rgb(rgb),
        },
    }
}

/// The stored opacity as the `TRANSPARENCY <percent>` unit (opacity `0..=1` is
/// the inverse), rounded to a whole percent.
fn transparency_row(transparency: EntityTransparency) -> HatchEditTransparencyRow {
    match transparency {
        EntityTransparency::ByLayer => HatchEditTransparencyRow::ByLayer,
        EntityTransparency::ByBlock => HatchEditTransparencyRow::ByBlock,
        EntityTransparency::Explicit(opacity) => {
            let opacity = if opacity.is_finite() {
                opacity.clamp(0.0, 1.0)
            } else {
                // A non-finite stored opacity cannot be read as a percent; the
                // honest answer is "fully opaque" (the documented fallback the
                // representation itself uses), not a fabricated number.
                1.0
            };
            HatchEditTransparencyRow::Explicit {
                percent: ((1.0 - opacity) * 100.0).round() as u8,
            }
        }
    }
}
