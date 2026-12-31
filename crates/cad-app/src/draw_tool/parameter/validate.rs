//! `ToolParameter::validate`: the pure range/kind checks.
//!
//! Split out of `parameter.rs` to keep that module inside the code-size gate;
//! the method is an inherent impl, so every caller is unchanged.
use super::*;

impl ToolParameter {
    /// Validate `value` against this parameter's kind and legal range.
    ///
    /// Refuses **explicitly** (never a silent clamp) with a message naming the
    /// parameter and the accepted range, and refuses a `ToolValue` whose variant
    /// does not match the expected kind (for example a `Flag` for
    /// `PolygonSides`).
    pub fn validate(self, value: ToolValue) -> CadResult<()> {
        match (self, value) {
            (Self::PolygonSides, ToolValue::Number(number)) => {
                integer_in_range(self, number, 3, 1024)
            }
            (Self::FilletRadius, ToolValue::Number(number))
            | (Self::ChamferDistanceA, ToolValue::Number(number))
            | (Self::ChamferDistanceB, ToolValue::Number(number)) => {
                finite_at_least(self, number, 0.0)
            }
            (Self::ArrayRows, ToolValue::Number(number))
            | (Self::ArrayColumns, ToolValue::Number(number))
            | (Self::ArrayItems, ToolValue::Number(number)) => integer_at_least(self, number, 1),
            (Self::ArrayRowSpacing, ToolValue::Number(number))
            | (Self::ArrayColumnSpacing, ToolValue::Number(number)) => finite(self, number),
            (Self::ArrayFillAngle, ToolValue::Number(number)) => fill_angle(self, number),
            (Self::HatchPatternType, ToolValue::Number(number)) => closed_choice(
                self,
                number,
                &[
                    HATCH_PATTERN_TYPE_SOLID,
                    HATCH_PATTERN_TYPE_USER_DEFINED,
                    HATCH_PATTERN_TYPE_PREDEFINED,
                    HATCH_PATTERN_TYPE_GRADIENT,
                ],
                "0 (solid), 1 (user-defined), 2 (predefined) or 3 (gradient)",
            ),
            (Self::HatchPattern, ToolValue::Number(number)) => {
                predefined_pattern_choice(self, number)
            }
            (Self::HatchSpacing, ToolValue::Number(number)) => {
                finite_greater_than(self, number, 0.0)
            }
            (Self::HatchAngle, ToolValue::Number(number)) => finite(self, number),
            (Self::HatchStyle, ToolValue::Number(number)) => closed_choice(
                self,
                number,
                &[HATCH_STYLE_NORMAL, HATCH_STYLE_OUTER, HATCH_STYLE_IGNORE],
                "0 (Normal), 1 (Outer) or 2 (Ignore)",
            ),
            (Self::TextHeight, ToolValue::Number(number)) => finite_greater_than(self, number, 0.0),
            (Self::HatchGradientKind, ToolValue::Number(number)) => closed_choice(
                self,
                number,
                &[HATCH_GRADIENT_LINEAR, HATCH_GRADIENT_SPHERICAL],
                "0 (Linear) or 1 (Spherical)",
            ),
            (Self::HatchGradientAngle, ToolValue::Number(number)) => finite(self, number),
            // The ACI index is an integer in `0..=255`. Index `0` is the ByBlock
            // placeholder (no colour), so the command refuses it when it builds
            // the stop; the channel accepts the documented ACI domain.
            (Self::HatchGradientColorA, ToolValue::Number(number))
            | (Self::HatchGradientColorB, ToolValue::Number(number)) => {
                integer_in_range(self, number, 0, 255)
            }
            // Any finite degrees value: no implicit wrap, so a negative angle is
            // stored as the negative radian value. NaN/∞ are refused by name.
            (Self::TextRotation, ToolValue::Number(number)) => finite(self, number),
            // AutoCAD's nine attachment codes: an integer in `1..=9`. `0`, `10`,
            // a fraction and a non-finite value are refused by name — never
            // rounded and never folded onto another cell.
            (Self::MTextAttachment, ToolValue::Number(number)) => integer_in_range(
                self,
                number,
                MTEXT_ATTACHMENT_MIN as i64,
                MTEXT_ATTACHMENT_MAX as i64,
            ),
            (Self::AlignScale, ToolValue::Flag(_))
            | (Self::ArrayRotateItems, ToolValue::Flag(_))
            | (Self::HatchDouble, ToolValue::Flag(_)) => Ok(()),
            // DIVIDE: an integer in `2..=1024`. `1` would place no mark and
            // `1025` is a runaway count; both are refused by name, never clamped.
            (Self::DivideSegments, ToolValue::Number(number)) => {
                integer_in_range(self, number, 2, 1024)
            }
            // LENGTHEN mode: the four documented codes, read by name in the
            // refusal so a raw `7` cannot be mistaken for an amount.
            (Self::LengthenMode, ToolValue::Number(number)) => closed_choice(
                self,
                number,
                &[
                    LENGTHEN_MODE_DELTA,
                    LENGTHEN_MODE_PERCENT,
                    LENGTHEN_MODE_TOTAL,
                    LENGTHEN_MODE_DYNAMIC,
                ],
                "0 (Delta), 1 (Percent), 2 (Total) or 3 (Dynamic)",
            ),
            // LENGTHEN amount: finite and **non-zero**. A zero change is refused
            // rather than clamped into a no-op; Delta may be negative (shorten),
            // while the command additionally requires `> 0` for Percent/Total.
            (Self::LengthenValue, ToolValue::Number(number)) => finite_non_zero(self, number),
            // SCALETEXT factor: finite and **strictly positive**. `1.0` is a valid
            // value at the channel (the command refuses it as `scaletext.unchanged`
            // without a transaction); `0`, a negative value and NaN are refused
            // here, never clamped.
            (Self::ScaleTextFactor, ToolValue::Number(number)) => {
                finite_greater_than(self, number, 0.0)
            }
            // PLINE width: finite and non-negative. Zero is the hairline default
            // and a positive value is a real stroke; a negative or non-finite
            // width is refused here, never clamped.
            (Self::PolylineWidth, ToolValue::Number(number)) => finite_at_least(self, number, 0.0),
            // LINE's typed length is a real distance: `0` is the unset sentinel
            // and a negative value is refused by name.
            (Self::LineLength, ToolValue::Number(number)) => finite_at_least(self, number, 0.0),
            // LINE's typed direction is any finite degrees value (no implicit
            // wrap); `0` is stored as the unset sentinel.
            (Self::LineAngle, ToolValue::Number(number)) => finite(self, number),
            // RECTANG's typed extents are real distances: `0` is the unset
            // sentinel and a negative value is refused by name.
            // RECTANG's typed extents are **signed** magnitudes: a negative value
            // is the documented SketchUp "apply opposite to the indicated
            // direction" form, so both signs are accepted and `0` stays the unset
            // sentinel. The composition step folds the sign with the cursor's own
            // direction.
            (Self::RectWidth, ToolValue::Number(number))
            | (Self::RectHeight, ToolValue::Number(number)) => finite(self, number),
            (Self::CircleRadius, ToolValue::Number(number)) => finite_at_least(self, number, 0.0),
            // CIRCLE's side count: `0` keeps the analytic circle, otherwise an
            // integer `3..=1024`. `1`/`2`/fractions/NaN are refused by name.
            (Self::CircleSides, ToolValue::Number(number))
                if number.is_finite()
                    && number.fract() == 0.0
                    && (number == 0.0 || (3.0..=1024.0).contains(&number)) =>
            {
                Ok(())
            }
            (Self::CircleSides, ToolValue::Number(number)) => Err(CadError::InvalidInput(format!(
                "tool parameter '{}' must be 0 (analytic circle) or an integer between 3 and 1024, got {number}",
                self.key()
            ))),
            // MOVE array count: `0` off, otherwise an integer 1..=1024.
            (Self::MoveArrayCount, ToolValue::Number(number))
                if number.is_finite()
                    && number.fract() == 0.0
                    && (number == 0.0 || (1.0..=1024.0).contains(&number)) =>
            {
                Ok(())
            }
            (Self::MoveArrayCount, ToolValue::Number(number)) => Err(CadError::InvalidInput(
                format!(
                    "tool parameter '{}' must be 0 (no array) or an integer between 1 and 1024, got {number}",
                    self.key()
                ),
            )),
            // MOVE array spacing: 0 external, 1 internal.
            (Self::MoveArrayMode, ToolValue::Number(number)) => {
                closed_choice(self, number, &[0.0, 1.0], "0 (external x/*) or 1 (internal /)")
            }
            // ROTATE's absolute angle: any finite degrees value, no implicit
            // wrap; `0` is the unset sentinel.
            (Self::RotateAngle, ToolValue::Number(number)) => finite(self, number),
            // MOVE/OFFSET distances and SCALE's factor: `0` is the unset
            // sentinel, a negative value is refused by name.
            (Self::MoveDistance, ToolValue::Number(number))
            | (Self::ScaleFactor, ToolValue::Number(number))
            | (Self::OffsetDistance, ToolValue::Number(number)) => {
                finite_at_least(self, number, 0.0)
            }
            // PRESSPULL's signed distance: either sign is meaningful, `0` is the
            // unset sentinel (refused at execute, not here, so the control can be
            // cleared), and the seam's magnitude bound is the channel's bound.
            (Self::PressPullDistance, ToolValue::Number(number))
                if number.is_finite()
                    && number.abs() <= cad_kernel_adapter::MAX_OFFSET_FACE_DISTANCE =>
            {
                Ok(())
            }
            (Self::PressPullDistance, ToolValue::Number(number)) => {
                Err(CadError::InvalidInput(format!(
                    "tool parameter '{}' must be finite and at most {} in magnitude, got {number}",
                    self.key(),
                    cad_kernel_adapter::MAX_OFFSET_FACE_DISTANCE
                )))
            }
            // EXTRUDE's signed distance: same shape, with the seam's extrusion bound.
            (Self::ExtrudeDistance, ToolValue::Number(number))
                if number.is_finite()
                    && number.abs() <= cad_kernel_adapter::MAX_EXTRUDE_DISTANCE =>
            {
                Ok(())
            }
            (Self::ExtrudeDistance, ToolValue::Number(number)) => {
                Err(CadError::InvalidInput(format!(
                    "tool parameter '{}' must be finite and at most {} in magnitude, got {number}",
                    self.key(),
                    cad_kernel_adapter::MAX_EXTRUDE_DISTANCE
                )))
            }
            // EXTRUDE/EXTRUDECUT's mid-plane flag: 0 one side (default), 1 both
            // sides. Any other value (a fraction, a negative, a non-finite
            // number or non-numeric kind) is refused by name, never folded.
            (Self::ExtrudeSymmetric, ToolValue::Number(number)) => closed_choice(
                self,
                number,
                &[0.0, 1.0],
                "0 (one side) or 1 (both sides)",
            ),
            // REVOLVE angle: degrees, strictly positive and at most one turn.
            (Self::RevolveAngle, ToolValue::Number(number))
                if number.is_finite() && number > 0.0 && number <= 360.0 =>
            {
                Ok(())
            }
            (Self::RevolveAngle, ToolValue::Number(number)) => {
                Err(CadError::InvalidInput(format!(
                    "tool parameter '{}' must be finite and in (0, 360], got {number}",
                    self.key()
                )))
            }
            (Self::RevolveAxis, ToolValue::Number(number)) => {
                closed_choice(self, number, &[0.0, 1.0, 2.0], "0 (X), 1 (Y) or 2 (Z)")
            }
            (Self::ExplodeDistance, ToolValue::Number(number)) => {
                finite_at_least(self, number, 0.0)
            }
            (Self::WeldSymbolKind, ToolValue::Number(number)) => closed_choice(
                self,
                number,
                &[0.0, 1.0, 2.0, 3.0, 4.0, 5.0],
                "0 (FILLET), 1 (SQUARE), 2 (V), 3 (BEVEL), 4 (U) or 5 (J)",
            ),
            (Self::WeldSymbolLength, ToolValue::Number(number)) => {
                if number.is_finite() && number > 0.0 && number <= 1_000.0 {
                    Ok(())
                } else {
                    Err(CadError::InvalidInput(format!(
                        "tool parameter '{}' must be finite and within (0, 1000], got {number}",
                        self.key()
                    )))
                }
            }
            (Self::WeldSymbolAngle, ToolValue::Number(number)) => {
                if number.is_finite() && (0.0..=90.0).contains(&number) {
                    Ok(())
                } else {
                    Err(CadError::InvalidInput(format!(
                        "tool parameter '{}' must be finite and within [0, 90], got {number}",
                        self.key()
                    )))
                }
            }
            (Self::DatumPlaneAxis, ToolValue::Number(number)) => {
                closed_choice(self, number, &[0.0, 1.0, 2.0], "0 (X), 1 (Y) or 2 (Z)")
            }
            (Self::DatumPlaneOffset, ToolValue::Number(number)) => {
                if number.is_finite() && number.abs() <= 1_000_000.0 {
                    Ok(())
                } else {
                    Err(CadError::InvalidInput(format!(
                        "tool parameter '{}' must be finite and at most 1000000 in magnitude, got {number}",
                        self.key()
                    )))
                }
            }
            (Self::DatumAxisAxis, ToolValue::Number(number)) => {
                closed_choice(self, number, &[0.0, 1.0, 2.0], "0 (X), 1 (Y) or 2 (Z)")
            }
            (Self::DatumAxisOffset, ToolValue::Number(number)) => {
                if number.is_finite() && number.abs() <= 1_000_000.0 {
                    Ok(())
                } else {
                    Err(CadError::InvalidInput(format!(
                        "tool parameter '{}' must be finite and at most 1000000 in magnitude, got {number}",
                        self.key()
                    )))
                }
            }
            (Self::DraftCheckAxis, ToolValue::Number(number)) => {
                closed_choice(self, number, &[0.0, 1.0, 2.0], "0 (X), 1 (Y) or 2 (Z)")
            }
            (Self::DraftCheckMinAngle, ToolValue::Number(number)) => {
                if number.is_finite() && (0.0..=90.0).contains(&number) {
                    Ok(())
                } else {
                    Err(CadError::InvalidInput(format!(
                        "tool parameter '{}' must be finite and within [0, 90], got {number}",
                        self.key()
                    )))
                }
            }
            (Self::ThickenDistance, ToolValue::Number(number)) => {
                if number.is_finite() && number > 0.0 && number <= 1_000_000.0 {
                    Ok(())
                } else {
                    Err(CadError::InvalidInput(format!(
                        "tool parameter '{}' must be finite and within (0, 1000000], got {number}",
                        self.key()
                    )))
                }
            }
            (Self::SweepTwist, ToolValue::Number(number)) => {
                if number.is_finite() && number.abs() <= SWEEP_TWIST_MAX_DEGREES {
                    Ok(())
                } else {
                    Err(CadError::InvalidInput(format!(
                        "tool parameter '{}' must be finite and within [-{SWEEP_TWIST_MAX_DEGREES}, {SWEEP_TWIST_MAX_DEGREES}] degrees, got {number}",
                        self.key()
                    )))
                }
            }
            (Self::SweepTwistLaw, ToolValue::Number(number)) => closed_choice(
                self,
                number,
                &[
                    SWEEP_TWIST_LAW_LINEAR,
                    SWEEP_TWIST_LAW_PER_SEGMENT,
                    SWEEP_TWIST_LAW_EASED,
                ],
                "0 (linear), 1 (per segment) or 2 (eased)",
            ),
            // STRETCH window mode: the three documented shapes, read by name in
            // the refusal. `3`, a fraction and a negative code are refused, never
            // clamped onto a neighbouring shape.
            (Self::StretchWindow, ToolValue::Number(number)) => closed_choice(
                self,
                number,
                &[
                    STRETCH_WINDOW_RECT,
                    STRETCH_WINDOW_POLYGON,
                    STRETCH_WINDOW_LASSO,
                ],
                "0 (rectangle), 1 (polygon) or 2 (lasso)",
            ),
            // DIMROTATED's angle: any **finite** degrees value, no implicit wrap
            // and no normalisation (a negative angle is a legal rotation the other
            // way). NaN/±∞ are refused by name.
            (Self::DimRotation, ToolValue::Number(number)) => finite(self, number),
            // ALIGN pair count: the three documented shapes, read by name in the
            // refusal. `0`, `4` and a fraction are refused, never clamped.
            (Self::AlignPairs, ToolValue::Number(number)) => closed_choice(
                self,
                number,
                &[1.0, 2.0, 3.0],
                "1 (one pair), 2 (two pairs) or 3 (three pairs)",
            ),
            // BREAK `F` / DIVIDE block: booleans only.
            (Self::BreakFirstPoint, ToolValue::Flag(_))
            | (Self::DivideUseBlock, ToolValue::Flag(_))
            | (Self::DivideAlignBlock, ToolValue::Flag(_))
            | (Self::InterfereCreate, ToolValue::Flag(_)) => Ok(()),
            // Transient dynamic-input lock keys: the per-step range and field
            // applicability (positive distance, offered field, family conflict)
            // are validated by the session's `set_dyn_lock`; the channel table
            // only pins the value kind here.
            (Self::DynLockX, ToolValue::Number(number))
            | (Self::DynLockY, ToolValue::Number(number))
            | (Self::DynLockDistance, ToolValue::Number(number))
            | (Self::DynLockAngle, ToolValue::Number(number)) => finite(self, number),
            (Self::DynLockClear, ToolValue::Flag(_)) => Ok(()),
            // Any other pairing is a kind mismatch: a `Flag` for a numeric
            // parameter, or a `Number` for a flag parameter.
            _ => Err(CadError::InvalidInput(format!(
                "tool parameter '{}' takes a {}, got a {}",
                self.key(),
                self.kind().key(),
                value.kind().key()
            ))),
        }
    }
}
