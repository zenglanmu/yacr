//! The typed `HOLE <x> <y> <diameter> <depth|THROUGH>
//! [CBORE <diameter> <depth> | CSINK <diameter> <angle>]` grammar, its
//! `HOLE POINT <diameter> <depth|THROUGH> [...]` selected-sketch-point form and
//! its `HOLE FACE <diameter> <depth|THROUGH> [...]` selected-planar-face form.
//!
//! This module only checks the token shape and the numeric bounds the seam can
//! carry. The selection, the body's display bounds, whether the centre is
//! inside the body, the cross-value counterbore/countersink rules (wider than
//! the main hole, shallower than a blind hole) and the `(0, 180)` degree cone
//! angle stay command-level named refusals in `cad-app`. The `FACE` form takes
//! the same optional trailing pair as `POINT`; both forms are three tokens or
//! six tokens, so a lone payload can never carry both options (a directly
//! built payload with both stays `hole.counterbore_csink` at the host).

use cad_app::{HoleCounterbore, HoleCountersink, HoleInput};

use super::parse_signed_decimal;

/// The `HOLE` selector.
pub const HOLE_SELECTOR: &str = "HOLE";
/// Largest accepted blind depth, matching the solid seam's extrude bound.
pub const HOLE_MAX_DEPTH: f64 = 1_000_000.0;

fn tokens(argument: &str) -> Vec<&str> {
    argument.split_whitespace().collect()
}

fn invalid_payload(argument: &str, form: &str) -> String {
    format!("hole.invalid_payload: {form}; got `{}`", argument.trim())
}

const EXPLICIT_FORM: &str = "HOLE needs <x> <y> <diameter> <depth|THROUGH> \
                             [CBORE <diameter> <depth> | CSINK <diameter> <angle>]";
const POINT_FORM: &str = "HOLE POINT needs <diameter> <depth|THROUGH> \
                          [CBORE <diameter> <depth> | CSINK <diameter> <angle>]";
const FACE_FORM: &str = "HOLE FACE needs <diameter> <depth|THROUGH> \
                         [CBORE <diameter> <depth> | CSINK <diameter> <angle>]";

/// Parse the optional trailing `CBORE <diameter> <depth>` or
/// `CSINK <diameter> <angle>` pair. The caller has already matched the
/// keyword shape (case-insensitive).
fn parse_extra(
    extra: Option<(&str, &str, &str)>,
) -> Result<(Option<HoleCounterbore>, Option<HoleCountersink>), String> {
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
    Ok((counterbore, countersink))
}

/// Validate the diameter, depth and trailing option shared by all forms.
///
/// In the `POINT`/`FACE` forms a non-numeric diameter or depth token is a
/// malformed payload (`hole.invalid_payload`) naming that form; a numeric but
/// out-of-range value keeps the per-value codes (`hole.diameter`,
/// `hole.depth`). The explicit-centre form keeps its original messages
/// verbatim.
type HoleValues = (
    f64,
    Option<f64>,
    Option<HoleCounterbore>,
    Option<HoleCountersink>,
);

#[derive(Clone, Copy, PartialEq, Eq)]
enum HoleForm {
    Explicit,
    Point,
    Face,
}

impl HoleForm {
    fn hint(self) -> &'static str {
        match self {
            HoleForm::Explicit => EXPLICIT_FORM,
            HoleForm::Point => POINT_FORM,
            HoleForm::Face => FACE_FORM,
        }
    }
}

fn parse_values(
    argument: &str,
    diameter: &str,
    depth: &str,
    extra: Option<(&str, &str, &str)>,
    form: HoleForm,
) -> Result<HoleValues, String> {
    let diameter_value = match parse_signed_decimal(diameter) {
        Some(value) => value,
        None if form != HoleForm::Explicit => return Err(invalid_payload(argument, form.hint())),
        None => return Err(format!("hole.diameter: not a number: {diameter}")),
    };
    if !(diameter_value.is_finite() && diameter_value > 0.0) {
        return Err(format!(
            "hole.diameter: the diameter must be a finite positive length, got {diameter_value}"
        ));
    }
    let depth_value = if depth.eq_ignore_ascii_case("THROUGH") {
        None
    } else {
        let value = match parse_signed_decimal(depth) {
            Some(value) => value,
            None if form != HoleForm::Explicit => {
                return Err(invalid_payload(argument, form.hint()))
            }
            None => return Err(format!("hole.depth: not a number or THROUGH: {depth}")),
        };
        if !(value.is_finite() && value > 0.0 && value <= HOLE_MAX_DEPTH) {
            return Err(format!(
                "hole.depth: the depth must be finite, positive and at most {HOLE_MAX_DEPTH}, \
                 got {value}"
            ));
        }
        Some(value)
    };
    let (counterbore, countersink) = parse_extra(extra)?;
    Ok((diameter_value, depth_value, counterbore, countersink))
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
/// `HOLE POINT <diameter> <depth|THROUGH> [CBORE ... | CSINK ...]`: three
/// tokens, optionally followed by one option pair. The centre comes from the
/// selected sketch point at command time, so `x`/`y` are `0.0` placeholders
/// and `center_from_point` is `true`. A missing, extra or non-numeric token is
/// `hole.invalid_payload`; the option pair keeps the same per-value codes.
///
/// `HOLE FACE <diameter> <depth|THROUGH> [CBORE ... | CSINK ...]`: three
/// tokens, optionally followed by one option pair (same shape as `POINT`). The
/// centre (the planar face centroid) and the cut direction (its inward normal)
/// come from the selected face at command time, so `x`/`y` are `0.0`
/// placeholders and `center_from_face` is `true`. A missing, extra or
/// non-numeric token is `hole.invalid_payload`; the option pair keeps the same
/// per-value codes as `POINT`/explicit.
///
/// The returned `Err` string is already a stable `hole.*` refusal.
pub fn parse_hole_argument(argument: &str) -> Result<HoleInput, String> {
    let parts = tokens(argument);
    let point_form = parts
        .first()
        .is_some_and(|first| first.eq_ignore_ascii_case("POINT"));
    let face_form = parts
        .first()
        .is_some_and(|first| first.eq_ignore_ascii_case("FACE"));
    if point_form {
        let (base, extra) = match &parts[1..] {
            [diameter, depth] => ([*diameter, *depth], None),
            [diameter, depth, keyword, first, second]
                if keyword.eq_ignore_ascii_case("CBORE")
                    || keyword.eq_ignore_ascii_case("CSINK") =>
            {
                ([*diameter, *depth], Some((*keyword, *first, *second)))
            }
            _ => return Err(invalid_payload(argument, POINT_FORM)),
        };
        let [diameter, depth] = base;
        let (diameter, depth, counterbore, countersink) =
            parse_values(argument, diameter, depth, extra, HoleForm::Point)?;
        return Ok(HoleInput {
            x: 0.0,
            y: 0.0,
            diameter,
            depth,
            counterbore,
            countersink,
            center_from_point: true,
            center_from_face: false,
        });
    }
    if face_form {
        let (base, extra) = match &parts[1..] {
            [diameter, depth] => ([*diameter, *depth], None),
            [diameter, depth, keyword, first, second]
                if keyword.eq_ignore_ascii_case("CBORE")
                    || keyword.eq_ignore_ascii_case("CSINK") =>
            {
                ([*diameter, *depth], Some((*keyword, *first, *second)))
            }
            _ => return Err(invalid_payload(argument, FACE_FORM)),
        };
        let [diameter, depth] = base;
        let (diameter, depth, counterbore, countersink) =
            parse_values(argument, diameter, depth, extra, HoleForm::Face)?;
        return Ok(HoleInput {
            x: 0.0,
            y: 0.0,
            diameter,
            depth,
            counterbore,
            countersink,
            center_from_point: false,
            center_from_face: true,
        });
    }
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
        _ => return Err(invalid_payload(argument, EXPLICIT_FORM)),
    };
    let [x, y, diameter, depth] = base;
    let x = parse_signed_decimal(x)
        .ok_or_else(|| format!("hole.coordinate: x is not a finite number: {x}"))?;
    let y = parse_signed_decimal(y)
        .ok_or_else(|| format!("hole.coordinate: y is not a finite number: {y}"))?;
    let (diameter, depth, counterbore, countersink) =
        parse_values(argument, diameter, depth, extra, HoleForm::Explicit)?;
    Ok(HoleInput {
        x,
        y,
        diameter,
        depth,
        counterbore,
        countersink,
        center_from_point: false,
        center_from_face: false,
    })
}
