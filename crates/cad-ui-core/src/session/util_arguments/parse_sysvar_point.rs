#![allow(unused_imports, unused_macros)]
use super::*;

/// Parse a `SETVAR` point value: 2 or 3 finite plain decimals.
///
/// Components are separated by whitespace **or** a single comma, because both
/// spellings are natural on a command line (`SETVAR INSBASE 1,2` / `SETVAR
/// INSBASE 1 2`). An empty component is refused (it would shift the axes).
/// The count is bounded by the caller; anything else (an exponent, a sign-less
/// fraction of words, an empty component) is refused, never repaired. A missing
/// `z` is `0.0` — the only default, and the one DXF itself uses for a 2D point.
pub(crate) fn parse_sysvar_point(value: &str, min: usize, max: usize) -> Option<[f64; 3]> {
    let mut components: Vec<&str> = Vec::new();
    for token in value.split_whitespace() {
        for component in token.split(',') {
            if component.is_empty() {
                // An empty component (`1,,2`) would silently shift the axes.
                return None;
            }
            components.push(component);
        }
    }
    if components.len() < min || components.len() > max {
        return None;
    }
    let mut point = [0.0; 3];
    for (index, component) in components.iter().enumerate() {
        let parsed = super::super::commands::parse_signed_decimal(component)?;
        if !parsed.is_finite() {
            return None;
        }
        point[index] = parsed;
    }
    Some(point)
}
