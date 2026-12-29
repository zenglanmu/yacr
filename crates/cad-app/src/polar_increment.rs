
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
