#![allow(unused_imports, unused_macros)]
use super::*;

/// A value from a closed integer set, named in the refusal with its accepted
/// codes (`description` is the human-readable choice list).
pub(crate) fn closed_choice(
    parameter: ToolParameter,
    number: f64,
    choices: &[f64],
    description: &str,
) -> CadResult<()> {
    if number.is_finite() && number.fract() == 0.0 && choices.contains(&number) {
        Ok(())
    } else {
        Err(CadError::InvalidInput(format!(
            "tool parameter '{}' must be one of {description}, got {number}",
            parameter.key()
        )))
    }
}
/// An integer index into the **implemented** predefined pattern table.
///
/// The closed set is `1..=predefined_patterns().len()`, derived from the table
/// itself, so an accepted index always names a pattern that exists. A
/// non-integer, `0`, a negative value and anything past the last entry are all
/// refused by name — never clamped, rounded or mapped onto another pattern.
pub(crate) fn predefined_pattern_choice(parameter: ToolParameter, number: f64) -> CadResult<()> {
    let patterns = cad_domain::hatch::predefined_patterns();
    let high = patterns.len();
    if number.is_finite() && number.fract() == 0.0 && number >= 1.0 && number <= high as f64 {
        return Ok(());
    }
    let names = patterns
        .iter()
        .map(|pattern| pattern.name)
        .collect::<Vec<_>>()
        .join(", ");
    Err(CadError::InvalidInput(format!(
        "tool parameter '{}' must be an integer between 1 and {high} (the implemented predefined \
         patterns: {names}), got {number}",
        parameter.key()
    )))
}
/// A finite, non-zero angle no larger than one full turn (no implicit wrap).
///
/// The legal range is `0 < |angle| <= 360`: `360`/`-360` (a full turn) **are**
/// accepted — the documented default is the full-circle `360`, so it must be
/// re-settable — while `0`, `|angle| > 360` (`±720`, …) and non-finite values are
/// refused. The fill angle is always an explicitly-bounded sweep, never a
/// silently wrapped one.
pub(crate) fn fill_angle(parameter: ToolParameter, number: f64) -> CadResult<()> {
    if number.is_finite() && number != 0.0 && number.abs() <= 360.0 {
        Ok(())
    } else {
        Err(CadError::InvalidInput(format!(
            "tool parameter '{}' must be finite, non-zero and within a single turn \
             (0 < |angle| <= 360), got {number}",
            parameter.key()
        )))
    }
}
/// The fixed-width session store of every [`ToolParameter`].
///
/// Initialised to each parameter's documented default ([`ToolParameter::default_value`]);
/// the session owns one of these and is the single authority that validates
/// before writing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ToolParameterStore {
    values: [ToolValue; ToolParameter::COUNT],
}
impl ToolParameterStore {
    /// A store at every parameter's documented default.
    pub fn defaults() -> Self {
        let mut values = [ToolValue::Flag(false); ToolParameter::COUNT];
        for parameter in ToolParameter::ALL {
            values[parameter.index()] = parameter.default_value();
        }
        Self { values }
    }

    /// The current value of `parameter`.
    pub fn get(&self, parameter: ToolParameter) -> ToolValue {
        self.values[parameter.index()]
    }

    /// Write `parameter`'s value (no validation — the caller validates first).
    pub fn set(&mut self, parameter: ToolParameter, value: ToolValue) {
        self.values[parameter.index()] = value;
    }
}
impl Default for ToolParameterStore {
    fn default() -> Self {
        Self::defaults()
    }
}
