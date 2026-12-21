//! `POLAR`: polar tracking and PolarSnap (the status-bar `POLAR` switch, F10).
//!
//! Polar tracking restricts the **next point entry** to a ray from the tool's
//! previous captured point when the cursor's direction is close to one of the
//! tracked angles. The tracked angles are
//!
//! * the multiples of the session increment ([`crate::SessionState::polar_increment`],
//!   the `POLARANG` token, initial `90`), measured from a **base** direction;
//! * plus the session additional angles ([`crate::SessionState::polar_additional`],
//!   the `POLARADDANG` token, initially empty) when `POLARMODE` bit `4`
//!   ([`POLARMODE_ADDITIONAL_ANGLES`]) is set. Unlike the increment family, an
//!   additional angle does **not** repeat as a multiple.
//!
//! The **base** direction is `0°` (the UCS X axis, "absolute" measurement) unless
//! the session's `POLARMODE` bit `1` ([`POLARMODE_RELATIVE_TO_LAST_SEGMENT`])
//! selects the direction of the previous captured segment ("relative to the last
//! segment"). The session resolves that base; this module only consumes it.
//!
//! # The rule
//!
//! With previous point `p`, raw input `q`, the direction `θ = atan2(dy, dx)` and
//! the candidate angles above:
//!
//! 1. pick the tracked angle with the **smallest angular distance** to `θ`; a tie
//!    resolves to the smaller absolute angle (this build's deterministic choice);
//! 2. **acquire** only when that distance is at most the acquisition band
//!    ([`DEFAULT_POLAR_ACQUISITION_DEGREES`]) — this build's declared value, not a
//!    claim about another product's internal threshold;
//! 3. when acquired, the point is the **projection** of `q` onto that ray:
//!    `d = dx·cos α + dy·sin α` and the result is `p + d·(cos α, sin α)`. The
//!    cursor therefore slides along the tracking vector instead of being snapped
//!    to the nearest axis (that is `ORTHO`'s rule, see [`crate::ortho`]);
//! 4. `z` is always the raw input's `z` — polar tracking is a 2D drafting aid and
//!    never moves a point in Z (the same rule [`crate::snap`] and
//!    [`crate::ortho`] document).
//!
//! The acquired angle and the projected distance are the **tracking hint**
//! ([`PolarTrackingHint`]) the chrome paints next to the cursor. Nothing is
//! reported while nothing is acquired, so the hint can never advertise a tracking
//! vector the next click would not use.
//!
//! # PolarSnap
//!
//! With `SNAPTYPE = 1` (`PolarSnap`) and the grid-snap switch on, the distance
//! along the acquired ray is quantised to the nearest multiple of the session
//! polar distance ([`crate::SessionState::polar_distance`], the `POLARDIST`
//! token). A polar distance of `0` means "use the `SNAPUNIT` spacing", which is
//! the documented `POLARDIST` initial value. **PolarSnap replaces grid snap**
//! instead of stacking on it: the two snap types are one closed choice
//! (`SNAPTYPE`), and a point is never quantised twice. This module receives the
//! resolved spacing (or `None` while PolarSnap is inactive), so it cannot apply a
//! spacing the session did not select.
//!
//! # Mutual exclusion with `ORTHO`
//!
//! Polar tracking and `ORTHO` cannot be on at the same time: enabling either one
//! turns the other off ([`crate::SessionState::set_polar_tracking_enabled`] and
//! [`crate::SessionState::set_ortho_enabled`] own that rule, one authority each).
//! A session therefore never has to decide a precedence here, and the constraint
//! chain in [`crate::SessionState::constrained_point`] applies exactly one of
//! them.
//!
//! # What this module does not include
//!
//! Object snap tracking (OTRACK, `AUTOSNAP` bit `16`), the tracking acquisition
//! that follows object-snap points, and any 3D/Z tracking vector. Only the two
//! `AUTOSNAP` bits' storage and the polar half's behaviour are modelled; the
//! object-snap-tracking bit is stored and preserved verbatim. Nothing here writes
//! the drawing, a history entry, a ChangeSet or a persisted preference: polar
//! tracking is session/display state, allowed in Viewer and Work.

use cad_domain::Point3;

/// The default polar angle increment (`POLARANG` initial value `90`).
pub const DEFAULT_POLAR_INCREMENT_DEGREES: f64 = 90.0;

/// The default `AUTOSNAP` bitcode (`63`): the marker (`1`), tooltips (`2`),
/// magnet (`4`), polar tracking (`8`), object snap tracking (`16`) and the
/// tracking/ortho tooltips (`32`).
///
/// The four marker/tooltip/magnet bits are stored and preserved verbatim; this
/// build paints only the polar half's tracking hint.
pub const DEFAULT_AUTOSNAP: u16 = 63;

/// The largest accepted `AUTOSNAP` value: the six documented bits (`1|2|4|8|16|32`).
pub const AUTOSNAP_MAX: u16 = 63;

/// `AUTOSNAP` bit `8`: polar tracking on (F10).
pub const AUTOSNAP_POLAR_TRACKING: u16 = 8;

/// `AUTOSNAP` bit `16`: object snap tracking on (F11).
///
/// Stored and preserved only: object snap tracking itself is not implemented by
/// this build, so the bit changes no behaviour and is never reported as a
/// capability.
pub const AUTOSNAP_OBJECT_SNAP_TRACKING: u16 = 16;

/// The default `POLARMODE` bitcode (`0`): absolute measurement, orthogonal-only
/// object snap tracking, no additional angles, automatic tracking acquisition.
pub const DEFAULT_POLARMODE: u16 = 0;

/// The largest accepted `POLARMODE` value: the four documented bits
/// (`1|2|4|8`).
pub const POLARMODE_MAX: u16 = 15;

/// `POLARMODE` bit `1`: polar angles are measured from the last segment
/// (relative) instead of the UCS X axis (absolute).
pub const POLARMODE_RELATIVE_TO_LAST_SEGMENT: u16 = 1;

/// `POLARMODE` bit `2`: object snap tracking uses the polar angle settings
/// instead of tracking orthogonally only. Stored and preserved only — object snap
/// tracking is not implemented by this build.
pub const POLARMODE_OBJECT_SNAP_TRACKING_POLAR: u16 = 2;

/// `POLARMODE` bit `4`: the additional (`POLARADDANG`) angles take part in
/// tracking.
pub const POLARMODE_ADDITIONAL_ANGLES: u16 = 4;

/// `POLARMODE` bit `8`: object snap tracking points are acquired by holding
/// SHIFT. Stored and preserved only (object snap tracking is not implemented).
pub const POLARMODE_SHIFT_TO_ACQUIRE: u16 = 8;

/// The default polar distance (`POLARDIST` initial value `0`: use `SNAPUNIT`).
pub const DEFAULT_POLAR_DISTANCE: f64 = 0.0;

/// `SNAPTYPE = 0`: grid snap (the initial value).
pub const SNAP_TYPE_GRID: u8 = 0;

/// `SNAPTYPE = 1`: PolarSnap (the distance along the acquired polar ray).
pub const SNAP_TYPE_POLAR: u8 = 1;

/// The largest accepted `POLARADDANG` entry count (the documented "up to ten
/// angles").
pub const MAX_POLAR_ADDITIONAL_ANGLES: usize = 10;

/// The incremental angles the Drafting Settings increment list offers: `5`, `10`,
/// `15`, `18`, `22.5`, `30`, `45`, `90` degrees.
///
/// This is the documented preset set, not the accepted domain: `POLARANG` accepts
/// any finite increment in `(0, 360)` and the dialog shows a stored value outside
/// this list as its own option.
pub const POLAR_ANGLE_PRESETS: [f64; 8] = [5.0, 10.0, 15.0, 18.0, 22.5, 30.0, 45.0, 90.0];

/// The declared tracking-acquisition band in degrees.
///
/// A direction acquires a tracking angle when the two are at most this far apart.
/// The value is **this build's declared choice**: another product's internal
/// threshold is not documented as a number, so it is not claimed here.
pub const DEFAULT_POLAR_ACQUISITION_DEGREES: f64 = 5.0;

/// Format `angles` as the canonical `POLARADDANG` string (`"45;135"`).
///
/// A whole number prints without a fractional part (`45`), and a fractional angle
/// prints with the shortest round-tripping form (`22.5`), so a stored list reads
/// back through [`parse_polar_angles`] unchanged.
pub fn format_polar_angles(angles: &[f64]) -> String {
    angles
        .iter()
        .map(|angle| {
            if *angle == angle.trunc() && angle.abs() < 1e15 {
                format!("{}", *angle as i64)
            } else {
                format!("{angle}")
            }
        })
        .collect::<Vec<_>>()
        .join(";")
}

/// Parse one `POLARADDANG` string: `;`-separated plain decimals, at most
/// [`MAX_POLAR_ADDITIONAL_ANGLES`] entries.
///
/// The empty string (the documented initial value) is the empty list. A trailing
/// separator, an empty entry, a sign, a fraction-only token (`".5"`), an exponent
/// or an angle outside `[0, 360)` is refused (`None`) rather than guessed, so the
/// session setter can never store an angle the user did not type.
pub fn parse_polar_angles(text: &str) -> Option<Vec<f64>> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Some(Vec::new());
    }
    let mut angles = Vec::new();
    for token in trimmed.split(';') {
        let token = token.trim();
        if !is_plain_decimal(token) {
            return None;
        }
        let value: f64 = token.parse().ok()?;
        if !additional_angle_is_valid(value) {
            return None;
        }
        angles.push(value);
    }
    if angles.len() > MAX_POLAR_ADDITIONAL_ANGLES {
        return None;
    }
    Some(angles)
}

/// Whether `text` is one plain unsigned decimal: `digits[.digits]`.
pub fn is_plain_decimal(text: &str) -> bool {
    let text = text.trim();
    let mut parts = text.split('.');
    let (Some(whole), rest) = (parts.next(), parts.next()) else {
        return false;
    };
    if whole.is_empty() || !whole.bytes().all(|byte| byte.is_ascii_digit()) {
        return false;
    }
    match rest {
        None => true,
        Some(fraction) => {
            !fraction.contains('.')
                && !fraction.is_empty()
                && fraction.bytes().all(|byte| byte.is_ascii_digit())
        }
    }
}

/// The acquired tracking angle and the projected distance along its ray.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PolarTrackingHint {
    /// The tracked angle in degrees, normalised to `[0, 360)`.
    pub angle_degrees: f64,
    /// The signed distance from the previous point along the tracking ray.
    ///
    /// Never negative for an acquisition (the band is far smaller than `90°`), so
    /// the chrome can print it as a positive length.
    pub distance: f64,
}

/// The outcome of one polar constraint: the point and, when a tracking angle was
/// acquired, the hint describing the ray it sits on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PolarSnap {
    /// The constrained point (`z` is the raw input's `z`).
    pub point: Point3,
    /// The tracking hint, or `None` when nothing was acquired.
    pub tracking: Option<PolarTrackingHint>,
}

/// The settings one polar constraint needs, resolved by the session.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PolarSettings {
    /// The increment angle in degrees (`POLARANG`).
    pub increment_degrees: f64,
    /// The base direction the increments are measured from (`0` for absolute
    /// measurement, the last segment's direction for relative measurement).
    pub base_degrees: f64,
    /// The acquisition band in degrees.
    pub acquisition_degrees: f64,
    /// The distance spacing when PolarSnap is active (`None` for grid snap).
    pub distance_spacing: Option<f64>,
}

impl PolarSettings {
    /// The absolute-measurement settings with the documented acquisition band and
    /// no PolarSnap; the caller supplies the additional angles separately.
    pub fn absolute(increment_degrees: f64) -> Self {
        Self {
            increment_degrees,
            base_degrees: 0.0,
            acquisition_degrees: DEFAULT_POLAR_ACQUISITION_DEGREES,
            distance_spacing: None,
        }
    }
}

/// Whether `increment` is an acceptable `POLARANG` value: finite and strictly
/// between `0` and `360` degrees.
///
/// Zero is refused (no increment to track), as are negative values, `NaN`, both
/// infinities and `360`/larger (a `360°` increment is the same ray as `0°` and
/// would make every direction track). Nothing is clamped; the setter refuses
/// explicitly.
pub fn polar_increment_is_valid(increment: f64) -> bool {
    increment.is_finite() && increment > 0.0 && increment < 360.0
}

/// Whether `angle` is an acceptable `POLARADDANG` entry: finite and in
/// `[0, 360)` degrees.
///
/// `0` is accepted (it tracks the base direction only — already an increment
/// multiple, so it simply deduplicates). Negative values and `360`/larger are
/// refused rather than wrapped, so a stored angle is always the angle that was
/// typed.
pub fn additional_angle_is_valid(angle: f64) -> bool {
    angle.is_finite() && (0.0..360.0).contains(&angle)
}

/// Whether `distance` is an acceptable `POLARDIST` value: finite and `>= 0`
/// (`0` means "use the `SNAPUNIT` spacing").
pub fn polar_distance_is_valid(distance: f64) -> bool {
    distance.is_finite() && distance >= 0.0
}

/// Normalise `degrees` onto `[0, 360)`.
pub fn normalize_degrees(degrees: f64) -> f64 {
    degrees.rem_euclid(360.0)
}

/// The direction from `from` to `to` in degrees on `[0, 360)`, or `None` for a
/// zero-length or non-finite delta.
///
/// `None` is the honest "no direction" answer: a zero delta has no angle, and
/// fabricating `0°` would make the cursor acquire an arbitrary tracking ray at
/// the previous point.
pub fn direction_degrees(from: Point3, to: Point3) -> Option<f64> {
    let dx = to.x - from.x;
    let dy = to.y - from.y;
    if !dx.is_finite() || !dy.is_finite() {
        return None;
    }
    if dx == 0.0 && dy == 0.0 {
        return None;
    }
    Some(normalize_degrees(dy.atan2(dx).to_degrees()))
}

/// The unsigned angular distance between two angles in degrees, in `[0, 180]`.
pub fn angular_distance(a: f64, b: f64) -> f64 {
    let difference = (normalize_degrees(a) - normalize_degrees(b)).abs();
    if difference > 180.0 {
        360.0 - difference
    } else {
        difference
    }
}

/// The tracked angle nearest to `direction`, or `None` when the nearest tracked
/// angle is outside the acquisition band.
///
/// The increment family is computed analytically (`round((θ - base) / increment)`)
/// instead of materialising every multiple, so a very small increment costs
/// nothing per cursor move. The additional angles are checked one by one (at most
/// [`MAX_POLAR_ADDITIONAL_ANGLES`] entries). A tie between candidates resolves to
/// the smaller normalised angle.
pub fn nearest_tracking_angle(
    direction: f64,
    additional: &[f64],
    increment_degrees: f64,
    base_degrees: f64,
    acquisition_degrees: f64,
) -> Option<f64> {
    if !direction.is_finite() || !acquisition_degrees.is_finite() || acquisition_degrees < 0.0 {
        return None;
    }
    // An unusable increment still lets the additional angles track: the increment
    // family is simply skipped rather than replaced by a guessed one.
    let mut best: Option<(f64, f64)> = None;
    if polar_increment_is_valid(increment_degrees) {
        let relative = direction - base_degrees;
        let multiple = (relative / increment_degrees).round();
        let candidate = normalize_degrees(base_degrees + multiple * increment_degrees);
        best = Some((candidate, angular_distance(candidate, direction)));
    }
    for angle in additional.iter() {
        if !additional_angle_is_valid(*angle) {
            continue;
        }
        let candidate = normalize_degrees(base_degrees + angle);
        let distance = angular_distance(candidate, direction);
        match best {
            Some((best_angle, best_distance)) => {
                let closer = distance < best_distance - 1e-12;
                let tie = (distance - best_distance).abs() <= 1e-12;
                if closer || (tie && candidate < best_angle) {
                    best = Some((candidate, distance));
                }
            }
            None => best = Some((candidate, distance)),
        }
    }
    match best {
        Some((angle, distance)) if distance <= acquisition_degrees + 1e-12 => Some(angle),
        _ => None,
    }
}

/// Zero a trigonometric value that is within floating-point noise of an axis.
///
/// `sin(0°)`, `cos(90°)` and their multiples evaluate to ~`6e-17` instead of
/// exactly `0`; a tracked point on one of those rays must carry the previous
/// coordinate bit-exactly, so the noise is dropped instead of stored. A legitimate
/// unit-circle component is never this small, so no real angle is altered.
fn snap_trig_to_zero(value: f64) -> f64 {
    if value.abs() < 1e-12 {
        0.0
    } else {
        value
    }
}

/// Quantise `distance` to the nearest multiple of `spacing` (half away from zero),
/// never below zero.
///
/// An invalid spacing (`<= 0` or non-finite) or a non-finite distance means "no
/// PolarSnap": the distance is returned unchanged rather than divided by zero.
pub fn polar_distance_snap(distance: f64, spacing: f64) -> f64 {
    if !polar_distance_is_valid(distance) || !spacing.is_finite() || spacing <= 0.0 {
        return distance;
    }
    let snapped = (distance / spacing).round() * spacing;
    if snapped.is_finite() {
        snapped.max(0.0)
    } else {
        distance
    }
}

/// Constrain `raw` to the nearest acquired tracking ray through `previous`.
///
/// `previous` is the tool's previous captured point; the caller passes only
/// resolved point entries (a pending entity pick is not a point entry and must
/// not track). An empty `additional` slice simply means "no additional angles
/// take part" — the caller owns the `POLARMODE` bit `4` gate.
///
/// See the module docs for the rule, the tie choice and the Z rule.
pub fn polar_constrain(
    previous: Point3,
    raw: Point3,
    settings: PolarSettings,
    additional: &[f64],
) -> PolarSnap {
    let Some(direction) = direction_degrees(previous, raw) else {
        return PolarSnap {
            point: raw,
            tracking: None,
        };
    };
    let Some(angle) = nearest_tracking_angle(
        direction,
        additional,
        settings.increment_degrees,
        settings.base_degrees,
        settings.acquisition_degrees,
    ) else {
        return PolarSnap {
            point: raw,
            tracking: None,
        };
    };
    let dx = raw.x - previous.x;
    let dy = raw.y - previous.y;
    let radians = angle.to_radians();
    let (sin, cos) = radians.sin_cos();
    // Exact axis angles must stay exact: `cos(90°)` evaluates to `6.1e-17`, and
    // without this the tracked point of a vertical line would carry that noise in
    // its X coordinate (the existing capture tests compare coordinates exactly).
    let (sin, cos) = (snap_trig_to_zero(sin), snap_trig_to_zero(cos));
    let mut distance = dx * cos + dy * sin;
    if let Some(spacing) = settings.distance_spacing {
        distance = polar_distance_snap(distance, spacing);
    }
    if !distance.is_finite() {
        return PolarSnap {
            point: raw,
            tracking: None,
        };
    }
    if distance <= 0.0 {
        // The projection landed on (or behind) the previous point: the tracked
        // point is the previous point itself, and the hint reports a zero length
        // rather than a negative one.
        distance = 0.0;
    }
    PolarSnap {
        point: Point3 {
            x: previous.x + cos * distance,
            y: previous.y + sin * distance,
            z: raw.z,
        },
        tracking: Some(PolarTrackingHint {
            angle_degrees: angle,
            distance,
        }),
    }
}

/// The tracking hint for one candidate point, or `None` when nothing is acquired.
///
/// Identical inputs to [`polar_constrain`], so a reported hint can never describe
/// a point the constraint would not produce.
pub fn polar_tracking_hint(
    previous: Point3,
    raw: Point3,
    settings: PolarSettings,
    additional: &[f64],
) -> Option<PolarTrackingHint> {
    polar_constrain(previous, raw, settings, additional).tracking
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(x: f64, y: f64) -> Point3 {
        Point3 { x, y, z: 0.0 }
    }

    fn absolute(increment: f64) -> PolarSettings {
        PolarSettings::absolute(increment)
    }

    #[test]
    fn normalize_and_angular_distance_wrap_both_ways() {
        assert_eq!(normalize_degrees(0.0), 0.0);
        assert_eq!(normalize_degrees(360.0), 0.0);
        assert_eq!(normalize_degrees(-90.0), 270.0);
        assert_eq!(normalize_degrees(450.0), 90.0);
        assert!((angular_distance(10.0, 350.0) - 20.0).abs() < 1e-12);
        assert!((angular_distance(0.0, 180.0) - 180.0).abs() < 1e-12);
        assert!((angular_distance(90.0, 91.0) - 1.0).abs() < 1e-12);
    }

    #[test]
    fn a_direction_needs_a_real_delta() {
        assert_eq!(direction_degrees(p(1.0, 1.0), p(1.0, 1.0)), None);
        assert!((direction_degrees(p(0.0, 0.0), p(1.0, 0.0)).unwrap()).abs() < 1e-12);
        assert!((direction_degrees(p(0.0, 0.0), p(0.0, 1.0)).unwrap() - 90.0).abs() < 1e-12);
        assert!((direction_degrees(p(0.0, 0.0), p(-1.0, 0.0)).unwrap() - 180.0).abs() < 1e-12);
        assert!((direction_degrees(p(0.0, 0.0), p(0.0, -1.0)).unwrap() - 270.0).abs() < 1e-12);
        let nan = Point3 {
            x: f64::NAN,
            y: 0.0,
            z: 0.0,
        };
        assert_eq!(direction_degrees(p(0.0, 0.0), nan), None);
    }

    #[test]
    fn an_increment_multiple_is_acquired_and_the_point_slides_along_the_ray() {
        // 90° increment, cursor 10 right / 0.8 up (4.6°, inside the band): near
        // 0°, so it acquires 0° and keeps only the X distance (the projection
        // onto the 0° ray).
        let snap = polar_constrain(p(0.0, 0.0), p(10.0, 0.8), absolute(90.0), &[]);
        let hint = snap.tracking.expect("a direction within the band acquires");
        assert!((hint.angle_degrees - 0.0).abs() < 1e-12);
        assert!((hint.distance - 10.0).abs() < 1e-12);
        assert!((snap.point.x - 10.0).abs() < 1e-12);
        assert!((snap.point.y - 0.0).abs() < 1e-12);
        // A direction far from any multiple stays raw and reports nothing.
        let raw = p(10.0, 10.0);
        let snap = polar_constrain(p(0.0, 0.0), raw, absolute(90.0), &[]);
        assert_eq!(snap.point, raw);
        assert_eq!(snap.tracking, None);
    }

    #[test]
    fn a_45_degree_increment_tracks_diagonals() {
        let settings = absolute(45.0);
        let snap = polar_constrain(p(0.0, 0.0), p(10.0, 9.0), settings, &[]);
        let hint = snap.tracking.unwrap();
        assert!((hint.angle_degrees - 45.0).abs() < 1e-9, "{hint:?}");
        // The projected distance is the length along the 45° ray.
        let expected = (10.0 + 9.0) / std::f64::consts::SQRT_2;
        assert!((hint.distance - expected).abs() < 1e-9);
        assert!((snap.point.x - snap.point.y).abs() < 1e-12);
    }

    #[test]
    fn the_acquisition_band_is_the_declared_threshold() {
        let settings = PolarSettings {
            increment_degrees: 90.0,
            base_degrees: 0.0,
            acquisition_degrees: 5.0,
            distance_spacing: None,
        };
        // 5° off exactly acquires; 5.5° does not.
        let inside = p(
            10.0 * 5.0_f64.to_radians().cos(),
            10.0 * 5.0_f64.to_radians().sin(),
        );
        assert!(polar_constrain(p(0.0, 0.0), inside, settings, &[])
            .tracking
            .is_some());
        let outside = p(
            10.0 * 5.5_f64.to_radians().cos(),
            10.0 * 5.5_f64.to_radians().sin(),
        );
        assert_eq!(
            polar_constrain(p(0.0, 0.0), outside, settings, &[]).tracking,
            None
        );
    }

    #[test]
    fn a_relative_base_rotates_the_tracked_family() {
        let settings = PolarSettings {
            increment_degrees: 90.0,
            base_degrees: 30.0,
            acquisition_degrees: DEFAULT_POLAR_ACQUISITION_DEGREES,
            distance_spacing: None,
        };
        // The family is 30°, 120°, 210°, 300°.
        let snap = polar_constrain(p(0.0, 0.0), p(10.0, 6.0), settings, &[]);
        let hint = snap.tracking.unwrap();
        assert!((hint.angle_degrees - 30.0).abs() < 1e-9, "{hint:?}");
        // 0° is no longer a tracked angle at this base.
        assert_eq!(
            polar_constrain(p(0.0, 0.0), p(10.0, 0.5), settings, &[]).tracking,
            None
        );
    }

    #[test]
    fn additional_angles_track_without_multiplying_and_are_optional() {
        let settings = absolute(90.0);
        // 17° is not a multiple of 90; it tracks only when supplied.
        let raw = p(
            10.0 * 17.0_f64.to_radians().cos(),
            10.0 * 17.0_f64.to_radians().sin(),
        );
        assert_eq!(
            polar_constrain(p(0.0, 0.0), raw, settings, &[]).tracking,
            None
        );
        let snap = polar_constrain(p(0.0, 0.0), raw, settings, &[17.0]);
        let hint = snap.tracking.unwrap();
        assert!((hint.angle_degrees - 17.0).abs() < 1e-9);
        // The additional angle is a single ray: 34° is not tracked.
        let twice = p(
            10.0 * 34.0_f64.to_radians().cos(),
            10.0 * 34.0_f64.to_radians().sin(),
        );
        assert_eq!(
            polar_constrain(p(0.0, 0.0), twice, settings, &[17.0]).tracking,
            None
        );
    }

    #[test]
    fn the_nearest_candidate_wins_and_ties_choose_the_smaller_angle() {
        // 10° increment and direction 12.5°: 10° and 15° are equidistant, and the
        // tie resolves to the smaller angle.
        let settings = absolute(10.0);
        let raw = p(
            10.0 * 12.5_f64.to_radians().cos(),
            10.0 * 12.5_f64.to_radians().sin(),
        );
        let hint = polar_constrain(p(0.0, 0.0), raw, settings, &[])
            .tracking
            .unwrap();
        assert!((hint.angle_degrees - 10.0).abs() < 1e-9, "{hint:?}");
        // An additional angle at the exact direction wins over the multiple.
        let snap = polar_constrain(p(0.0, 0.0), raw, settings, &[12.5]);
        assert!((snap.tracking.unwrap().angle_degrees - 12.5).abs() < 1e-9);
        // ...and one closer than the multiple wins as well.
        let snap = polar_constrain(p(0.0, 0.0), raw, settings, &[13.0]);
        assert!((snap.tracking.unwrap().angle_degrees - 13.0).abs() < 1e-9);
    }

    #[test]
    fn a_zero_length_input_has_no_ray_and_no_hint() {
        let previous = p(3.0, 4.0);
        let snap = polar_constrain(previous, previous, absolute(90.0), &[]);
        assert_eq!(snap.point, previous);
        assert_eq!(snap.tracking, None);
    }

    #[test]
    fn z_is_always_the_raw_input_z() {
        let previous = Point3 {
            x: 0.0,
            y: 0.0,
            z: 2.0,
        };
        let raw = Point3 {
            x: 10.0,
            y: 0.5,
            z: 7.5,
        };
        let snap = polar_constrain(previous, raw, absolute(90.0), &[]);
        assert_eq!(snap.point.z, 7.5);
    }

    #[test]
    fn polar_snap_quantises_the_distance_along_the_ray() {
        let settings = PolarSettings {
            increment_degrees: 90.0,
            base_degrees: 0.0,
            acquisition_degrees: DEFAULT_POLAR_ACQUISITION_DEGREES,
            distance_spacing: Some(5.0),
        };
        // 12.4 along 0° quantises to 10.
        let snap = polar_constrain(p(0.0, 0.0), p(12.4, 0.4), settings, &[]);
        let hint = snap.tracking.unwrap();
        assert!((hint.distance - 10.0).abs() < 1e-9, "{hint:?}");
        assert!((snap.point.x - 10.0).abs() < 1e-9);
        // Without a spacing the same input keeps the projected distance.
        let snap = polar_constrain(p(0.0, 0.0), p(12.4, 0.4), absolute(90.0), &[]);
        assert!((snap.tracking.unwrap().distance - 12.4).abs() < 1e-9);
    }

    #[test]
    fn polar_distance_snap_rounds_half_away_from_zero_and_ignores_bad_spacing() {
        assert_eq!(polar_distance_snap(12.4, 5.0), 10.0);
        assert_eq!(polar_distance_snap(12.5, 5.0), 15.0);
        assert_eq!(polar_distance_snap(0.0, 5.0), 0.0);
        assert_eq!(polar_distance_snap(-1.0, 5.0), -1.0);
        for spacing in [-2.0, f64::NAN, f64::INFINITY] {
            assert!(!polar_distance_is_valid(spacing), "{spacing:?}");
            assert_eq!(polar_distance_snap(12.4, spacing), 12.4, "{spacing:?}");
        }
        // A zero polar distance is valid ("use SNAPUNIT") but is not a spacing, so
        // the pure helper leaves the distance alone.
        assert!(polar_distance_is_valid(0.0));
        assert_eq!(polar_distance_snap(12.4, 0.0), 12.4);
    }

    #[test]
    fn an_invalid_increment_never_guesses_but_additional_angles_still_track() {
        for increment in [0.0, -90.0, 360.0, 400.0, f64::NAN, f64::INFINITY] {
            assert!(!polar_increment_is_valid(increment), "{increment:?}");
            // No increment family, so 0° does not track...
            assert_eq!(
                polar_constrain(p(0.0, 0.0), p(10.0, 0.1), absolute(increment), &[]).tracking,
                None,
                "{increment:?}"
            );
            // ...but an additional angle still does.
            let snap = polar_constrain(p(0.0, 0.0), p(10.0, 0.1), absolute(increment), &[0.0]);
            assert!(snap.tracking.is_some(), "{increment:?}");
        }
    }

    #[test]
    fn only_valid_additional_angles_are_used() {
        for angle in [-1.0, 360.0, f64::NAN] {
            assert!(!additional_angle_is_valid(angle), "{angle:?}");
        }
        for angle in [0.0, 17.0, 359.9] {
            assert!(additional_angle_is_valid(angle), "{angle:?}");
        }
        assert!(additional_angle_is_valid(0.0));
        assert!(!additional_angle_is_valid(f64::NEG_INFINITY));
    }

    #[test]
    fn a_tracking_hint_matches_the_constrained_point_it_describes() {
        let previous = p(1.0, 2.0);
        let raw = p(8.0, 2.6);
        let settings = absolute(90.0);
        let hint = polar_tracking_hint(previous, raw, settings, &[]).unwrap();
        let snap = polar_constrain(previous, raw, settings, &[]);
        assert_eq!(snap.tracking, Some(hint));
        let dx = snap.point.x - previous.x;
        let dy = snap.point.y - previous.y;
        assert!((dx.hypot(dy) - hint.distance).abs() < 1e-9);
    }
}
