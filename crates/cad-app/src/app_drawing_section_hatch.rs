//! Hatch line generation for `SECTIONVIEW`.
//!
//! The section view has three deterministic line patterns, all clipped to the
//! section rectangle by the same `clip_hatch_segment` and sharing one
//! `HATCH_CAP` candidate hatch-line budget (the four outline lines are not
//! counted):
//!
//! - `ANSI31` (and the omitted default): one family in the hatch direction with
//!   the historical normal step `spacing / sqrt(2) * scale`; the historical 45°
//!   / scale 1 loop is kept verbatim so the default section draws exactly the
//!   same coordinates as before.
//! - `ANSI32`: two **parallel** dashed families in the hatch direction, each
//!   with normal spacing `3 * step` (`step = spacing / sqrt(2) * scale`) and
//!   the second family shifted along the normal by `sqrt(2) * step` from the
//!   first; each candidate line is split into dashes of `step` separated by
//!   gaps of `step / 2` (the `.pat` `0.375 / .125 / -.0625` ratio), aligned to
//!   the global line parameter `t = p · direction`.
//! - `ANSI37`: two crossing families; family 1 is the historical single family
//!   at the hatch angle, family 2 is the same single family at
//!   `(angle + 90°) mod 180°` (so 45° gives the 135° family).
//!
//! The families are appended in that order (family 1 first). When a further
//! candidate line still lies inside the section rectangle after `HATCH_CAP`
//! candidate lines have been emitted, the loop stops and reports `truncated`;
//! the first `HATCH_CAP` candidate lines are kept, matching the historical
//! single-family behavior. If family 1 itself reaches `HATCH_CAP` with another
//! family-1 candidate line still inside the rectangle, family 2 is not
//! appended at all and the result still reports `truncated`. Family 2 only
//! runs when family 1 finished under the cap, and reports truncation
//! independently. A dashed candidate line counts once toward `HATCH_CAP`
//! regardless of how many dash segments it produces.

use crate::app_drawing_section::{normalized_hatch_angle, SectionPattern};

/// Maximum number of candidate hatch (not outline) lines drawn by one section
/// view; an ANSI32 dashed candidate line counts once.
pub(crate) const HATCH_CAP: usize = 40;

/// One hatch segment: `(start, end)` endpoints in section view coordinates.
pub(crate) type HatchSegment = ((f64, f64), (f64, f64));

/// The hatch segments and whether a candidate line was dropped at `HATCH_CAP`.
pub(crate) struct HatchGeometry {
    pub(crate) segments: Vec<HatchSegment>,
    pub(crate) truncated: bool,
}

/// Clip the hatch line `normal · p = offset` against the section rectangle.
/// `direction` is the unit line direction `(cos θ, sin θ)` and `normal` is
/// `(-sin θ, cos θ)`. Returns the endpoints of the inside span when it is
/// longer than the 1e-9 degeneracy tolerance.
fn clip_hatch_segment(
    x0: f64,
    x1: f64,
    y0: f64,
    y1: f64,
    direction: (f64, f64),
    normal: (f64, f64),
    offset: f64,
) -> Option<((f64, f64), (f64, f64))> {
    let mut low = f64::NEG_INFINITY;
    let mut high = f64::INFINITY;
    for (anchor, dir, min, max) in [
        (offset * normal.0, direction.0, x0, x1),
        (offset * normal.1, direction.1, y0, y1),
    ] {
        if dir.abs() < 1e-12 {
            if anchor < min || anchor > max {
                return None;
            }
        } else {
            let first = (min - anchor) / dir;
            let second = (max - anchor) / dir;
            low = low.max(first.min(second));
            high = high.min(first.max(second));
        }
    }
    if high - low <= 1e-9 {
        return None;
    }
    let point = |t: f64| {
        (
            offset * normal.0 + t * direction.0,
            offset * normal.1 + t * direction.1,
        )
    };
    Some((point(low), point(high)))
}

/// One parallel hatch family: its direction and scale plus the spacing and
/// phase definitions relative to the historical `ANSI31` normal step
/// `spacing / sqrt(2) * scale`.
struct FamilySpec {
    angle_deg: f64,
    scale: f64,
    /// Multiplier of the historical normal step (1.0 = ANSI31, 3.0 = ANSI32).
    spacing_multiple: f64,
    /// Origin shift along the normal in units of the historical normal step.
    phase_steps: f64,
    /// Use the historical 45° / scale 1 `c = y - x` loop verbatim.
    legacy_45: bool,
    /// Optional `(dash, gap)` lengths in units of the historical normal step
    /// `step`; `None` draws the whole clipped span as one line.
    dashes: Option<(f64, f64)>,
}

/// Append one parallel family to `segments` (which starts with the four
/// outline lines). `lines_emitted` counts candidate hatch lines across all
/// families (the four outline lines are not counted; a dashed candidate line
/// counts once). Returns `true` exactly when the loop stopped because
/// `HATCH_CAP` candidate lines were already present while the next candidate
/// offset still lies inside the rectangle.
fn append_family(
    segments: &mut Vec<HatchSegment>,
    lines_emitted: &mut usize,
    x0: f64,
    x1: f64,
    y0: f64,
    y1: f64,
    spec: FamilySpec,
) -> bool {
    let FamilySpec {
        angle_deg,
        scale,
        spacing_multiple,
        phase_steps,
        legacy_45,
        dashes,
    } = spec;
    let spacing = (x1 - x0).max(y1 - y0) / 8.0;
    if spacing <= 1e-9 {
        return false;
    }
    if legacy_45 && angle_deg == 45.0 && scale == 1.0 {
        // Historical 45° hatch: the lines `y = x + c` have normal distance
        // `spacing / sqrt(2)` and step by `spacing` in `c`. Kept verbatim so
        // the default section view draws the exact same coordinates as before.
        let mut c = y0 - x1;
        loop {
            if *lines_emitted >= HATCH_CAP {
                return c <= y1 - x0;
            }
            if c > y1 - x0 {
                return false;
            }
            let start = x0.max(y0 - c);
            let end = x1.min(y1 - c);
            if end - start > 1e-9 {
                segments.push(((start, start + c), (end, end + c)));
                *lines_emitted += 1;
            }
            c += spacing;
        }
    }
    let theta = angle_deg.to_radians();
    let mut direction = (theta.cos(), theta.sin());
    if direction.0.abs() < 1e-12 {
        direction.0 = 0.0;
    }
    if direction.1.abs() < 1e-12 {
        direction.1 = 0.0;
    }
    let normal = (-direction.1, direction.0);
    // The legacy 45° family has normal spacing `spacing / sqrt(2)`; use the
    // same normal step for every angle, multiplied by the hatch scale factor.
    let step = spacing / std::f64::consts::SQRT_2 * scale;
    let family_step = step * spacing_multiple;
    let dash_spec = dashes.map(|(dash, gap)| (dash * step, gap * step));
    let mut offset_low = f64::INFINITY;
    let mut offset_high = f64::NEG_INFINITY;
    for (x, y) in [(x0, y0), (x1, y0), (x1, y1), (x0, y1)] {
        let offset = normal.0 * x + normal.1 * y;
        offset_low = offset_low.min(offset);
        offset_high = offset_high.max(offset);
    }
    let mut offset = offset_low + phase_steps * step;
    loop {
        if *lines_emitted >= HATCH_CAP {
            return offset <= offset_high;
        }
        if offset > offset_high {
            return false;
        }
        if let Some((a, b)) = clip_hatch_segment(x0, x1, y0, y1, direction, normal, offset) {
            match dash_spec {
                None => segments.push((a, b)),
                Some((dash, gap)) => {
                    append_dashed_span(segments, a, b, direction, normal, offset, dash, gap)
                }
            }
            *lines_emitted += 1;
        }
        offset += family_step;
    }
}

/// Split one clipped candidate line span `(a, b)` into dash segments.
///
/// `dash`/`gap` are already scaled lengths; `direction` is the unit line
/// direction and `normal` the unit normal such that every point of the line
/// is `offset * normal + t * direction` with the global line parameter
/// `t = p · direction`. Dash intervals are `[k * period, k * period + dash]`
/// for integer `k` (including negative `k`, so the phase is anchored at the
/// pattern origin `t = 0`). Only overlaps longer than the 1e-9 degeneracy
/// tolerance are emitted, in ascending `t` order; clipped boundary endpoints
/// reuse the exact clipped span endpoints.
fn append_dashed_span(
    segments: &mut Vec<HatchSegment>,
    a: (f64, f64),
    b: (f64, f64),
    direction: (f64, f64),
    normal: (f64, f64),
    offset: f64,
    dash: f64,
    gap: f64,
) {
    let period = dash + gap;
    if dash <= 1e-9 || period <= 1e-9 {
        return;
    }
    let t_a = a.0 * direction.0 + a.1 * direction.1;
    let t_b = b.0 * direction.0 + b.1 * direction.1;
    let (t_start, t_end, span_start, span_end) = if t_a <= t_b {
        (t_a, t_b, a, b)
    } else {
        (t_b, t_a, b, a)
    };
    let point = |t: f64| {
        (
            offset * normal.0 + t * direction.0,
            offset * normal.1 + t * direction.1,
        )
    };
    let mut k = (t_start / period).floor();
    loop {
        let dash_start = k * period;
        if dash_start >= t_end {
            break;
        }
        let dash_end = dash_start + dash;
        let lo = t_start.max(dash_start);
        let hi = t_end.min(dash_end);
        if hi - lo > 1e-9 {
            let start = if lo == t_start { span_start } else { point(lo) };
            let end = if hi == t_end { span_end } else { point(hi) };
            segments.push((start, end));
        }
        k += 1.0;
    }
}

/// Generate the outline plus the hatch segments for one section rectangle.
///
/// `angle_deg` is already normalized to `[0, 180)`; `scale` is validated by the
/// caller (finite, positive and at most `SECTION_HATCH_SCALE_MAX`). `pattern`
/// `None` is the historical `ANSI31` single family.
pub(crate) fn section_hatch(
    horizontal: (f64, f64),
    vertical: (f64, f64),
    angle_deg: f64,
    scale: f64,
    pattern: Option<SectionPattern>,
) -> HatchGeometry {
    let (x0, x1) = horizontal;
    let (y0, y1) = vertical;
    let mut segments: Vec<HatchSegment> = vec![
        ((x0, y0), (x1, y0)),
        ((x1, y0), (x1, y1)),
        ((x1, y1), (x0, y1)),
        ((x0, y1), (x0, y0)),
    ];
    let mut truncated = false;
    let mut lines_emitted = 0usize;
    match pattern.unwrap_or(SectionPattern::Ansi31) {
        SectionPattern::Ansi31 => {
            truncated = append_family(
                &mut segments,
                &mut lines_emitted,
                x0,
                x1,
                y0,
                y1,
                FamilySpec {
                    angle_deg,
                    scale,
                    spacing_multiple: 1.0,
                    phase_steps: 0.0,
                    legacy_45: true,
                    dashes: None,
                },
            );
        }
        SectionPattern::Ansi32 => {
            // Two parallel dashed families in the hatch direction: spacing
            // `3 * step` each, the second shifted by `sqrt(2) * step` along
            // the normal, dashes `step` / gaps `step / 2`.
            if append_family(
                &mut segments,
                &mut lines_emitted,
                x0,
                x1,
                y0,
                y1,
                FamilySpec {
                    angle_deg,
                    scale,
                    spacing_multiple: 3.0,
                    phase_steps: 0.0,
                    legacy_45: false,
                    dashes: Some((1.0, 0.5)),
                },
            ) {
                // Family 1 itself hit the cap: report truncation and stop
                // without appending family 2.
                truncated = true;
            } else {
                truncated = append_family(
                    &mut segments,
                    &mut lines_emitted,
                    x0,
                    x1,
                    y0,
                    y1,
                    FamilySpec {
                        angle_deg,
                        scale,
                        spacing_multiple: 3.0,
                        phase_steps: std::f64::consts::SQRT_2,
                        legacy_45: false,
                        dashes: Some((1.0, 0.5)),
                    },
                );
            }
        }
        SectionPattern::Ansi37 => {
            // Family 1 is the historical single family; family 2 crosses it at
            // `angle + 90°`, normalized to the same `[0, 180)` family.
            if append_family(
                &mut segments,
                &mut lines_emitted,
                x0,
                x1,
                y0,
                y1,
                FamilySpec {
                    angle_deg,
                    scale,
                    spacing_multiple: 1.0,
                    phase_steps: 0.0,
                    legacy_45: true,
                    dashes: None,
                },
            ) {
                // Family 1 itself hit the cap: report truncation and stop
                // without appending the crossing family 2.
                truncated = true;
            } else {
                let second = normalized_hatch_angle(angle_deg + 90.0);
                truncated = append_family(
                    &mut segments,
                    &mut lines_emitted,
                    x0,
                    x1,
                    y0,
                    y1,
                    FamilySpec {
                        angle_deg: second,
                        scale,
                        spacing_multiple: 1.0,
                        phase_steps: 0.0,
                        legacy_45: false,
                        dashes: None,
                    },
                );
            }
        }
    }
    HatchGeometry {
        segments,
        truncated,
    }
}
