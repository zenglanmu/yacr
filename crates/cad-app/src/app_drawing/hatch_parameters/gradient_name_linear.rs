#![allow(unused_imports, unused_macros)]
use super::*;

/// The gradient-kind name written for the `LINEAR` kind.
pub(crate) const GRADIENT_NAME_LINEAR: &str = "LINEAR";
/// The gradient-kind name written for the `SPHERICAL` kind.
///
/// `CYLINDER` is never written: the domain bakes it as spherical, so emitting it
/// would make one behaviour answer to two names.
pub(crate) const GRADIENT_NAME_SPHERICAL: &str = "SPHERICAL";
/// The fixed DXF `reserved` value (group 451) of a created gradient.
pub(crate) const GRADIENT_RESERVED: i32 = 0;
/// The fixed normalised ramp start (group 461) of a created gradient: no shift.
pub(crate) const GRADIENT_SHIFT: f64 = 0.0;
/// The pattern name written for a created user-defined pattern.
///
/// A user-defined fill synthesizes its one definition row from spacing/angle/
/// double, so it has no name in any pattern library; this is an opaque,
/// locale-neutral identity (ADR U-11: what AutoCAD prefers when a `76=0` hatch
/// carries both a name and definition rows is unverified). The definition rows
/// are the authoritative data.
pub(crate) const USER_DEFINED_PATTERN_NAME: &str = "USER";
/// Which fill the command must produce.
///
/// `Session` is the ordinary HATCH path: the fill kind comes from the session
/// `hatchPatternType`. `Gradient` is the GRADIENT path: it forces the gradient
/// fill and ignores the session pattern type/index/spacing, while still reading
/// the gradient channel (kind, angle, stops).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HatchFillMode {
    Session,
    Gradient,
}
/// The HATCH parameters read from the session typed channel.
pub(crate) struct HatchParameters {
    /// Whether this command forces the gradient fill (GRADIENT) or honours the
    /// session pattern type (HATCH).
    pub(crate) force_gradient: bool,
    pub(super) pattern_type: f64,
    /// The **1-based** index into the implemented predefined pattern table
    /// (`hatchPattern`); only read for `HATCH_PATTERN_TYPE_PREDEFINED`.
    pattern_index: f64,
    pub(crate) spacing: f64,
    /// Degrees on the channel (the AutoCAD prompt unit); the domain stores
    /// radians.
    pub(crate) angle_degrees: f64,
    pub(crate) double: bool,
    pub(crate) style: f64,
    /// Gradient kind closed set (`0` linear, `1` spherical); only read for
    /// `HATCH_PATTERN_TYPE_GRADIENT`.
    gradient_kind: f64,
    /// Gradient angle in **degrees** (the prompt unit). The entity stores
    /// radians, converted exactly once in [`HatchParameters::gradient`].
    pub(crate) gradient_angle_degrees: f64,
    /// The gradient start-stop colour as an ACI index (`hatchGradientColorA`).
    pub(crate) gradient_color_a: f64,
    /// The gradient end-stop colour as an ACI index (`hatchGradientColorB`).
    pub(crate) gradient_color_b: f64,
}
/// Read and defensively re-validate the HATCH typed parameters.
///
/// The parameter set is **fill-dependent**: a gradient never consults the
/// pattern spacing/angle (`scale_and_angle`), so a stale invalid spacing must
/// not refuse a gradient and likewise a stale invalid gradient colour must not
/// refuse a pattern. The channel already refuses those values at set time; this
/// re-validation is the defence in depth for a value injected past the channel.
///
/// The predefined pattern index is deliberately **not** re-validated here: it is
/// resolved in [`HatchParameters::fill`], which refuses an index outside the
/// implemented table with a message that names the index and the table (the
/// generic range refusal would hide which pattern set the command actually
/// implements).
pub(crate) fn hatch_parameters(session: &SessionState) -> CadResult<HatchParameters> {
    hatch_parameters_for(session, FillAxis::Session)
}
/// Read the parameters for the GRADIENT command: the same channel, with the
/// gradient fill forced regardless of the session pattern type.
pub(crate) fn gradient_parameters(session: &SessionState) -> CadResult<HatchParameters> {
    hatch_parameters_for(session, FillAxis::Gradient)
}
/// Read the parameters for a **typed pattern-name** creation
/// (`HATCH PATTERN <name>` / `HATCH PATTERNFILE <path> [<name>]`).
///
/// The pattern comes from the command line, so the session fill *type*
/// (`hatchPatternType`) is deliberately not read: a stale solid/gradient selector
/// can neither refuse nor silently change a named pattern. The pattern fill's own
/// parameters (scale = `hatchSpacing`, hatch-level angle, `HPDOUBLE`) and the
/// island style are still the session channel, exactly like the tool path.
pub(crate) fn pattern_parameters(session: &SessionState) -> CadResult<HatchParameters> {
    hatch_parameters_for(session, FillAxis::Pattern)
}
/// Which fill the parameters are being read for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FillAxis {
    /// The tool path: `hatchPatternType` decides the fill.
    Session,
    /// GRADIENT: the gradient fill is forced.
    Gradient,
    /// A typed pattern name: the command line supplies the pattern.
    Pattern,
}
pub(crate) fn hatch_parameters_for(
    session: &SessionState,
    axis: FillAxis,
) -> CadResult<HatchParameters> {
    let validate = |parameter: ToolParameter| -> CadResult<()> {
        parameter
            .validate(session.tool_parameter(parameter))
            .map_err(|error| match error {
                CadError::InvalidInput(message) => {
                    CadError::InvalidInput(format!("HATCH: {message}"))
                }
                other => other,
            })
    };
    // Always validated: the style and the flag. The fill selector itself is only
    // read on the session axis (it *is* the fill there); a forced gradient and a
    // typed pattern both override it, so a stale value must not refuse them.
    for parameter in [ToolParameter::HatchDouble, ToolParameter::HatchStyle] {
        validate(parameter)?;
    }
    if axis == FillAxis::Session {
        validate(ToolParameter::HatchPatternType)?;
    }
    let number = |parameter: ToolParameter| {
        session
            .tool_parameter(parameter)
            .number()
            .unwrap_or(f64::NAN)
    };
    let parameters = HatchParameters {
        force_gradient: axis == FillAxis::Gradient,
        pattern_type: number(ToolParameter::HatchPatternType),
        pattern_index: number(ToolParameter::HatchPattern),
        spacing: number(ToolParameter::HatchSpacing),
        angle_degrees: number(ToolParameter::HatchAngle),
        double: session
            .tool_parameter(ToolParameter::HatchDouble)
            .flag()
            .unwrap_or(false),
        style: number(ToolParameter::HatchStyle),
        gradient_kind: number(ToolParameter::HatchGradientKind),
        gradient_angle_degrees: number(ToolParameter::HatchGradientAngle),
        gradient_color_a: number(ToolParameter::HatchGradientColorA),
        gradient_color_b: number(ToolParameter::HatchGradientColorB),
    };
    let fill_parameters: &[ToolParameter] =
        if axis == FillAxis::Gradient || (axis == FillAxis::Session && parameters.is_gradient()) {
            &[
                ToolParameter::HatchGradientKind,
                ToolParameter::HatchGradientAngle,
                ToolParameter::HatchGradientColorA,
                ToolParameter::HatchGradientColorB,
            ]
        } else {
            &[ToolParameter::HatchSpacing, ToolParameter::HatchAngle]
        };
    for parameter in fill_parameters {
        validate(*parameter)?;
    }
    Ok(parameters)
}
impl HatchParameters {
    /// Whether the fill selector names a gradient (or this command forces one).
    pub(crate) fn is_gradient(&self) -> bool {
        self.force_gradient || self.pattern_type == HATCH_PATTERN_TYPE_GRADIENT
    }

    /// The gradient kind name actually written, or `None` when the stored code is
    /// outside the closed set.
    pub(crate) fn gradient_name(&self) -> Option<&'static str> {
        if self.gradient_kind == HATCH_GRADIENT_LINEAR {
            Some(GRADIENT_NAME_LINEAR)
        } else if self.gradient_kind == HATCH_GRADIENT_SPHERICAL {
            Some(GRADIENT_NAME_SPHERICAL)
        } else {
            None
        }
    }

    /// The predefined pattern the `hatchPattern` index names, or `None` when the
    /// index is not an implemented library entry.
    ///
    /// The channel already bounds the index to `1..=library length`, but the
    /// command re-resolves it (defence in depth) and refuses by name in
    /// [`Self::fill`]; nothing is clamped onto a neighbouring pattern.
    pub(crate) fn predefined(&self) -> Option<&'static PatternDefinition> {
        PatternLibrary::builtin()
            .pattern_at_index(self.pattern_index)
            .ok()
    }

    /// The two-colour gradient definition and its validation.
    ///
    /// Every field is re-validated here (the channel already refused an
    /// out-of-set value, so this is defence in depth) and the assembled
    /// definition is checked against `GradientDef::is_usable`, the same predicate
    /// the bake consults: a gradient this build could not render must be refused
    /// **by the command**, never deferred to "cannot build the hatch display".
    ///
    /// Spacing, double and style are deliberately not read: they belong to the
    /// pattern kinds and must not influence (or refuse) a gradient.
    fn gradient(&self) -> CadResult<HatchGradient> {
        let Some(name) = self.gradient_name() else {
            return Err(CadError::InvalidInput(format!(
                "HATCH gradient kind must be {HATCH_GRADIENT_LINEAR} (LINEAR) or \
                 {HATCH_GRADIENT_SPHERICAL} (SPHERICAL), got {}",
                self.gradient_kind
            )));
        };
        if !self.gradient_angle_degrees.is_finite() {
            return Err(CadError::InvalidInput(format!(
                "HATCH gradient angle must be finite, got {}",
                self.gradient_angle_degrees
            )));
        }
        // The single degrees -> radians conversion of this path. The import path
        // stores group 460 verbatim and never converts, so this is the only place
        // the two conventions meet (pinned by the create/export/reimport test).
        let angle_raw = self.gradient_angle_degrees.to_radians();
        let stops = vec![
            gradient_stop(0.0, self.gradient_color_a, "A")?,
            gradient_stop(1.0, self.gradient_color_b, "B")?,
        ];
        let kind = if name == GRADIENT_NAME_LINEAR {
            GradientKind::Linear
        } else {
            GradientKind::Spherical
        };
        let definition = GradientDef {
            kind,
            angle: angle_raw,
            shift: GRADIENT_SHIFT,
            single_color: false,
            tint: 0.0,
            stops: stops.clone(),
        };
        if !definition.is_usable() {
            return Err(CadError::InvalidInput(format!(
                "HATCH gradient definition is not usable ({} stop(s), angle {angle_raw}, shift \
                 {GRADIENT_SHIFT})",
                stops.len()
            )));
        }
        Ok(HatchGradient::TwoColor {
            name: name.to_string(),
            reserved: GRADIENT_RESERVED,
            angle_raw,
            shift: GRADIENT_SHIFT,
            stops,
        })
    }

    /// The pattern scale (`HPSCALE`) and angle, validated once for the two
    /// pattern kinds that use them (user-defined and predefined, and a typed
    /// pattern name).
    pub(crate) fn scale_and_angle(&self) -> CadResult<()> {
        if !self.spacing.is_finite() || self.spacing <= 0.0 {
            return Err(CadError::InvalidInput(format!(
                "HATCH spacing must be finite and > 0, got {}",
                self.spacing
            )));
        }
        if !self.angle_degrees.is_finite() {
            return Err(CadError::InvalidInput(format!(
                "HATCH pattern angle must be finite, got {}",
                self.angle_degrees
            )));
        }
        Ok(())
    }

    /// The fill definition and the DXF pattern type it must record.
    ///
    /// A solid fill records `Predefined` (`76=1`), matching the committed SOLID
    /// fixtures (a solid pattern has no user-defined definition rows). A
    /// user-defined fill records `UserDefined` (`76=0`) and carries the
    /// synthesized definition rows. A predefined fill (pattern type code `2`)
    /// records `Predefined` (`76=1`) and carries the rows of the parsed `.pat`
    /// library entry the index names. A gradient fill (pattern type code `3`) also
    /// records `Predefined` (`76=1`): a gradient HATCH is written as a solid fill
    /// plus the 450-470 block, so it has no definition rows (an **unverified**
    /// vendor convention, declared).
    ///
    /// The gradient branch comes **before** [`Self::scale_and_angle`]: a gradient
    /// has no line family, so a stale non-positive spacing must not refuse it and
    /// spacing/double/style must not affect it.
    pub(crate) fn fill(&self) -> CadResult<(HatchFill, HatchPatternType)> {
        if self.is_gradient() {
            return Ok((
                HatchFill::Gradient(self.gradient()?),
                HatchPatternType::Predefined,
            ));
        }
        if self.pattern_type == HATCH_PATTERN_TYPE_SOLID {
            return Ok((HatchFill::Solid, HatchPatternType::Predefined));
        }
        if self.pattern_type == HATCH_PATTERN_TYPE_PREDEFINED {
            self.scale_and_angle()?;
            // The index is resolved against the parsed `.pat` library; an index
            // outside it is refused by name (with the implemented set listed) and
            // never clamped onto a neighbouring pattern.
            let definition = PatternLibrary::builtin().pattern_at_index(self.pattern_index)?;
            let pattern =
                definition.to_hatch_pattern(self.spacing, self.angle_degrees, self.double);
            return Ok((HatchFill::Pattern(pattern), HatchPatternType::Predefined));
        }
        if self.pattern_type != HATCH_PATTERN_TYPE_USER_DEFINED {
            return Err(CadError::InvalidInput(format!(
                "HATCH pattern type must be {} (solid), {} (user-defined), {} (predefined) or {} \
                 (gradient), got {}",
                HATCH_PATTERN_TYPE_SOLID,
                HATCH_PATTERN_TYPE_USER_DEFINED,
                HATCH_PATTERN_TYPE_PREDEFINED,
                HATCH_PATTERN_TYPE_GRADIENT,
                self.pattern_type
            )));
        }
        self.scale_and_angle()?;
        let pattern = HatchPattern {
            name: USER_DEFINED_PATTERN_NAME.to_string(),
            angle: self.angle_degrees.to_radians(),
            scale: self.spacing,
            double: self.double,
            lines: vec![synthesized_user_defined_line()],
        };
        Ok((HatchFill::Pattern(pattern), HatchPatternType::UserDefined))
    }
}
/// The default two-colour linear gradient HATCHEDIT GRADIENT writes.
///
/// It is the same ramp the session channel's defaults describe (Linear, 0°,
/// ACI 1 red → ACI 5 blue, no shift), built without reading the session: an
/// edit replaces the fill with a deterministic default rather than borrowing
/// whatever fill settings the HATCH tool happens to hold. The ACI indices are
/// constants with canonical palette triples, so the stops are always usable.
pub(crate) fn default_gradient() -> HatchGradient {
    let stop = |value: f64, aci: f64, fallback: [u8; 3]| GradientStop {
        value,
        rgb: crate::property_value::rgb_for_aci(aci as u16).unwrap_or(fallback),
    };
    HatchGradient::TwoColor {
        name: GRADIENT_NAME_LINEAR.to_string(),
        reserved: GRADIENT_RESERVED,
        angle_raw: 0.0,
        shift: GRADIENT_SHIFT,
        stops: vec![
            stop(0.0, HATCH_GRADIENT_DEFAULT_ACI_A, [255, 0, 0]),
            stop(1.0, HATCH_GRADIENT_DEFAULT_ACI_B, [0, 0, 255]),
        ],
    }
}
/// One gradient colour stop resolved from an ACI index.
///
/// The `ToolValue` channel carries no colour type, so the stop colour arrives as
/// an integer ACI index and is resolved through the canonical palette here — one
/// conversion, never a caller-supplied triple. Index `0` is the ByBlock
/// placeholder with **no** sRGB triple ([`crate::property_value::rgb_for_aci`]
/// returns `None`), so it is refused by name instead of being written as black.
pub(crate) fn gradient_stop(value: f64, aci: f64, label: &str) -> CadResult<GradientStop> {
    if !aci.is_finite() || aci.fract() != 0.0 || !(0.0..=255.0).contains(&aci) {
        return Err(CadError::InvalidInput(format!(
            "HATCH gradient colour {label} must be an integer ACI index between 0 and 255, got \
             {aci}"
        )));
    }
    let index = aci as u16;
    let Some(rgb) = crate::property_value::rgb_for_aci(index) else {
        return Err(CadError::InvalidInput(format!(
            "HATCH gradient colour {label} ACI {index} is the ByBlock placeholder, not a colour \
             (use 1..=255)"
        )));
    };
    Ok(GradientStop { value, rgb })
}
/// One pattern-definition row at offset `(0, 1)` in pattern space.
///
/// This mirrors `cad_connector_acadrust::hatch::import_pattern`'s `76=0`/`78=0`
/// synthesis exactly: the hatch-level scale is then the line spacing, the
/// hatch-level angle rotates the family and the double flag adds the
/// perpendicular family in [`HatchPattern::families`]. The generated geometry is
/// **our implementation** (ADR U-1), not a documented AutoCAD formula.
pub(crate) fn synthesized_user_defined_line() -> HatchPatternLine {
    HatchPatternLine {
        angle: 0.0,
        base_x: 0.0,
        base_y: 0.0,
        offset_x: 0.0,
        offset_y: 1.0,
        dashes: Vec::new(),
    }
}
/// Map the closed-set style code to the domain style.
pub(crate) fn hatch_style(code: f64) -> CadResult<HatchStyle> {
    if code == HATCH_STYLE_NORMAL {
        Ok(HatchStyle::Normal)
    } else if code == HATCH_STYLE_OUTER {
        Ok(HatchStyle::Outer)
    } else if code == HATCH_STYLE_IGNORE {
        Ok(HatchStyle::Ignore)
    } else {
        Err(CadError::InvalidInput(format!(
            "HATCH style must be {HATCH_STYLE_NORMAL} (Normal), {HATCH_STYLE_OUTER} (Outer) or \
             {HATCH_STYLE_IGNORE} (Ignore), got {code}"
        )))
    }
}
