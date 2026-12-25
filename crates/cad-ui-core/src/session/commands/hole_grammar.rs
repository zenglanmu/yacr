//! The typed `HOLE <x> <y> <diameter> <depth|THROUGH>` grammar.
//!
//! This module only checks the token shape and the numeric bounds the seam can
//! carry. The selection, the body's display bounds and whether the centre is
//! inside the body stay command-level named refusals in `cad-app`.

use cad_app::HoleInput;

use super::parse_signed_decimal;

/// The `HOLE` selector.
pub const HOLE_SELECTOR: &str = "HOLE";
/// Largest accepted blind depth, matching the solid seam's extrude bound.
pub const HOLE_MAX_DEPTH: f64 = 1_000_000.0;

fn tokens(argument: &str) -> Vec<&str> {
    argument.split_whitespace().collect()
}

/// `HOLE <x> <y> <diameter> <depth|THROUGH>`: exactly four tokens; finite
/// signed decimals for `x`/`y`, a finite positive diameter, and either
/// `THROUGH` (case-insensitive) or a finite positive blind depth.
///
/// The returned `Err` string is already a stable `hole.*` refusal.
pub fn parse_hole_argument(argument: &str) -> Result<HoleInput, String> {
    let parts = tokens(argument);
    let [x, y, diameter, depth] = parts.as_slice() else {
        return Err(format!(
            "hole.invalid_payload: HOLE needs <x> <y> <diameter> <depth|THROUGH>; got `{}`",
            argument.trim()
        ));
    };
    let x = parse_signed_decimal(x)
        .ok_or_else(|| format!("hole.coordinate: x is not a finite number: {x}"))?;
    let y = parse_signed_decimal(y)
        .ok_or_else(|| format!("hole.coordinate: y is not a finite number: {y}"))?;
    let diameter = parse_signed_decimal(diameter)
        .ok_or_else(|| format!("hole.diameter: not a number: {diameter}"))?;
    if !(diameter.is_finite() && diameter > 0.0) {
        return Err(format!(
            "hole.diameter: the diameter must be a finite positive length, got {diameter}"
        ));
    }
    let depth = if depth.eq_ignore_ascii_case("THROUGH") {
        None
    } else {
        let value = parse_signed_decimal(depth)
            .ok_or_else(|| format!("hole.depth: not a number or THROUGH: {depth}"))?;
        if !(value.is_finite() && value > 0.0 && value <= HOLE_MAX_DEPTH) {
            return Err(format!(
                "hole.depth: the depth must be finite, positive and at most {HOLE_MAX_DEPTH}, \
                 got {value}"
            ));
        }
        Some(value)
    };
    Ok(HoleInput {
        x,
        y,
        diameter,
        depth,
    })
}
