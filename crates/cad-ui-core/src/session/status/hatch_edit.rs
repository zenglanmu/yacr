//! The selected-hatch read model behind `cad_status.hatchEdit`.
//!
//! Additive and **optional**: the key is omitted unless the selection is exactly
//! one directly addressable `HATCH`, so every other status is byte-identical to
//! what it was before this block existed. The rows are a copy of real database
//! state projected by [`cad_app::hatch_edit_status::selected_hatch_edit`]; the
//! chrome seeds the Hatch Edit dialog's fields from them and never mirrors a
//! value of its own.
//!
//! Units are the **command's** units, so a field can be sent straight back:
//! `angle` is degrees (the `HATCHEDIT ANGLE` unit, converted from the stored
//! radians), `transparency.percent` is percent transparent (the `HATCHEDIT
//! TRANSPARENCY` unit), and `color.aci` is the ACI index `HATCHEDIT COLOR` takes.
//! A stored value that the command grammar cannot express is reported as its own
//! mode (`byblock`, or an explicit colour with `aci: null`) instead of a
//! substitute the dialog would silently write back.

use serde::Serialize;

/// The fill variant of the selected hatch (`hatchEdit.fill`).
///
/// Only a `pattern` fill stores the pattern fields, and only a `gradient` fill
/// stores the gradient block; the matching optional fields are `null` otherwise,
/// exactly like the database row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum CadHatchEditFill {
    Solid,
    Pattern,
    Gradient,
}

/// The stored colour of the selected hatch (`hatchEdit.color`).
///
/// `mode` is the stored variant. `rgb` and `aci` are only set for an explicit
/// colour: `aci` is the canonical ACI index whose sRGB triple is exactly `rgb`,
/// and `null` for a true colour that the `HATCHEDIT COLOR <aci>` grammar cannot
/// express (the dialog keeps that colour and writes nothing for it).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadHatchEditColor {
    /// `"bylayer"`, `"byblock"` or `"explicit"`.
    pub mode: &'static str,
    /// The stored sRGB triple, or `null` for a symbolic colour.
    pub rgb: Option<[u8; 3]>,
    /// The canonical ACI index of `rgb`, or `null`.
    pub aci: Option<u16>,
}

/// The stored opacity of the selected hatch (`hatchEdit.transparency`).
///
/// `percent` is percent **transparent** (`0..=100`), the `HATCHEDIT
/// TRANSPARENCY` unit, and is only set for an explicit opacity. A stored value
/// above the command's `90` bound is reported as it is stored; the dialog does not
/// write it back unchanged because it cannot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadHatchEditTransparency {
    /// `"bylayer"`, `"byblock"` or `"explicit"`.
    pub mode: &'static str,
    /// The stored percent transparent, or `null` for a symbolic opacity.
    pub percent: Option<u8>,
}

/// The stored gradient block of a gradient fill (`hatchEdit.gradient`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadHatchEditGradient {
    /// The stored gradient kind name (`LINEAR`, `SPHERICAL`, …).
    pub name: String,
    /// Whether the ramp is two-colour (otherwise single-colour/tinted).
    pub two_color: bool,
}

/// The stored state of the one selected hatch (`cad_status.hatchEdit`).
///
/// `patternType` uses the `HATCHEDIT PATTERNTYPE` tokens (`USER`, `PREDEFINED`,
/// `CUSTOM`) and `style` the `HATCHEDIT STYLE` tokens (`IGNORE`, `OUTER`,
/// `NORMAL`), so a select's value can be sent back without a translation table.
/// `associative` is the stored association record: `true` when the hatch carries
/// one (the record is provenance only; boundary edits do not update the hatch
/// automatically), and `HATCHEDIT ASSOCIATE`/`DISASSOCIATE` edit that record.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadHatchEdit {
    /// The entity id as a decimal string.
    pub entity_id: String,
    /// The owning drawing layer's name.
    pub layer: String,
    /// The fill variant.
    pub fill: CadHatchEditFill,
    /// `USER` / `PREDEFINED` / `CUSTOM`.
    pub pattern_type: &'static str,
    /// The stored pattern name, or `null` for a non-pattern fill/empty name.
    pub pattern: Option<String>,
    /// The stored pattern scale, or `null` for a non-pattern fill.
    pub scale: Option<f64>,
    /// The stored pattern angle in degrees, or `null` for a non-pattern fill.
    pub angle: Option<f64>,
    /// `IGNORE` / `OUTER` / `NORMAL`.
    pub style: &'static str,
    pub color: CadHatchEditColor,
    pub transparency: CadHatchEditTransparency,
    /// The stored gradient block, or `null` for a non-gradient fill.
    pub gradient: Option<CadHatchEditGradient>,
    /// The stored pattern-origin displacement `[x, y]` in hatch-plane
    /// coordinates, the value `HATCHEDIT ORIGIN` writes; `null` for a
    /// non-pattern fill (and omitted by hosts that predate this field).
    pub pattern_origin: Option<[f64; 2]>,
    /// The number of stored boundary loops.
    pub loop_count: u64,
    /// Whether the hatch carries a recorded boundary association (record only).
    pub associative: bool,
}

impl CadHatchEdit {
    /// Project the `cad-app` read model onto the wire shape.
    pub(crate) fn from_projection(row: cad_app::hatch_edit_status::SelectedHatchEdit) -> Self {
        use cad_app::hatch_edit_status::{
            HatchEditColorRow, HatchEditFillKind, HatchEditTransparencyRow,
        };
        let fill = match row.fill {
            HatchEditFillKind::Solid => CadHatchEditFill::Solid,
            HatchEditFillKind::Pattern => CadHatchEditFill::Pattern,
            HatchEditFillKind::Gradient => CadHatchEditFill::Gradient,
        };
        let color = match row.color {
            HatchEditColorRow::ByLayer => CadHatchEditColor {
                mode: "bylayer",
                rgb: None,
                aci: None,
            },
            HatchEditColorRow::ByBlock => CadHatchEditColor {
                mode: "byblock",
                rgb: None,
                aci: None,
            },
            HatchEditColorRow::Explicit { rgb, aci } => CadHatchEditColor {
                mode: "explicit",
                rgb: Some(rgb),
                aci,
            },
        };
        let transparency = match row.transparency {
            HatchEditTransparencyRow::ByLayer => CadHatchEditTransparency {
                mode: "bylayer",
                percent: None,
            },
            HatchEditTransparencyRow::ByBlock => CadHatchEditTransparency {
                mode: "byblock",
                percent: None,
            },
            HatchEditTransparencyRow::Explicit { percent } => CadHatchEditTransparency {
                mode: "explicit",
                percent: Some(percent),
            },
        };
        Self {
            entity_id: row.entity_id,
            layer: row.layer,
            fill,
            pattern_type: pattern_type_token(row.pattern_type),
            pattern: row.pattern,
            scale: row.scale,
            angle: row.angle,
            style: style_token(row.style),
            color,
            transparency,
            gradient: row.gradient.map(|gradient| CadHatchEditGradient {
                name: gradient.name,
                two_color: gradient.two_color,
            }),
            pattern_origin: row.pattern_origin,
            loop_count: row.loop_count,
            associative: row.associative,
        }
    }
}

/// The `HATCHEDIT PATTERNTYPE` token of a stored pattern type.
fn pattern_type_token(value: cad_domain::HatchPatternType) -> &'static str {
    match value {
        cad_domain::HatchPatternType::UserDefined => "USER",
        cad_domain::HatchPatternType::Predefined => "PREDEFINED",
        cad_domain::HatchPatternType::Custom => "CUSTOM",
    }
}

/// The `HATCHEDIT STYLE` token of a stored island style.
fn style_token(value: cad_domain::HatchStyle) -> &'static str {
    match value {
        cad_domain::HatchStyle::Ignore => "IGNORE",
        cad_domain::HatchStyle::Outer => "OUTER",
        cad_domain::HatchStyle::Normal => "NORMAL",
    }
}
