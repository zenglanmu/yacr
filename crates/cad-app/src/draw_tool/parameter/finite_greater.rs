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
