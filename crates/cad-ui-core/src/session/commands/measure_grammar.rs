//! The `MEASURE <distance>` grammar.
//!
//! `MEASURE` is the drawing command that **marks** one object at a fixed
//! arc-length interval ([`cad_app::CommandId::MeasurePoints`]); the distance /
//! angle / area inquiry keeps its own selectors (`DIST`, `AREA`,
//! `MEASUREGEOM DISTANCE`, …). The only admitted argument is the segment length,
//! one positive decimal — the object is the current selection, so the typed line
//! is the whole input and there is no second IPC.
//!
//! Block placement is not admitted: `MEASURE B …` / `MEASURE BLOCK …` falls
//! outside this grammar and the refusal sentence names DIVIDE's block option as
//! the supported path instead of pretending the argument was understood.

/// The `MEASURE` selector.
pub const MEASURE_SELECTOR: &str = "MEASURE";

/// Parse the one admitted `MEASURE` argument: a positive decimal length.
///
/// The value must be `> 0` and finite. `5`, `0.5` and `2.5` are lengths;
/// `0`, `-1`, `1e3`, `B` and anything with a second token are not, and the
/// command layer re-validates whatever arrives in the payload
/// (`measure.invalid_interval`), so this predicate only decides what the command
/// line admits.
pub fn parse_measure_argument(argument: &str) -> Option<f64> {
    let text = argument.trim();
    // The exact shape the chrome admits (`isPositiveDecimal`): a whole part of at
    // least one digit and an optional fraction of at least one digit. `5.`, `.5`,
    // `1e3` and `+3` are outside it on both sides, so the local admission and the
    // router grammar cannot disagree.
    let mut pieces = text.split('.');
    let whole = pieces.next().unwrap_or("");
    let fraction = pieces.next();
    if pieces.next().is_some() {
        return None;
    }
    if whole.is_empty() || !whole.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    if let Some(fraction) = fraction {
        if fraction.is_empty() || !fraction.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
    }
    let value: f64 = text.parse().ok()?;
    (value.is_finite() && value > 0.0).then_some(value)
}

/// The stable rejection reason for a `MEASURE` line outside the grammar.
///
/// ASCII only, and it states both the accepted form and the boundary: the length
/// is typed, block placement is DIVIDE's option, and nothing was written.
pub fn invalid_measure_argument_reason(text: &str) -> String {
    format!(
        "unsupported CAD command: {} (MEASURE takes one positive segment length, e.g. MEASURE 5; \
         the current selection is the object, and block placement is available through DIVIDE's \
         block option; nothing was changed)",
        text.trim()
    )
}
