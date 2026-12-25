//! The typed `HOLE <x> <y> <diameter> <depth|THROUGH>
//! [CBORE <diameter> <depth> | CSINK <diameter> <angle>]` grammar.
//!
//! This module only checks the token shape and the numeric bounds the seam can
//! carry. The selection, the body's display bounds, whether the centre is
//! inside the body, the cross-value counterbore/countersink rules (wider than
//! the main hole, shallower than a blind hole) and the `(0, 180)` degree cone
//! angle stay command-level named refusals in `cad-app`.

use cad_app::{HoleCounterbore, HoleCountersink, HoleInput};

use super::parse_signed_decimal;

/// The `HOLE` selector.
pub const HOLE_SELECTOR: &str = "HOLE";
/// Largest accepted blind depth, matching the solid seam's extrude bound.
pub const HOLE_MAX_DEPTH: f64 = 1_000_000.0;

fn tokens(argument: &str) -> Vec<&str> {
    argument.split_whitespace().collect()
}

/// `HOLE <x> <y> <diameter> <depth|THROUGH> [CBORE <diameter> <depth> |
/// CSINK <diameter> <angle>]`: four tokens, optionally followed by one
/// `CBORE` or `CSINK` keyword (case-insensitive) and its two values. `x`/`y`
/// are finite signed decimals, the main diameter is a finite positive length,
/// and the depth is either `THROUGH` (case-insensitive) or a finite positive
/// blind depth. A trailing counterbore takes a finite positive diameter and a
/// finite positive depth at most `HOLE_MAX_DEPTH`; a trailing countersink
/// takes a finite positive diameter and a finite positive angle (the
/// `(0, 180)` range is enforced by the host).
///
/// The returned `Err` string is already a stable `hole.*` refusal.
pub fn parse_hole_argument(argument: &str) -> Result<HoleInput, String> {
    let parts = tokens(argument);
    let (base, extra) = match parts.as_slice() {
        [x, y, diameter, depth] => ([*x, *y, *diameter, *depth], None),
        [x, y, diameter, depth, keyword, first, second]
            if keyword.eq_ignore_ascii_case("CBORE") || keyword.eq_ignore_ascii_case("CSINK") =>
        {
            (
                [*x, *y, *diameter, *depth],
                Some((*keyword, *first, *second)),
            )
        }
        _ => {
            return Err(format!(
                "hole.invalid_payload: HOLE needs <x> <y> <diameter> <depth|THROUGH> \
                 [CBORE <diameter> <depth> | CSINK <diameter> <angle>]; got `{}`",
                argument.trim()
            ))
        }
    };
    let [x, y, diameter, depth] = base;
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
    let mut counterbore = None;
    let mut countersink = None;
    match extra {
        Some((keyword, first, second)) if keyword.eq_ignore_ascii_case("CBORE") => {
            let (cbore_diameter, cbore_depth) = (first, second);
            let cbore_diameter = parse_signed_decimal(cbore_diameter).ok_or_else(|| {
                format!("hole.counterbore_diameter: not a number: {cbore_diameter}")
            })?;
            if !(cbore_diameter.is_finite() && cbore_diameter > 0.0) {
                return Err(format!(
                    "hole.counterbore_diameter: the counterbore diameter must be a finite \
                     positive length, got {cbore_diameter}"
                ));
            }
            let cbore_depth = parse_signed_decimal(cbore_depth)
                .ok_or_else(|| format!("hole.counterbore_depth: not a number: {cbore_depth}"))?;
            if !(cbore_depth.is_finite() && cbore_depth > 0.0 && cbore_depth <= HOLE_MAX_DEPTH) {
                return Err(format!(
                    "hole.counterbore_depth: the counterbore depth must be finite, positive and \
                     at most {HOLE_MAX_DEPTH}, got {cbore_depth}"
                ));
            }
            counterbore = Some(HoleCounterbore {
                diameter: cbore_diameter,
                depth: cbore_depth,
            });
        }
        Some((_, first, second)) => {
            let (sink_diameter, sink_angle) = (first, second);
            let sink_diameter = parse_signed_decimal(sink_diameter).ok_or_else(|| {
                format!("hole.countersink_diameter: not a number: {sink_diameter}")
            })?;
            if !(sink_diameter.is_finite() && sink_diameter > 0.0) {
                return Err(format!(
                    "hole.countersink_diameter: the countersink diameter must be a finite \
                     positive length, got {sink_diameter}"
                ));
            }
            let sink_angle = parse_signed_decimal(sink_angle)
                .ok_or_else(|| format!("hole.countersink_angle: not a number: {sink_angle}"))?;
            if !(sink_angle.is_finite() && sink_angle > 0.0) {
                return Err(format!(
                    "hole.countersink_angle: the countersink angle must be a finite positive \
                     angle in degrees, got {sink_angle}"
                ));
            }
            countersink = Some(HoleCountersink {
                diameter: sink_diameter,
                angle: sink_angle,
            });
        }
        None => {}
    }
    Ok(HoleInput {
        x,
        y,
        diameter,
        depth,
        counterbore,
        countersink,
    })
}
