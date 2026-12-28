//! The typed `HOLE <x> <y> <diameter> <depth|THROUGH>
//! [CBORE <diameter> <depth> | CSINK <diameter> <angle>] [THREAD <nominal>]`
//! grammar, its `HOLE POINT <diameter> <depth|THROUGH> [...]
//! [THREAD <nominal>]` selected-sketch-point form and its `HOLE FACE <diameter>
//! <depth|THROUGH> [...] [THREAD <nominal>]` selected-planar-face form.
//! `THREAD` takes a positive numeric nominal diameter, one standard metric
//! coarse or fine thread name (`M3`, `M3x0.35`, `M4`, `M4x0.5`, `M5`,
//! `M5x0.5`, `M6`, `M6x0.75`, `M8`, `M8x1`, `M10`, `M10x1.25`, `M12`,
//! `M12x1.25`, `M14x1.5`, `M16`, `M16x1.5`, `M18x1.5`, `M20`, `M20x1.5`,
//! `M24`, `M24x2`, `M30`, `M30x2`, `M36`, `M36x3`), one unified inch
//! UNC/UNF thread name (`#4-40`, `#6-32`, `#8-32`, `#10-24`, `#10-32`,
//! `1/4-20`, `1/4-28`, `5/16-18`, `5/16-24`, `3/8-16`, `3/8-24`, `7/16-14`,
//! `1/2-13`, `1/2-20`, `5/8-11`, `3/4-10`, `3/4-16`, `7/8-9`, `7/8-14`, `1-8`,
//! `1-12`, `1-1/4-7`, `1-1/4-12`), one BSPP parallel pipe thread name
//! (`G1/8`, `G1/4`, `G3/8`, `G1/2`, `G3/4`, `G1`, `G1-1/4`, `G1-1/2`, `G2`),
//! one BSPT taper pipe thread name (`R1/8`, `R1/4`, `R3/8`, `R1/2`,
//! `R3/4`, `R1`, `R1-1/4`, `R1-1/2`, `R2`) or one NPT taper pipe thread name
//! (`NPT1/8`, `NPT1/4`, `NPT3/8`, `NPT1/2`, `NPT3/4`, `NPT1`, `NPT1-1/4`,
//! `NPT1-1/2`, `NPT2`). The BSPP `G`, BSPT `R` and NPT tables stay separate;
//! only the canonical slash/hyphen spelling is accepted (`R`/`r` and
//! `NPT`/`npt` case-insensitive), and none enters custom M/Tr parsing.
//! A custom metric thread `M<major>x<pitch>` (case-insensitive `M`/`m` and
//! `x`/`X`) or a custom metric trapezoidal thread `Tr<major>x<pitch>`
//! (case-insensitive `Tr`/`TR`/`tr` and `x`/`X`) is accepted when both numbers
//! are finite and positive, the pitch is smaller than the major diameter and
//! neither exceeds `HOLE_MAX_DEPTH`; its canonical name (`M7x1`,
//! `M7.5x1.25`, `Tr10x2`) is stored in `thread_standard` and the major
//! diameter in `thread_nominal`. The table check runs first, so a listed
//! standard keeps its table nominal. The host derives the custom tap-drill
//! diameter as `major - pitch`.
//! Standard names are matched case-insensitively; the canonical metric name
//! (uppercase `M`, lowercase `x`), the canonical inch name (number sign,
//! slash and hyphen kept), the canonical BSPP pipe name (uppercase `G`,
//! slash and hyphen kept), the canonical BSPT pipe name (uppercase `R`,
//! slash and hyphen kept) or the canonical NPT pipe name (uppercase `NPT`,
//! slash and hyphen kept) is stored in `thread_standard` and its nominal
//! diameter in `thread_nominal`.
//!
//! This module only checks the token shape and the numeric bounds the seam can
//! carry. The selection, the body's display bounds, whether the centre is
//! inside the body, the cross-value counterbore/countersink rules (wider than
//! the main hole, shallower than a blind hole), the `(0, 180)` degree cone
//! angle and the thread-nominal-must-exceed-the-main-diameter rule stay
//! command-level named refusals in `cad-app`. The `FACE` form takes the same
//! optional trailing options as `POINT`: at most one `CBORE`/`CSINK` pair
//! followed by an optional `THREAD <nominal>` pair, so a lone payload can never
//! carry both counterbore/countersink options (a directly built payload with
//! both stays `hole.counterbore_csink` at the host).

use cad_app::{HoleCounterbore, HoleCountersink, HoleInput};

use super::parse_signed_decimal;

/// The `HOLE` selector.
pub const HOLE_SELECTOR: &str = "HOLE";
/// Largest accepted blind depth, matching the solid seam's extrude bound.
/// Also the largest accepted thread nominal diameter.
pub const HOLE_MAX_DEPTH: f64 = 1_000_000.0;

fn tokens(argument: &str) -> Vec<&str> {
    argument.split_whitespace().collect()
}

fn invalid_payload(argument: &str, form: &str) -> String {
    format!("hole.invalid_payload: {form}; got `{}`", argument.trim())
}

const EXPLICIT_FORM: &str = "HOLE needs <x> <y> <diameter> <depth|THROUGH> \
                             [CBORE <diameter> <depth> | CSINK <diameter> <angle>] \
                             [THREAD <nominal>]";
const POINT_FORM: &str = "HOLE POINT needs <diameter> <depth|THROUGH> \
                          [CBORE <diameter> <depth> | CSINK <diameter> <angle>] \
                          [THREAD <nominal>]";
const FACE_FORM: &str = "HOLE FACE needs <diameter> <depth|THROUGH> \
                         [CBORE <diameter> <depth> | CSINK <diameter> <angle>] \
                         [THREAD <nominal>]";

/// Standard metric coarse and fine thread names and nominal diameters (26).
/// The host's authoritative table (with pitch and tap-drill diameter) is
/// `crates/cad-app/src/app_hole/thread.rs`; this grammar mirror only resolves
/// the name to the nominal stored in `thread_nominal`, and the front-end
/// `METRIC_THREADS`/`INCH_THREADS` mirror both tables for the panel.
const METRIC_THREAD_NAMES: [(&str, f64); 26] = [
    ("M3", 3.0),
    ("M3x0.35", 3.0),
    ("M4", 4.0),
    ("M4x0.5", 4.0),
    ("M5", 5.0),
    ("M5x0.5", 5.0),
    ("M6", 6.0),
    ("M6x0.75", 6.0),
    ("M8", 8.0),
    ("M8x1", 8.0),
    ("M10", 10.0),
    ("M10x1.25", 10.0),
    ("M12", 12.0),
    ("M12x1.25", 12.0),
    ("M14x1.5", 14.0),
    ("M16", 16.0),
    ("M16x1.5", 16.0),
    ("M18x1.5", 18.0),
    ("M20", 20.0),
    ("M20x1.5", 20.0),
    ("M24", 24.0),
    ("M24x2", 24.0),
    ("M30", 30.0),
    ("M30x2", 30.0),
    ("M36", 36.0),
    ("M36x3", 36.0),
];

/// Unified inch UNC/UNF thread names and nominal (major) diameters in
/// millimetres (23, including the numbered `#4`..`#10` sizes). The host's
/// authoritative table (with pitch and tap-drill diameter) is `INCH_THREADS`
/// in `crates/cad-app/src/app_hole/thread.rs`; the front-end `INCH_THREADS`
/// mirrors both tables for the panel.
const INCH_THREAD_NAMES: [(&str, f64); 23] = [
    ("#4-40", 2.8448),
    ("#6-32", 3.5052),
    ("#8-32", 4.1656),
    ("#10-24", 4.826),
    ("#10-32", 4.826),
    ("1/4-20", 6.35),
    ("1/4-28", 6.35),
    ("5/16-18", 7.9375),
    ("5/16-24", 7.9375),
    ("3/8-16", 9.525),
    ("3/8-24", 9.525),
    ("7/16-14", 11.1125),
    ("1/2-13", 12.7),
    ("1/2-20", 12.7),
    ("5/8-11", 15.875),
    ("3/4-10", 19.05),
    ("3/4-16", 19.05),
    ("7/8-9", 22.225),
    ("7/8-14", 22.225),
    ("1-8", 25.4),
    ("1-12", 25.4),
    ("1-1/4-7", 31.75),
    ("1-1/4-12", 31.75),
];

/// BSPP (ISO 228) parallel pipe thread names and nominal (major outside)
/// diameters in millimetres (9). The host's authoritative table (with
/// tap-drill diameter) is `PIPE_THREADS` in
/// `crates/cad-app/src/app_hole/thread.rs`; the front-end `PIPE_THREADS`
/// mirrors it for the panel.
const PIPE_THREAD_NAMES: [(&str, f64); 9] = [
    ("G1/8", 9.728),
    ("G1/4", 13.157),
    ("G3/8", 16.662),
    ("G1/2", 20.955),
    ("G3/4", 26.441),
    ("G1", 33.249),
    ("G1-1/4", 41.910),
    ("G1-1/2", 47.803),
    ("G2", 59.614),
];

/// BSPT (ISO 7-1 / BS 21) taper pipe thread names and nominal (major outside)
/// diameters in millimetres (9). The host's authoritative table (with
/// tap-drill diameter) is `BSPT_THREADS` in
/// `crates/cad-app/src/app_hole/thread.rs`; the front-end `BSPT_THREADS`
/// mirrors it for the panel. The table stays separate from BSPP `G` because
/// the tap drills differ (`G1/2` 19.0 vs `R1/2` 18.5).
const BSPT_THREAD_NAMES: [(&str, f64); 9] = [
    ("R1/8", 9.728),
    ("R1/4", 13.157),
    ("R3/8", 16.662),
    ("R1/2", 20.955),
    ("R3/4", 26.441),
    ("R1", 33.249),
    ("R1-1/4", 41.910),
    ("R1-1/2", 47.803),
    ("R2", 59.614),
];

/// NPT (ASME B1.20.1) taper pipe thread names and nominal (major outside)
/// diameters in millimetres (9). The host's authoritative table (with
/// tap-drill diameter) is `NPT_THREADS` in
/// `crates/cad-app/src/app_hole/thread.rs`; the front-end `NPT_THREADS`
/// mirrors it for the panel. The table stays separate from BSPP `G` and BSPT
/// `R` because the nominal sizes and tap drills differ (`NPT1/2` needs 18.259
/// while `G1/2` needs 19.0 and `R1/2` needs 18.5).
const NPT_THREAD_NAMES: [(&str, f64); 9] = [
    ("NPT1/8", 10.287),
    ("NPT1/4", 13.716),
    ("NPT3/8", 17.145),
    ("NPT1/2", 21.336),
    ("NPT3/4", 26.670),
    ("NPT1", 33.401),
    ("NPT1-1/4", 42.164),
    ("NPT1-1/2", 48.260),
    ("NPT2", 60.325),
];

/// Resolve one standard metric coarse or fine thread name case-insensitively.
fn metric_thread_name(token: &str) -> Option<(&'static str, f64)> {
    METRIC_THREAD_NAMES
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(token))
        .copied()
}

/// Resolve one unified inch UNC/UNF thread name case-insensitively.
fn inch_thread_name(token: &str) -> Option<(&'static str, f64)> {
    INCH_THREAD_NAMES
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(token))
        .copied()
}

/// Resolve one BSPP parallel pipe thread name case-insensitively (`G`/`g`).
fn pipe_thread_name(token: &str) -> Option<(&'static str, f64)> {
    PIPE_THREAD_NAMES
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(token))
        .copied()
}

/// Resolve one BSPT taper pipe thread name case-insensitively (`R`/`r`).
fn bspt_thread_name(token: &str) -> Option<(&'static str, f64)> {
    BSPT_THREAD_NAMES
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(token))
        .copied()
}

/// Resolve one NPT taper pipe thread name case-insensitively (`NPT`/`npt`).
fn npt_thread_name(token: &str) -> Option<(&'static str, f64)> {
    NPT_THREAD_NAMES
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(token))
        .copied()
}

/// Resolve one standard thread name (ISO metric coarse/fine, unified inch
/// UNC/UNF, BSPP parallel pipe, BSPT taper pipe or NPT taper pipe)
/// case-insensitively to its canonical name and nominal diameter.
fn thread_standard_name(token: &str) -> Option<(&'static str, f64)> {
    metric_thread_name(token)
        .or_else(|| inch_thread_name(token))
        .or_else(|| pipe_thread_name(token))
        .or_else(|| bspt_thread_name(token))
        .or_else(|| npt_thread_name(token))
}

/// Parse the `<major>x<pitch>` tail shared by the custom metric and custom
/// trapezoidal designations. Both numbers are finite positive plain decimals,
/// the pitch is smaller than the major diameter and neither exceeds
/// `HOLE_MAX_DEPTH`.
fn custom_thread_pair(rest: &str) -> Option<(f64, f64)> {
    let (major_text, pitch_text) = rest.split_once(['x', 'X'])?;
    let major = parse_signed_decimal(major_text)?;
    let pitch = parse_signed_decimal(pitch_text)?;
    if !(major.is_finite() && major > 0.0 && pitch.is_finite() && pitch > 0.0) {
        return None;
    }
    if pitch >= major || major > HOLE_MAX_DEPTH || pitch > HOLE_MAX_DEPTH {
        return None;
    }
    Some((major, pitch))
}

/// Resolve a custom metric designation `M<major>x<pitch>` (case-insensitive
/// `M`/`m` and `x`/`X`) to its canonical name, major diameter and pitch.
/// Both numbers are finite positive plain decimals, the pitch is smaller than
/// the major diameter and neither exceeds `HOLE_MAX_DEPTH`.
fn custom_metric_thread(token: &str) -> Option<(String, f64, f64)> {
    let rest = token.strip_prefix(['M', 'm'])?;
    let (major, pitch) = custom_thread_pair(rest)?;
    Some((format!("M{major}x{pitch}"), major, pitch))
}

/// Resolve a custom metric trapezoidal designation `Tr<major>x<pitch>`
/// (case-insensitive `Tr`/`TR`/`tr` and `x`/`X`) to its canonical name
/// (`Tr<major>x<pitch>`), major diameter and pitch. The digits follow the same
/// rules as [`custom_metric_thread`].
fn custom_trapezoidal_thread(token: &str) -> Option<(String, f64, f64)> {
    let mut chars = token.chars();
    let t = chars.next()?;
    let r = chars.next()?;
    if !matches!(t, 'T' | 't') || !matches!(r, 'r' | 'R') {
        return None;
    }
    let (major, pitch) = custom_thread_pair(chars.as_str())?;
    Some((format!("Tr{major}x{pitch}"), major, pitch))
}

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

/// Parse the optional trailing `THREAD <nominal|standard>` value. The caller
/// has already matched the keyword shape (case-insensitive). A standard name
/// returns its canonical name and nominal diameter; a numeric token
/// keeps the old numeric path with `thread_standard = None`.
fn parse_thread(nominal: &str) -> Result<(f64, Option<String>), String> {
    if let Some((name, value)) = thread_standard_name(nominal) {
        return Ok((value, Some(name.to_string())));
    }
    if let Some((name, major, _pitch)) =
        custom_metric_thread(nominal).or_else(|| custom_trapezoidal_thread(nominal))
    {
        return Ok((major, Some(name)));
    }
    let value = parse_signed_decimal(nominal).ok_or_else(|| {
        format!(
            "hole.thread: HOLE THREAD takes a positive finite nominal diameter, an ISO metric \
             coarse or fine thread M3, M3x0.35, M4, M4x0.5, M5, M5x0.5, M6, M6x0.75, M8, \
             M8x1, M10, M10x1.25, M12, M12x1.25, M14x1.5, M16, M16x1.5, M18x1.5, M20, \
             M20x1.5, M24, M24x2, M30, M30x2, M36, M36x3, a unified inch UNC/UNF \
             thread #4-40, #6-32, #8-32, #10-24, #10-32, 1/4-20, 1/4-28, 5/16-18, \
             5/16-24, 3/8-16, 3/8-24, 7/16-14, 1/2-13, 1/2-20, 5/8-11, 3/4-10, 3/4-16, \
             7/8-9, 7/8-14, 1-8, 1-12, 1-1/4-7, 1-1/4-12, a BSPP parallel pipe thread \
             G1/8, G1/4, G3/8, G1/2, G3/4, G1, G1-1/4, G1-1/2, G2, a BSPT taper pipe \
             thread R1/8, R1/4, R3/8, R1/2, R3/4, R1, R1-1/4, R1-1/2, R2, an NPT taper \
             pipe thread NPT1/8, NPT1/4, NPT3/8, NPT1/2, NPT3/4, NPT1, NPT1-1/4, \
             NPT1-1/2, NPT2, or a custom metric thread M<major>x<pitch> (positive finite \
             major and pitch, pitch < \
             major, both at most {HOLE_MAX_DEPTH}), or a custom trapezoidal thread \
             Tr<major>x<pitch> (positive finite major and pitch, pitch < major, both at \
             most {HOLE_MAX_DEPTH}); got {nominal}"
        )
    })?;
    if !(value.is_finite() && value > 0.0) {
        return Err(format!(
            "hole.thread: the thread nominal diameter must be a finite positive length, got {value}"
        ));
    }
    if value > HOLE_MAX_DEPTH {
        return Err(format!(
            "hole.thread: the thread nominal diameter must be at most {HOLE_MAX_DEPTH}, got {value}"
        ));
    }
    Ok((value, None))
}

/// Validate the diameter, depth and trailing options shared by all forms.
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
    Option<f64>,
    Option<String>,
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
    thread: Option<&str>,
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
    let (thread_nominal, thread_standard) = match thread {
        Some(nominal) => {
            let (value, standard) = parse_thread(nominal)?;
            (Some(value), standard)
        }
        None => (None, None),
    };
    Ok((
        diameter_value,
        depth_value,
        counterbore,
        countersink,
        thread_nominal,
        thread_standard,
    ))
}

/// `HOLE <x> <y> <diameter> <depth|THROUGH> [CBORE <diameter> <depth> |
/// CSINK <diameter> <angle>] [THREAD <nominal>]`: four tokens, optionally
/// followed by one `CBORE` or `CSINK` keyword (case-insensitive) and its two
/// values, optionally followed by `THREAD` (case-insensitive) and its nominal.
/// `x`/`y` are finite signed decimals, the main diameter is a finite positive
/// length, and the depth is either `THROUGH` (case-insensitive) or a finite
/// positive blind depth. A trailing counterbore takes a finite positive
/// diameter and a finite positive depth at most `HOLE_MAX_DEPTH`; a trailing
/// countersink takes a finite positive diameter and a finite positive angle
/// (the `(0, 180)` range is enforced by the host). `THREAD` takes either a
/// finite positive numeric length at most `HOLE_MAX_DEPTH` or a standard
/// thread name: an ISO metric coarse or fine name (`M3`..`M36x3`), a unified
/// inch UNC/UNF name (`#4-40`..`1-1/4-12`), a BSPP parallel pipe name
/// (`G1/8`..`G2`), a BSPT taper pipe name (`R1/8`..`R2`) or an NPT taper pipe
/// name (`NPT1/8`..`NPT2`), case-insensitive (the `G`/`R`/`NPT` pipe names
/// match only their canonical spelling: uppercase/lowercase `G`, `R` or `NPT`,
/// slash and hyphen kept; the three tables stay separate);
/// stored in its canonical form in `thread_standard` with its nominal in
/// `thread_nominal`. A custom metric `M<major>x<pitch>` or custom trapezoidal
/// `Tr<major>x<pitch>` (positive finite numbers, pitch smaller than the major
/// diameter, both at most `HOLE_MAX_DEPTH`) is also accepted and canonicalised
/// the same way. Whether the nominal exceeds the main diameter and whether the
/// main diameter is the standard or custom (`major - pitch`) tap drill are
/// enforced by the host.
///
/// `HOLE POINT <diameter> <depth|THROUGH> [CBORE ... | CSINK ...]
/// [THREAD <nominal|standard>]`: three tokens, optionally followed by one
/// option pair and optionally by `THREAD <nominal|standard>`. The centre comes from the
/// selected sketch point at command time, so `x`/`y` are `0.0` placeholders
/// and `center_from_point` is `true`. A missing, extra or non-numeric token is
/// `hole.invalid_payload`; the option pair keeps the same per-value codes.
///
/// `HOLE FACE <diameter> <depth|THROUGH> [CBORE ... | CSINK ...]
/// [THREAD <nominal|standard>]`: three tokens, optionally followed by one
/// option pair and optionally by `THREAD <nominal|standard>` (same shape as `POINT`). The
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
        let (base, extra, thread) = match &parts[1..] {
            [diameter, depth] => ([*diameter, *depth], None, None),
            [diameter, depth, keyword, first, second]
                if keyword.eq_ignore_ascii_case("CBORE")
                    || keyword.eq_ignore_ascii_case("CSINK") =>
            {
                ([*diameter, *depth], Some((*keyword, *first, *second)), None)
            }
            [diameter, depth, keyword, nominal] if keyword.eq_ignore_ascii_case("THREAD") => {
                ([*diameter, *depth], None, Some(*nominal))
            }
            [diameter, depth, keyword, first, second, thread_keyword, nominal]
                if (keyword.eq_ignore_ascii_case("CBORE")
                    || keyword.eq_ignore_ascii_case("CSINK"))
                    && thread_keyword.eq_ignore_ascii_case("THREAD") =>
            {
                (
                    [*diameter, *depth],
                    Some((*keyword, *first, *second)),
                    Some(*nominal),
                )
            }
            _ => return Err(invalid_payload(argument, POINT_FORM)),
        };
        let [diameter, depth] = base;
        let (diameter, depth, counterbore, countersink, thread_nominal, thread_standard) =
            parse_values(argument, diameter, depth, extra, thread, HoleForm::Point)?;
        return Ok(HoleInput {
            x: 0.0,
            y: 0.0,
            diameter,
            depth,
            counterbore,
            countersink,
            center_from_point: true,
            center_from_face: false,
            thread_nominal,
            thread_standard,
        });
    }
    if face_form {
        let (base, extra, thread) = match &parts[1..] {
            [diameter, depth] => ([*diameter, *depth], None, None),
            [diameter, depth, keyword, first, second]
                if keyword.eq_ignore_ascii_case("CBORE")
                    || keyword.eq_ignore_ascii_case("CSINK") =>
            {
                ([*diameter, *depth], Some((*keyword, *first, *second)), None)
            }
            [diameter, depth, keyword, nominal] if keyword.eq_ignore_ascii_case("THREAD") => {
                ([*diameter, *depth], None, Some(*nominal))
            }
            [diameter, depth, keyword, first, second, thread_keyword, nominal]
                if (keyword.eq_ignore_ascii_case("CBORE")
                    || keyword.eq_ignore_ascii_case("CSINK"))
                    && thread_keyword.eq_ignore_ascii_case("THREAD") =>
            {
                (
                    [*diameter, *depth],
                    Some((*keyword, *first, *second)),
                    Some(*nominal),
                )
            }
            _ => return Err(invalid_payload(argument, FACE_FORM)),
        };
        let [diameter, depth] = base;
        let (diameter, depth, counterbore, countersink, thread_nominal, thread_standard) =
            parse_values(argument, diameter, depth, extra, thread, HoleForm::Face)?;
        return Ok(HoleInput {
            x: 0.0,
            y: 0.0,
            diameter,
            depth,
            counterbore,
            countersink,
            center_from_point: false,
            center_from_face: true,
            thread_nominal,
            thread_standard,
        });
    }
    let (base, extra, thread) = match parts.as_slice() {
        [x, y, diameter, depth] => ([*x, *y, *diameter, *depth], None, None),
        [x, y, diameter, depth, keyword, first, second]
            if keyword.eq_ignore_ascii_case("CBORE") || keyword.eq_ignore_ascii_case("CSINK") =>
        {
            (
                [*x, *y, *diameter, *depth],
                Some((*keyword, *first, *second)),
                None,
            )
        }
        [x, y, diameter, depth, keyword, nominal] if keyword.eq_ignore_ascii_case("THREAD") => {
            ([*x, *y, *diameter, *depth], None, Some(*nominal))
        }
        [x, y, diameter, depth, keyword, first, second, thread_keyword, nominal]
            if (keyword.eq_ignore_ascii_case("CBORE") || keyword.eq_ignore_ascii_case("CSINK"))
                && thread_keyword.eq_ignore_ascii_case("THREAD") =>
        {
            (
                [*x, *y, *diameter, *depth],
                Some((*keyword, *first, *second)),
                Some(*nominal),
            )
        }
        _ => return Err(invalid_payload(argument, EXPLICIT_FORM)),
    };
    let [x, y, diameter, depth] = base;
    let x = parse_signed_decimal(x)
        .ok_or_else(|| format!("hole.coordinate: x is not a finite number: {x}"))?;
    let y = parse_signed_decimal(y)
        .ok_or_else(|| format!("hole.coordinate: y is not a finite number: {y}"))?;
    let (diameter, depth, counterbore, countersink, thread_nominal, thread_standard) =
        parse_values(argument, diameter, depth, extra, thread, HoleForm::Explicit)?;
    Ok(HoleInput {
        x,
        y,
        diameter,
        depth,
        counterbore,
        countersink,
        center_from_point: false,
        center_from_face: false,
        thread_nominal,
        thread_standard,
    })
}
