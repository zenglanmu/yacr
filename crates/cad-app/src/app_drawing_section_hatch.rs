//! Hatch line generation for `SECTIONVIEW`.
//!
//! The section view has three deterministic line patterns, all clipped to the
//! section rectangle by the same `clip_hatch_segment` and sharing one
//! `HATCH_CAP` total hatch-line budget (the four outline lines are not counted):
//!
//! - `ANSI31` (and the omitted default): one family in the hatch direction with
//!   the historical normal step `spacing / sqrt(2) * scale`; the historical 45°
//!   / scale 1 loop is kept verbatim so the default section draws exactly the
//!   same coordinates as before.
//! - `ANSI32`: two **parallel** families in the hatch direction, each with
//!   normal spacing `3 * step` (`step = spacing / sqrt(2) * scale`); the second
//!   family is shifted along the normal by `sqrt(2) * step` from the first
//!   (the deterministic local ANSI32 steel definition).
//! - `ANSI37`: two crossing families; family 1 is the historical single family
//!   at the hatch angle, family 2 is the same single family at
//!   `(angle + 90°) mod 180°` (so 45° gives the 135° family).
//!
//! The families are appended in that order (family 1 first). When a further
//! candidate line still lies inside the section rectangle after `HATCH_CAP`
//! lines have been emitted, the loop stops and reports `truncated`; the first
//! `HATCH_CAP` lines are kept, matching the historical single-family behavior.

use crate::app_drawing_section::{normalized_hatch_angle, SectionPattern};

/// Maximum number of hatch (not outline) lines drawn by one section view.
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
}

/// Append one parallel family to `segments` (which starts with the four
/// outline lines). Returns `true` exactly when the loop stopped because
/// `HATCH_CAP` lines were already present while the next candidate offset
/// still lies inside the rectangle.
fn append_family(
    segments: &mut Vec<HatchSegment>,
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
            if segments.len() >= HATCH_CAP + 4 {
                return c <= y1 - x0;
            }
            if c > y1 - x0 {
                return false;
            }
            let start = x0.max(y0 - c);
            let end = x1.min(y1 - c);
            if end - start > 1e-9 {
                segments.push(((start, start + c), (end, end + c)));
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
    let mut offset_low = f64::INFINITY;
    let mut offset_high = f64::NEG_INFINITY;
    for (x, y) in [(x0, y0), (x1, y0), (x1, y1), (x0, y1)] {
        let offset = normal.0 * x + normal.1 * y;
        offset_low = offset_low.min(offset);
        offset_high = offset_high.max(offset);
    }
    let mut offset = offset_low + phase_steps * step;
    loop {
        if segments.len() >= HATCH_CAP + 4 {
            return offset <= offset_high;
        }
        if offset > offset_high {
            return false;
        }
        if let Some((a, b)) = clip_hatch_segment(x0, x1, y0, y1, direction, normal, offset) {
            segments.push((a, b));
        }
        offset += family_step;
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
    match pattern.unwrap_or(SectionPattern::Ansi31) {
        SectionPattern::Ansi31 => {
            truncated = append_family(
                &mut segments,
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
                },
            );
        }
        SectionPattern::Ansi32 => {
            // Two parallel families in the hatch direction: spacing `3 * step`
            // each, the second shifted by `sqrt(2) * step` along the normal.
            if !append_family(
                &mut segments,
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
                },
            ) {
                truncated = append_family(
                    &mut segments,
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
                    },
                );
            }
        }
        SectionPattern::Ansi37 => {
            // Family 1 is the historical single family; family 2 crosses it at
            // `angle + 90°`, normalized to the same `[0, 180)` family.
            if !append_family(
                &mut segments,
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
                },
            ) {
                let second = normalized_hatch_angle(angle_deg + 90.0);
                truncated = append_family(
                    &mut segments,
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
