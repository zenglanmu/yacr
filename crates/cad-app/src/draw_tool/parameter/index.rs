#![allow(unused_imports, unused_macros)]
use super::*;

impl ToolParameter {
    /// Every member, in a fixed order (the key round-trip uses it).
    pub const ALL: [ToolParameter; 71] = [
        ToolParameter::PolygonSides,
        ToolParameter::FilletRadius,
        ToolParameter::ChamferDistanceA,
        ToolParameter::ChamferDistanceB,
        ToolParameter::AlignScale,
        ToolParameter::ArrayRows,
        ToolParameter::ArrayColumns,
        ToolParameter::ArrayRowSpacing,
        ToolParameter::ArrayColumnSpacing,
        ToolParameter::ArrayItems,
        ToolParameter::ArrayFillAngle,
        ToolParameter::ArrayRotateItems,
        ToolParameter::HatchPatternType,
        ToolParameter::HatchPattern,
        ToolParameter::HatchSpacing,
        ToolParameter::HatchAngle,
        ToolParameter::HatchDouble,
        ToolParameter::HatchStyle,
        ToolParameter::TextHeight,
        ToolParameter::HatchGradientKind,
        ToolParameter::HatchGradientAngle,
        ToolParameter::HatchGradientColorA,
        ToolParameter::HatchGradientColorB,
        ToolParameter::TextRotation,
        ToolParameter::MTextAttachment,
        // The single-curve edit pair (2026-11-01) is appended after every
        // pre-existing member, so the frozen slots above never move.
        ToolParameter::DivideSegments,
        ToolParameter::LengthenMode,
        ToolParameter::LengthenValue,
        // SCALETEXT's factor is appended after every pre-existing member, so the
        // frozen slots above never move.
        ToolParameter::ScaleTextFactor,
        // DIMROTATED's angle is appended after every pre-existing member, so the
        // frozen slots above never move.
        ToolParameter::DimRotation,
        // The interactive-shape selectors for ALIGN/BREAK/DIVIDE are appended
        // after every pre-existing member for the same index-stability reason.
        ToolParameter::AlignPairs,
        ToolParameter::BreakFirstPoint,
        ToolParameter::DivideUseBlock,
        // DIVIDE's block-align flag is appended after every pre-existing member
        // for the same index-stability reason.
        ToolParameter::DivideAlignBlock,
        // PLINE's uniform width is appended after every pre-existing member for
        // the same index-stability reason.
        ToolParameter::PolylineWidth,
        // STRETCH's crossing-window mode is appended after every pre-existing
        // member for the same index-stability reason.
        ToolParameter::StretchWindow,
        // LINE's typed dimensions are appended last (2026-11-25) for the same
        // index-stability reason.
        ToolParameter::LineLength,
        ToolParameter::LineAngle,
        ToolParameter::RectWidth,
        ToolParameter::RectHeight,
        ToolParameter::CircleRadius,
        ToolParameter::RotateAngle,
        ToolParameter::MoveDistance,
        ToolParameter::ScaleFactor,
        ToolParameter::OffsetDistance,
        ToolParameter::PressPullDistance,
        ToolParameter::ExtrudeDistance,
        ToolParameter::RevolveAngle,
        ToolParameter::RevolveAxis,
        ToolParameter::ExplodeDistance,
        ToolParameter::WeldSymbolKind,
        ToolParameter::WeldSymbolLength,
        ToolParameter::WeldSymbolAngle,
        ToolParameter::DatumPlaneAxis,
        ToolParameter::DatumPlaneOffset,
        ToolParameter::DatumAxisAxis,
        ToolParameter::DatumAxisOffset,
        ToolParameter::DraftCheckAxis,
        ToolParameter::DraftCheckMinAngle,
        ToolParameter::ThickenDistance,
        // SWEEP's total twist is appended after every pre-existing member for
        // the same index-stability reason.
        ToolParameter::SweepTwist,
        ToolParameter::SweepTwistLaw,
        // CIRCLE's side count is appended after every pre-existing member for the
        // same index-stability reason; `0` keeps the analytic circle.
        ToolParameter::CircleSides,
        // The MOVE array suffix (`3x`/`3*`/`3/`) rides these two session
        // parameters; appended last for index stability.
        ToolParameter::MoveArrayCount,
        ToolParameter::MoveArrayMode,
        // The dynamic-input lock keys are appended last (transient interaction
        // keys, intercepted at the session before the retained parameter store).
        ToolParameter::DynLockX,
        ToolParameter::DynLockY,
        ToolParameter::DynLockDistance,
        ToolParameter::DynLockAngle,
        ToolParameter::DynLockClear,
        // EXTRUDE/EXTRUDECUT's mid-plane flag is appended after every
        // pre-existing member for the same index-stability reason.
        ToolParameter::ExtrudeSymmetric,
    ];

    /// Number of members (the store's fixed width).
    pub const COUNT: usize = 71;

    /// The dense index of this member in [`Self::ALL`] (the store's slot).
    pub fn index(self) -> usize {
        match self {
            Self::PolygonSides => 0,
            Self::FilletRadius => 1,
            Self::ChamferDistanceA => 2,
            Self::ChamferDistanceB => 3,
            Self::AlignScale => 4,
            Self::ArrayRows => 5,
            Self::ArrayColumns => 6,
            Self::ArrayRowSpacing => 7,
            Self::ArrayColumnSpacing => 8,
            Self::ArrayItems => 9,
            Self::ArrayFillAngle => 10,
            Self::ArrayRotateItems => 11,
            Self::HatchPatternType => 12,
            Self::HatchPattern => 13,
            Self::HatchSpacing => 14,
            Self::HatchAngle => 15,
            Self::HatchDouble => 16,
            Self::HatchStyle => 17,
            Self::TextHeight => 18,
            Self::HatchGradientKind => 19,
            Self::HatchGradientAngle => 20,
            Self::HatchGradientColorA => 21,
            Self::HatchGradientColorB => 22,
            Self::TextRotation => 23,
            Self::MTextAttachment => 24,
            // The single-curve edit pair keeps the appended order (slots 25-27).
            Self::DivideSegments => 25,
            Self::LengthenMode => 26,
            Self::LengthenValue => 27,
            Self::ScaleTextFactor => 28,
            Self::DimRotation => 29,
            // The interactive-shape selectors keep the appended order (30-33).
            Self::AlignPairs => 30,
            Self::BreakFirstPoint => 31,
            Self::DivideUseBlock => 32,
            Self::DivideAlignBlock => 33,
            Self::PolylineWidth => 34,
            Self::StretchWindow => 35,
            Self::LineLength => 36,
            Self::LineAngle => 37,
            Self::RectWidth => 38,
            Self::RectHeight => 39,
            Self::CircleRadius => 40,
            Self::RotateAngle => 41,
            Self::MoveDistance => 42,
            Self::ScaleFactor => 43,
            Self::OffsetDistance => 44,
            Self::PressPullDistance => 45,
            Self::ExtrudeDistance => 46,
            Self::RevolveAngle => 47,
            Self::RevolveAxis => 48,
            Self::ExplodeDistance => 49,
            Self::WeldSymbolKind => 50,
            Self::WeldSymbolLength => 51,
            Self::WeldSymbolAngle => 52,
            Self::DatumPlaneAxis => 53,
            Self::DatumPlaneOffset => 54,
            Self::DatumAxisAxis => 55,
            Self::DatumAxisOffset => 56,
            Self::DraftCheckAxis => 57,
            Self::DraftCheckMinAngle => 58,
            Self::ThickenDistance => 59,
            Self::SweepTwist => 60,
            Self::SweepTwistLaw => 61,
            Self::CircleSides => 62,
            Self::MoveArrayCount => 63,
            Self::MoveArrayMode => 64,
            Self::DynLockX => 65,
            Self::DynLockY => 66,
            Self::DynLockDistance => 67,
            Self::DynLockAngle => 68,
            Self::DynLockClear => 69,
            Self::ExtrudeSymmetric => 70,
        }
    }

    /// The **stable machine key** of this parameter.
    ///
    /// This is the exact string the `cad_set_tool_parameter` wire request carries
    /// in its `parameter` field (camelCase, matching the frozen frontend wire
    /// style such as `openEnded`). It is never translated.
    pub fn key(self) -> &'static str {
        match self {
            Self::PolygonSides => "polygonSides",
            Self::FilletRadius => "filletRadius",
            Self::ChamferDistanceA => "chamferDistanceA",
            Self::ChamferDistanceB => "chamferDistanceB",
            Self::AlignScale => "alignScale",
            Self::ArrayRows => "arrayRows",
            Self::ArrayColumns => "arrayColumns",
            Self::ArrayRowSpacing => "arrayRowSpacing",
            Self::ArrayColumnSpacing => "arrayColumnSpacing",
            Self::ArrayItems => "arrayItems",
            Self::ArrayFillAngle => "arrayFillAngle",
            Self::ArrayRotateItems => "arrayRotateItems",
            Self::HatchPatternType => "hatchPatternType",
            Self::HatchPattern => "hatchPattern",
            Self::HatchSpacing => "hatchSpacing",
            Self::HatchAngle => "hatchAngle",
            Self::HatchDouble => "hatchDouble",
            Self::HatchStyle => "hatchStyle",
            Self::TextHeight => "textHeight",
            Self::HatchGradientKind => "hatchGradientKind",
            Self::HatchGradientAngle => "hatchGradientAngle",
            Self::HatchGradientColorA => "hatchGradientColorA",
            Self::HatchGradientColorB => "hatchGradientColorB",
            Self::TextRotation => "textRotation",
            Self::MTextAttachment => "mtextAttachment",
            Self::DivideSegments => "divideSegments",
            Self::LengthenMode => "lengthenMode",
            Self::LengthenValue => "lengthenValue",
            Self::ScaleTextFactor => "scaleTextFactor",
            Self::DimRotation => "dimRotation",
            Self::AlignPairs => "alignPairs",
            Self::BreakFirstPoint => "breakFirstPoint",
            Self::DivideUseBlock => "divideUseBlock",
            Self::DivideAlignBlock => "divideAlignBlock",
            Self::PolylineWidth => "polylineWidth",
            Self::StretchWindow => "stretchWindow",
            Self::LineLength => "lineLength",
            Self::LineAngle => "lineAngle",
            Self::RectWidth => "rectWidth",
            Self::RectHeight => "rectHeight",
            Self::CircleRadius => "circleRadius",
            Self::RotateAngle => "rotateAngle",
            Self::MoveDistance => "moveDistance",
            Self::ScaleFactor => "scaleFactor",
            Self::OffsetDistance => "offsetDistance",
            Self::PressPullDistance => "pressPullDistance",
            Self::ExtrudeDistance => "extrudeDistance",
            Self::RevolveAngle => "revolveAngle",
            Self::RevolveAxis => "revolveAxis",
            Self::ExplodeDistance => "explodeDistance",
            Self::WeldSymbolKind => "weldSymbolKind",
            Self::WeldSymbolLength => "weldSymbolLength",
            Self::WeldSymbolAngle => "weldSymbolAngle",
            Self::DatumPlaneAxis => "datumPlaneAxis",
            Self::DatumPlaneOffset => "datumPlaneOffset",
            Self::DatumAxisAxis => "datumAxisAxis",
            Self::DatumAxisOffset => "datumAxisOffset",
            Self::DraftCheckAxis => "draftCheckAxis",
            Self::DraftCheckMinAngle => "draftCheckMinAngle",
            Self::ThickenDistance => "thickenDistance",
            Self::SweepTwist => "sweepTwist",
            Self::SweepTwistLaw => "sweepTwistLaw",
            Self::CircleSides => "circleSides",
            Self::MoveArrayCount => "moveArrayCount",
            Self::MoveArrayMode => "moveArrayMode",
            Self::DynLockX => "dynLockX",
            Self::DynLockY => "dynLockY",
            Self::DynLockDistance => "dynLockDistance",
            Self::DynLockAngle => "dynLockAngle",
            Self::DynLockClear => "dynLockClear",
            Self::ExtrudeSymmetric => "extrudeSymmetric",
        }
    }

    /// Resolve a stable machine key back to its member, or `None` if unknown.
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|parameter| parameter.key() == key)
    }

    /// The kind of value this parameter accepts.
    pub fn kind(self) -> ToolValueKind {
        match self {
            Self::AlignScale | Self::ArrayRotateItems | Self::HatchDouble => ToolValueKind::Flag,
            Self::BreakFirstPoint | Self::DivideUseBlock | Self::DivideAlignBlock => {
                ToolValueKind::Flag
            }
            Self::DynLockClear => ToolValueKind::Flag,
            _ => ToolValueKind::Number,
        }
    }

    /// The documented session default of this parameter.
    ///
    /// * `PolygonSides` **4** — AutoCAD's `POLYSIDES` initial value.
    /// * `FilletRadius` **0** — AutoCAD's `FILLETRAD` initial value (`R = 0`
    ///   means "trim/extend to the corner only").
    /// * `ChamferDistanceA` / `ChamferDistanceB` **0 / 0** — AutoCAD's
    ///   `CHAMFERA`/`CHAMFERB` initial values.
    /// * `AlignScale` **false** — AutoCAD prompts "scale? " with the default No.
    /// * `ArrayRows` / `ArrayColumns` / `ArrayItems` **1 / 1 / 1**.
    /// * `ArrayRowSpacing` / `ArrayColumnSpacing` **0**.
    /// * `ArrayFillAngle` **360** — AutoCAD's full-circle ARRAYPOLAR default.
    /// * `ArrayRotateItems` **false**.
    /// * `HatchPatternType` **0 (solid)** — the solid fill needs no spacing and
    ///   no pattern name, so it stays the initial fill kind.
    /// * `HatchPattern` **1 (ANSI31)** — the first entry of the implemented
    ///   predefined table; a valid index, so the default never limps into a
    ///   forced refusal at commit.
    /// * `HatchSpacing` **1** — AutoCAD's `HPSCALE` initial value (and a *valid*
    ///   spacing, so the default never limps into a forced refusal at commit).
    /// * `HatchAngle` **0** degrees.
    /// * `HatchDouble` **false** — `HPDOUBLE` initial 0.
    /// * `HatchStyle` **0 (Normal)** — DXF `75=0`, the odd-parity area.
    /// * `TextHeight` **2.5** — [`TEXT_DEFAULT_HEIGHT`], the documented project
    ///   constant (the drawing's `Style` table carries no height, so there is no
    ///   style value to defer to and the default is stated rather than invented
    ///   per invocation). 2.5 matches the dimension text height default.
    /// * `HatchGradientKind` **0 (Linear)** — the straightforward ramp; the
    ///   radial kind is the deliberate alternative.
    /// * `HatchGradientAngle` **0** degrees — the ramp runs along the hatch
    ///   plane's +X axis (the same 0 as the pattern angle).
    /// * `HatchGradientColorA` / `HatchGradientColorB` **1 (red) / 5 (blue)** —
    ///   both are real palette colours ([`HATCH_GRADIENT_DEFAULT_ACI_A`] /
    ///   [`HATCH_GRADIENT_DEFAULT_ACI_B`]) and are visually distinct, which ACI
    ///   `0` (ByBlock, no colour at all) could never be.
    /// * `TextRotation` **0** degrees — [`TEXT_DEFAULT_ROTATION_DEGREES`], the
    ///   unrotated TEXT/MTEXT creation of today (and a *valid* value, so the
    ///   default can never limp into a forced refusal at commit).
    /// * `MTextAttachment` **1 (top-left)** — [`MTEXT_ATTACHMENT_TOP_LEFT`],
    ///   AutoCAD's MTEXT default attachment and the exact pair MTEXT creation
    ///   stored before the parameter existed (Left/Top).
    /// * `DivideSegments` **2** — the smallest accepted count above `1`: two
    ///   equal parts (one interior mark on an open curve).
    /// * `LengthenMode` **0 (Delta)** — the plain signed length change.
    /// * `LengthenValue` **1** — one world unit of delta (a *valid* non-zero
    ///   value, so the default never limps into a forced refusal at commit).
    /// * `ScaleTextFactor` **1.0** — the identity factor (a *valid* strictly
    ///   positive value; the command still refuses it as `scaletext.unchanged`
    ///   rather than opening an empty transaction).
    /// * `DimRotation` **0** degrees — AutoCAD's `<0>` default for the rotated
    ///   dimension-line angle (a *valid* value, so the default never limps into a
    ///   forced refusal at commit).
    /// * `AlignPairs` **2** — AutoCAD's two-pair translate + rotate form (a valid
    ///   closed-set member, so the default is always accepted).
    /// * `BreakFirstPoint` **false** — the plain two-click form where the entity
    ///   pick is also the first break point.
    /// * `DivideUseBlock` **false** — place POINT marks; the block option is the
    ///   deliberate alternative.
    /// * `DivideAlignBlock` **false** — inserted blocks keep rotation 0; the
    ///   aligned form is the deliberate alternative.
    /// * `PolylineWidth` **0** — the hairline PLINE default, exactly the width
    ///   every captured polyline stored before the parameter existed (and a
    ///   *valid* value, so the default can never limp into a forced refusal).
    /// * `StretchWindow` **0 (rectangle)** — AutoCAD's default two-corner crossing
    ///   window, exactly the capture this build had before the polygon/lasso
    ///   wiring (a *valid* closed-set member, so the default is always accepted).
    ///
    /// Note the fill-angle range (ADR 0016 decision A): the legal values are
    /// `0 < |angle| <= 360`, so the full-circle **default 360 is re-settable** (a
    /// user who steps away from it can return to it), while `0` and any value
    /// beyond a single turn (`±720`, …) are refused with no implicit wrap.
    pub fn default_value(self) -> ToolValue {
        match self {
            Self::PolygonSides => ToolValue::Number(4.0),
            Self::FilletRadius => ToolValue::Number(0.0),
            Self::ChamferDistanceA => ToolValue::Number(0.0),
            Self::ChamferDistanceB => ToolValue::Number(0.0),
            Self::AlignScale => ToolValue::Flag(false),
            Self::ArrayRows => ToolValue::Number(1.0),
            Self::ArrayColumns => ToolValue::Number(1.0),
            Self::ArrayRowSpacing => ToolValue::Number(0.0),
            Self::ArrayColumnSpacing => ToolValue::Number(0.0),
            Self::ArrayItems => ToolValue::Number(1.0),
            Self::ArrayFillAngle => ToolValue::Number(360.0),
            Self::ArrayRotateItems => ToolValue::Flag(false),
            Self::HatchPatternType => ToolValue::Number(HATCH_PATTERN_TYPE_SOLID),
            Self::HatchPattern => ToolValue::Number(1.0),
            Self::HatchSpacing => ToolValue::Number(1.0),
            Self::HatchAngle => ToolValue::Number(0.0),
            Self::HatchDouble => ToolValue::Flag(false),
            Self::HatchStyle => ToolValue::Number(HATCH_STYLE_NORMAL),
            Self::TextHeight => ToolValue::Number(TEXT_DEFAULT_HEIGHT),
            Self::HatchGradientKind => ToolValue::Number(HATCH_GRADIENT_LINEAR),
            Self::HatchGradientAngle => ToolValue::Number(0.0),
            Self::HatchGradientColorA => ToolValue::Number(HATCH_GRADIENT_DEFAULT_ACI_A),
            Self::HatchGradientColorB => ToolValue::Number(HATCH_GRADIENT_DEFAULT_ACI_B),
            Self::TextRotation => ToolValue::Number(TEXT_DEFAULT_ROTATION_DEGREES),
            Self::MTextAttachment => ToolValue::Number(MTEXT_ATTACHMENT_TOP_LEFT),
            Self::DivideSegments => ToolValue::Number(2.0),
            Self::LengthenMode => ToolValue::Number(LENGTHEN_MODE_DELTA),
            Self::LengthenValue => ToolValue::Number(1.0),
            Self::ScaleTextFactor => ToolValue::Number(1.0),
            Self::DimRotation => ToolValue::Number(0.0),
            Self::AlignPairs => ToolValue::Number(2.0),
            Self::BreakFirstPoint => ToolValue::Flag(false),
            Self::DivideUseBlock => ToolValue::Flag(false),
            Self::DivideAlignBlock => ToolValue::Flag(false),
            Self::PolylineWidth => ToolValue::Number(0.0),
            Self::StretchWindow => ToolValue::Number(STRETCH_WINDOW_RECT),
            // Zero is the documented "unset" sentinel for both LINE rows: the
            // capture then keeps the cursor's own endpoint/direction.
            Self::LineLength => ToolValue::Number(0.0),
            Self::LineAngle => ToolValue::Number(0.0),
            Self::RectWidth => ToolValue::Number(0.0),
            Self::RectHeight => ToolValue::Number(0.0),
            Self::CircleRadius => ToolValue::Number(0.0),
            Self::RotateAngle => ToolValue::Number(0.0),
            Self::MoveDistance => ToolValue::Number(0.0),
            Self::ScaleFactor => ToolValue::Number(0.0),
            Self::OffsetDistance => ToolValue::Number(0.0),
            Self::PressPullDistance => ToolValue::Number(0.0),
            Self::ExtrudeDistance => ToolValue::Number(0.0),
            Self::RevolveAngle => ToolValue::Number(360.0),
            Self::RevolveAxis => ToolValue::Number(0.0),
            Self::ExplodeDistance => ToolValue::Number(0.0),
            Self::WeldSymbolKind => ToolValue::Number(0.0),
            Self::WeldSymbolLength => ToolValue::Number(40.0),
            Self::WeldSymbolAngle => ToolValue::Number(45.0),
            Self::DatumPlaneAxis => ToolValue::Number(2.0),
            Self::DatumPlaneOffset => ToolValue::Number(0.0),
            Self::DatumAxisAxis => ToolValue::Number(2.0),
            Self::DatumAxisOffset => ToolValue::Number(0.0),
            Self::DraftCheckAxis => ToolValue::Number(2.0),
            Self::DraftCheckMinAngle => ToolValue::Number(1.0),
            Self::ThickenDistance => ToolValue::Number(1.0),
            // Zero is the documented "no twist" default: the section keeps its
            // initial orientation exactly as before this parameter existed.
            Self::SweepTwist => ToolValue::Number(0.0),
            Self::SweepTwistLaw => ToolValue::Number(SWEEP_TWIST_LAW_LINEAR),
            // Zero is the documented "analytic circle" sentinel: the command
            // stores the same `Circle` it always did; a positive side count
            // switches the commit to a segmented closed polyline.
            Self::CircleSides => ToolValue::Number(0.0),
            // `0` = no array; the ordinary in-place MOVE.
            Self::MoveArrayCount => ToolValue::Number(0.0),
            // `0` = external (`x`/`*`); `1` = internal (`/`).
            Self::MoveArrayMode => ToolValue::Number(0.0),
            // Transient lock keys: the defaults are never read (the session
            // routes these keys to the live step's lock before the store).
            Self::DynLockX | Self::DynLockY | Self::DynLockDistance | Self::DynLockAngle => {
                ToolValue::Number(0.0)
            }
            Self::DynLockClear => ToolValue::Flag(false),
            // Zero is the documented one-sided default: the signed distance
            // keeps its usual direction and magnitude.
            Self::ExtrudeSymmetric => ToolValue::Number(0.0),
        }
    }

    /// Whether this key addresses the transient dynamic-input lock set.
    pub fn is_dyn_lock(self) -> bool {
        matches!(
            self,
            Self::DynLockX
                | Self::DynLockY
                | Self::DynLockDistance
                | Self::DynLockAngle
                | Self::DynLockClear
        )
    }

    /// The dynamic-input field this key locks, or `None` for a non-lock key and
    /// for [`Self::DynLockClear`].
    pub fn dyn_lock_field(self) -> Option<crate::dyn_input::DynFieldKind> {
        use crate::dyn_input::DynFieldKind;
        match self {
            Self::DynLockX => Some(DynFieldKind::X),
            Self::DynLockY => Some(DynFieldKind::Y),
            Self::DynLockDistance => Some(DynFieldKind::Distance),
            Self::DynLockAngle => Some(DynFieldKind::Angle),
            _ => None,
        }
    }
}
/// An integral value within an inclusive `[low, high]` bound.
pub(crate) fn integer_in_range(
    parameter: ToolParameter,
    number: f64,
    low: i64,
    high: i64,
) -> CadResult<()> {
    if number.is_finite() && number.fract() == 0.0 && number >= low as f64 && number <= high as f64
    {
        Ok(())
    } else {
        Err(CadError::InvalidInput(format!(
            "tool parameter '{}' must be an integer between {low} and {high}, got {number}",
            parameter.key()
        )))
    }
}
/// An integral value with a lower bound and no upper bound.
pub(crate) fn integer_at_least(parameter: ToolParameter, number: f64, low: i64) -> CadResult<()> {
    if number.is_finite() && number.fract() == 0.0 && number >= low as f64 {
        Ok(())
    } else {
        Err(CadError::InvalidInput(format!(
            "tool parameter '{}' must be an integer >= {low}, got {number}",
            parameter.key()
        )))
    }
}
/// A finite value with a lower bound.
pub(crate) fn finite_at_least(parameter: ToolParameter, number: f64, low: f64) -> CadResult<()> {
    if number.is_finite() && number >= low {
        Ok(())
    } else {
        Err(CadError::InvalidInput(format!(
            "tool parameter '{}' must be finite and >= {low}, got {number}",
            parameter.key()
        )))
    }
}
/// Any finite value.
pub(crate) fn finite(parameter: ToolParameter, number: f64) -> CadResult<()> {
    if number.is_finite() {
        Ok(())
    } else {
        Err(CadError::InvalidInput(format!(
            "tool parameter '{}' must be finite, got {number}",
            parameter.key()
        )))
    }
}
/// A finite value **strictly above** `low` (the HATCH spacing: a zero or negative
/// spacing has no line family and is refused, never clamped to a minimum).
pub(crate) fn finite_greater_than(
    parameter: ToolParameter,
    number: f64,
    low: f64,
) -> CadResult<()> {
    if number.is_finite() && number > low {
        Ok(())
    } else {
        Err(CadError::InvalidInput(format!(
            "tool parameter '{}' must be finite and > {low}, got {number}",
            parameter.key()
        )))
    }
}
/// A finite value that is **not zero** (the LENGTHEN amount: a zero change is a
/// no-op and is refused instead of being accepted silently). Both signs are
/// legal at this level; the command narrows Percent/Total to positive values.
pub(crate) fn finite_non_zero(parameter: ToolParameter, number: f64) -> CadResult<()> {
    if number.is_finite() && number != 0.0 {
        Ok(())
    } else {
        Err(CadError::InvalidInput(format!(
            "tool parameter '{}' must be finite and non-zero, got {number}",
            parameter.key()
        )))
    }
}
