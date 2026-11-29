#![allow(unused_imports, unused_macros)]
use super::*;

/// The named, per-entity reasons an `MTEXT → Text` fold is `Partial` (ADR 0019
/// decision H).
///
/// The domain `Text` variant has no columns, background fill or drawing
/// direction, so those source properties are dropped. The old `Complete` claim
/// was false; these three stable machine keys are the honest reasons, and the
/// same set feeds a deduplicated import diagnostic.
///
/// Line spacing (DXF groups 44 + 73) used to be a fourth reason; it is now part
/// of the domain model ([`TextLineSpacing`]) and is carried, not dropped. The
/// only residual line-spacing gap is a degenerate factor, which has its own
/// narrower reason ([`DEGENERATE_LINE_SPACING_FACTOR`]).
pub(crate) const MTEXT_UNMODELLED: [&str; 3] = [
    "text.background_unsupported",
    "text.columns_unsupported",
    "text.drawing_direction_unsupported",
];
/// The named reason for an MTEXT whose line-spacing factor (DXF group 44) is
/// zero, negative or non-finite: such a value cannot be stored (it would
/// overlap or invert the baselines), so the neutral factor is used and the loss
/// is reported.
pub(crate) const DEGENERATE_LINE_SPACING_FACTOR: &str = "text.line_spacing_factor_degenerate";
/// The named reason for a TEXT whose DXF group-71 "upside-down" bit (0x4) is
/// set. The domain models only the "backward" bit (0x2 → `Text.mirrored`); a
/// vertical glyph flip is a different transform and is not folded into that
/// flag, so the flag is dropped and reported instead of guessed.
pub(crate) const UPSIDE_DOWN_TEXT_REASON: &str = "text.upside_down_unmodelled";
/// The named reason for any other unmodelled TEXT generation-flag bit.
pub(crate) const TEXT_GENERATION_FLAG_REASON: &str = "text.generation_flags_unmodelled";
/// Split DXF TEXT generation flags (group 71) into the modeled mirror bit and
/// the reasons for the bits this build cannot draw.
///
/// Bit `0x2` is "backward" and maps to [`cad_domain::SemanticGeometry::Text`]'s
/// `mirrored`; bit `0x4` is "upside-down" and every other bit has no model. The
/// latter are reported, never folded into `mirrored`.
pub(crate) fn text_generation_flags(flags: i16) -> (bool, Option<&'static str>) {
    let mirrored = flags & 0x2 != 0;
    let reason = if flags & 0x4 != 0 {
        Some(UPSIDE_DOWN_TEXT_REASON)
    } else if flags & !0x6 != 0 {
        Some(TEXT_GENERATION_FLAG_REASON)
    } else {
        None
    };
    (mirrored, reason)
}
/// Map DXF MTEXT line spacing into the domain model.
///
/// Group 44 is the factor and group 73 the style. The style has only the two
/// documented values and acadrust normalises every other group-73 value to "at
/// least", so no style is unrepresentable. A factor that is zero, negative or
/// non-finite cannot be stored (the write validator rejects it): the neutral
/// factor is used and `degenerate` is `true` so the caller can widen its
/// completeness and report the loss.
pub(crate) fn map_mtext_line_spacing(
    factor: f64,
    style: acadrust::entities::LineSpacingStyle,
) -> (TextLineSpacing, bool) {
    let style = match style {
        acadrust::entities::LineSpacingStyle::AtLeast => TextLineSpacingStyle::AtLeast,
        acadrust::entities::LineSpacingStyle::Exactly => TextLineSpacingStyle::Exactly,
    };
    match text_line_spacing_factor_from_dxf(factor) {
        Some(factor) => (TextLineSpacing { factor, style }, false),
        None => (
            TextLineSpacing {
                factor: DEFAULT_TEXT_LINE_SPACING_FACTOR,
                style,
            },
            true,
        ),
    }
}
impl<'a> ImporterBuilder<'a> {
    /// [`map_mtext_line_spacing`] plus the once-per-import report of a
    /// degenerate factor.
    pub(crate) fn mtext_line_spacing(
        &mut self,
        factor: f64,
        style: acadrust::entities::LineSpacingStyle,
    ) -> (TextLineSpacing, bool) {
        let (spacing, degenerate) = map_mtext_line_spacing(factor, style);
        if degenerate
            && self
                .reported_reasons
                .insert(DEGENERATE_LINE_SPACING_FACTOR.to_string())
        {
            self.diagnostics.push(Diagnostic {
                object: None,
                code: "import.text_partial".into(),
                message: format!(
                    "the MTEXT line-spacing factor (group 44) is {factor}, which cannot be stored; \
                     the neutral factor {DEFAULT_TEXT_LINE_SPACING_FACTOR} is used instead"
                ),
            });
        }
        (spacing, degenerate)
    }
}
