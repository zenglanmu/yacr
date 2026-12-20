//! Pure parameter functions for the grip `Rotate`, `Scale` and `Mirror` commits.
//!
//! The host owns the gesture (click, `Space`/`Enter`, drag); these functions own
//! the **numbers** a drag turns into so a unit test can pin them without a
//! drawing, a session or a GPU. Every commit still goes through the ordinary
//! command funnel (`RotateEntities`, `ScaleEntities`, `MirrorEntities`), which
//! keeps its own exactness preflight and one transaction / one undo entry for the
//! whole selection. Grip editing is 2D: all three formulas read `x`/`y` only
//! (the host keeps the dragged handle's `z`, and a picked base keeps the hot
//! grip's `z`), so no formula can tilt geometry out of its plane.
//!
//! ## The three formulas (world length units, radians about `+Z`)
//!
//! * **Rotate** — `angle = atan2(target − base) − atan2(from − base)`, wrapped to
//!   `(−π, π]`. `from` is the hot handle's stored position at the start of the
//!   drag: the ray `base → from` is the reference arm, so a picked base makes
//!   the grip behave like a handle following the pointer. When the base is the
//!   default selected grip, `from == base` and the reference ray is degenerate;
//!   `atan2(0, 0) = 0` makes the reference the `+X` axis, matching the ordinary
//!   `ROTATE` angle convention (base→cursor measured from `+X`, CCW positive).
//!   The result is in **radians**; the command stores the same radians.
//! * **Scale** — `factor = |target − base|_xy = hypot(dx, dy)`, the distance from
//!   the base point to the drag target measured in **drawing length units**. A
//!   factor is dimensionless; the implicit reference length is `1` drawing unit,
//!   exactly like typing a number at the `SCALE` "Specify scale factor" prompt
//!   (a cursor 2.5 units from the base gives factor `2.5`). `z` is ignored
//!   (plan-view grip editing).
//! * **Mirror** — the axis is the line from `base` (first point) to `target`
//!   (second point); its length is `hypot(dx, dy)` in drawing units. The
//!   reflection matrix itself stays in `cad_app::draw_tool::mirror_transform`
//!   (the existing command preflight), not here.
//!
//! ## No-op and degenerate values
//!
//! * Rotate: `|angle| <= [`GRIP_ROTATE_ANGLE_EPSILON`]` (radians) is the identity
//!   no-op — no command, no transaction, no undo entry.
//! * Scale: `factor <= [`GRIP_SCALE_FACTOR_EPSILON`]` (the base→target distance
//!   collapsed to zero) is the degenerate no-op, and
//!   `|factor − 1| <= [`GRIP_SCALE_FACTOR_EPSILON`]` is the identity no-op.
//! * Mirror: an axis shorter than [`GRIP_MIRROR_AXIS_EPSILON`] has no line to
//!   reflect about and is the degenerate no-op.
//!
//! Non-finite inputs are never classified as a no-op here: the host rejects them
//! by name (`grip.non_finite_target`) before reading these answers. All three
//! "is no-op" predicates therefore return `false` for a non-finite value so a
//! NaN can never be swallowed as "nothing to do".

use cad_domain::{Point3, Transform3};

use super::mode::GripMode;

/// Below this absolute angle (radians) a grip rotation is the identity no-op.
pub const GRIP_ROTATE_ANGLE_EPSILON: f64 = 1e-12;
/// At or below this factor a grip scale is the collapse no-op; within this
/// distance of `1.0` it is the identity no-op.
pub const GRIP_SCALE_FACTOR_EPSILON: f64 = 1e-12;
/// At or below this XY axis length a grip mirror line is degenerate (no-op).
pub const GRIP_MIRROR_AXIS_EPSILON: f64 = 1e-12;

/// The rotation angle of a grip `Rotate` drag: `target` relative to the
/// reference ray `base → from`, in radians about `+Z`, wrapped to `(−π, π]`.
///
/// `from == base` resolves the reference ray to the `+X` axis because
/// `atan2(0.0, 0.0) == 0.0`; see the module documentation for the full contract.
#[must_use]
pub fn rotate_angle(base: Point3, from: Point3, target: Point3) -> f64 {
    let reference = (from.y - base.y).atan2(from.x - base.x);
    let current = (target.y - base.y).atan2(target.x - base.x);
    wrap_angle(current - reference)
}

/// The uniform scale factor of a grip `Scale` drag: the XY distance from `base`
/// to `target` in drawing length units (the implicit reference length is `1`).
#[must_use]
pub fn scale_factor(base: Point3, target: Point3) -> f64 {
    xy_distance(base, target)
}

/// The XY length of the mirror axis `base → target` in drawing length units.
#[must_use]
pub fn mirror_axis_length(base: Point3, target: Point3) -> f64 {
    xy_distance(base, target)
}

/// Whether a grip rotation angle is the identity no-op (finite and within
/// [`GRIP_ROTATE_ANGLE_EPSILON`] of zero).
#[must_use]
pub fn rotate_is_noop(angle: f64) -> bool {
    angle.is_finite() && angle.abs() <= GRIP_ROTATE_ANGLE_EPSILON
}

/// Whether a grip scale factor is a no-op: the collapsed zero distance or the
/// identity factor `1.0` (a non-finite factor is never a no-op).
#[must_use]
pub fn scale_is_noop(factor: f64) -> bool {
    factor.is_finite()
        && (factor <= GRIP_SCALE_FACTOR_EPSILON
            || (factor - 1.0).abs() <= GRIP_SCALE_FACTOR_EPSILON)
}

/// Whether the mirror axis `base → target` is degenerate: its XY length is at
/// or below [`GRIP_MIRROR_AXIS_EPSILON`] (or non-finite).
#[must_use]
pub fn mirror_axis_is_degenerate(base: Point3, target: Point3) -> bool {
    let length = mirror_axis_length(base, target);
    !length.is_finite() || length <= GRIP_MIRROR_AXIS_EPSILON
}

/// The XY distance between two points, ignoring `z`.
fn xy_distance(base: Point3, target: Point3) -> f64 {
    (target.x - base.x).hypot(target.y - base.y)
}

/// Wrap `angle` to `(−π, π]`.
fn wrap_angle(angle: f64) -> f64 {
    use std::f64::consts::{PI, TAU};
    let mut wrapped = angle % TAU;
    if wrapped > PI {
        wrapped -= TAU;
    }
    if wrapped <= -PI {
        wrapped += TAU;
    }
    wrapped
}

/// The whole-selection affine transform a live ghost preview applies for
/// `mode`, or `None` when the drag is a no-op, degenerate, or non-finite.
///
/// * `Stretch` is a per-handle geometry edit, not a selection transform, so it
///   has no entry here (the preview applies `grips::apply_grip` instead).
/// * `Move` translates by `target − base` (the release commit's delta).
/// * `Rotate` rotates about `base` by [`rotate_angle`]`(base, from, target)` — the
///   same reference arm the release commit uses.
/// * `Scale` scales about `base` by [`scale_factor`]`(base, target)`.
/// * `Mirror` reflects across the line `base → target`; the reflection has
///   determinant `−1`, which the overlay batch converter balances by swapping
///   triangle winding (see `render_scene::grip_ghost`).
///
/// This function is pure and never validates the release command: the commit
/// still runs its own preflight and owns the transaction/undo entry. A `None`
/// here means "draw no ghost", never "the release will succeed".
#[must_use]
pub fn ghost_transform(
    mode: GripMode,
    base: Point3,
    from: Point3,
    target: Point3,
) -> Option<Transform3> {
    let finite = |point: Point3| {
        point.x.is_finite() && point.y.is_finite() && point.z.is_finite()
    };
    if !finite(base) || !finite(from) || !finite(target) {
        return None;
    }
    match mode {
        GripMode::Stretch => None,
        GripMode::Move => {
            let delta = Point3 {
                x: target.x - base.x,
                y: target.y - base.y,
                z: target.z - base.z,
            };
            let moved = delta.x != 0.0 || delta.y != 0.0 || delta.z != 0.0;
            moved.then(|| Transform3::translation(delta))
        }
        GripMode::Rotate => {
            let angle = rotate_angle(base, from, target);
            (!rotate_is_noop(angle)).then(|| crate::draw_tool::rotation_transform(base, angle))
        }
        GripMode::Scale => {
            let factor = scale_factor(base, target);
            (factor > 0.0 && !scale_is_noop(factor))
                .then(|| crate::draw_tool::scale_transform(base, factor))
        }
        GripMode::Mirror => {
            if mirror_axis_is_degenerate(base, target) {
                None
            } else {
                crate::draw_tool::mirror_transform(base, target).ok()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn point(x: f64, y: f64, z: f64) -> Point3 {
        Point3 { x, y, z }
    }

    fn close(actual: f64, expected: f64) -> bool {
        (actual - expected).abs() <= 1e-12
    }

    /// Rotate is the angle from `base → from` to `base → target`, CCW positive.
    #[test]
    fn rotate_angle_is_measured_from_the_reference_ray() {
        let base = point(0.0, 0.0, 0.0);
        let from = point(2.0, 0.0, 0.0);
        assert!(close(
            rotate_angle(base, from, point(0.0, 3.0, 0.0)),
            std::f64::consts::FRAC_PI_2
        ));
        assert!(close(
            rotate_angle(base, from, point(0.0, -3.0, 0.0)),
            -std::f64::consts::FRAC_PI_2
        ));
        assert!(close(
            rotate_angle(base, from, point(-2.0, 0.0, 0.0)),
            std::f64::consts::PI
        ));
        // Same ray (even at a different distance) is the zero angle.
        assert!(close(rotate_angle(base, from, point(7.0, 0.0, 0.0)), 0.0));
    }

    /// With the default base (the selected grip) the reference ray collapses;
    /// the angle is then the base→target direction measured from `+X`.
    #[test]
    fn rotate_angle_with_the_grip_as_base_uses_the_plus_x_axis_reference() {
        let grip = point(4.0, 5.0, 0.0);
        assert!(close(
            rotate_angle(grip, grip, point(4.0, 7.0, 0.0)),
            std::f64::consts::FRAC_PI_2
        ));
        assert!(close(rotate_angle(grip, grip, point(6.0, 5.0, 0.0)), 0.0));
        assert!(close(
            rotate_angle(grip, grip, point(4.0, 3.0, 0.0)),
            -std::f64::consts::FRAC_PI_2
        ));
    }

    /// A picked base elsewhere makes the hot grip the moving arm: the grip lands
    /// on the pointer's ray.
    #[test]
    fn rotate_angle_with_a_picked_base_is_relative_to_the_hot_grip() {
        let base = point(1.0, 0.0, 0.0);
        let from = point(0.0, 0.0, 0.0); // base→from is -X (angle π)
        let target = point(1.0, 1.0, 0.0); // base→target is +Y (angle π/2)
        assert!(close(
            rotate_angle(base, from, target),
            -std::f64::consts::FRAC_PI_2
        ));
    }

    /// The angle wraps into `(−π, π]`; full turns are equivalent rotations.
    #[test]
    fn rotate_angle_wraps_to_half_open_interval() {
        let base = point(0.0, 0.0, 0.0);
        // from at +Y (π/2), target just below +Y across the -X seam (+179°):
        // difference is +89° and stays; from at -179° to +179° wraps to -2°.
        let from = point(-1000.0, -17.0, 0.0);
        let target = point(-1000.0, 17.0, 0.0);
        let angle = rotate_angle(base, from, target);
        assert!(
            angle > -std::f64::consts::PI && angle <= std::f64::consts::PI,
            "{angle}"
        );
        assert!(angle < 0.0, "the short way around is clockwise: {angle}");
        // z is ignored: plan-view rotation.
        assert!(close(
            rotate_angle(
                point(0.0, 0.0, 0.0),
                point(1.0, 0.0, 9.0),
                point(0.0, 1.0, -4.0)
            ),
            std::f64::consts::FRAC_PI_2
        ));
    }

    /// Scale is the base→target XY distance in drawing units (reference length 1).
    #[test]
    fn scale_factor_is_the_base_to_target_xy_distance_in_drawing_units() {
        let base = point(1.0, 2.0, 0.0);
        assert!(close(scale_factor(base, point(4.0, 6.0, 0.0)), 5.0));
        assert!(close(scale_factor(base, point(1.0, 2.0, 0.0)), 0.0));
        // Identity is a cursor one drawing unit from the base; z is ignored.
        assert!(close(scale_factor(base, point(2.0, 2.0, 99.0)), 1.0));
    }

    /// Mirror axis length is the XY distance; a zero-length axis is degenerate.
    #[test]
    fn mirror_axis_length_and_degeneracy_are_xy_only() {
        let base = point(2.0, -1.0, 0.0);
        assert!(close(mirror_axis_length(base, point(5.0, 3.0, 0.0)), 5.0));
        assert!(mirror_axis_is_degenerate(base, base));
        assert!(mirror_axis_is_degenerate(base, point(2.0, -1.0, 7.0)));
        assert!(!mirror_axis_is_degenerate(base, point(3.0, -1.0, 0.0)));
    }

    /// Zero and identity values are the documented no-ops; NaN is never one.
    #[test]
    fn noop_predicates_never_swallow_a_non_finite_value() {
        assert!(rotate_is_noop(0.0));
        assert!(rotate_is_noop(GRIP_ROTATE_ANGLE_EPSILON));
        assert!(!rotate_is_noop(std::f64::consts::FRAC_PI_2));
        assert!(!rotate_is_noop(f64::NAN));

        assert!(scale_is_noop(0.0));
        assert!(scale_is_noop(1.0));
        assert!(scale_is_noop(1.0 + GRIP_SCALE_FACTOR_EPSILON * 0.5));
        assert!(!scale_is_noop(1.0 + 1e-9));
        assert!(!scale_is_noop(2.0));
        assert!(!scale_is_noop(f64::NAN));

        assert!(mirror_axis_is_degenerate(
            point(0.0, 0.0, 0.0),
            point(0.0, 0.0, 0.0)
        ));
        assert!(mirror_axis_is_degenerate(
            point(0.0, 0.0, 0.0),
            point(f64::NAN, 0.0, 0.0)
        ));
    }

    /// The ghost transform matches the release commit's parameters for every
    /// whole-selection mode, and no-op/degenerate drags produce no transform.
    #[test]
    fn ghost_transform_matches_the_mode_parameters_and_skips_noops() {
        let base = point(1.0, 2.0, 0.0);
        let moved = ghost_transform(
            GripMode::Move,
            base,
            base,
            point(4.0, 6.0, 0.0),
        )
        .expect("a real move");
        let mapped = moved.apply_point(point(0.0, 0.0, 0.0));
        assert!(close(mapped.x, 3.0) && close(mapped.y, 4.0), "{mapped:?}");

        let rotated = ghost_transform(
            GripMode::Rotate,
            base,
            point(2.0, 2.0, 0.0),
            point(1.0, 3.0, 0.0),
        )
        .expect("a quarter turn");
        let mapped = rotated.apply_point(point(2.0, 2.0, 0.0));
        assert!(close(mapped.x, 1.0) && close(mapped.y, 3.0), "{mapped:?}");

        // Distance 5 from the base: uniform scale by 5 about the base.
        let scaled =
            ghost_transform(GripMode::Scale, base, base, point(4.0, 6.0, 0.0)).expect("scale 5");
        let mapped = scaled.apply_point(point(2.0, 2.0, 0.0));
        assert!(close(mapped.x, 6.0), "{mapped:?}");
        assert!(close(mapped.y, 2.0), "{mapped:?}");

        // Reflection across the +Y axis through (0, 0): x → −x.
        let mirrored = ghost_transform(
            GripMode::Mirror,
            point(0.0, 0.0, 0.0),
            point(0.0, 0.0, 0.0),
            point(0.0, 1.0, 0.0),
        )
        .expect("a real reflection");
        assert!(mirrored.determinant() < 0.0);
        let mapped = mirrored.apply_point(point(2.0, 3.0, 0.0));
        assert!(close(mapped.x, -2.0) && close(mapped.y, 3.0), "{mapped:?}");

        // No-ops, degenerate axes and non-finite points draw nothing.
        assert!(ghost_transform(GripMode::Move, base, base, base).is_none());
        assert!(ghost_transform(GripMode::Rotate, base, base, base).is_none());
        assert!(ghost_transform(GripMode::Scale, base, base, base).is_none());
        assert!(ghost_transform(GripMode::Scale, base, base, point(2.0, 2.0, 0.0)).is_none());
        assert!(ghost_transform(GripMode::Mirror, base, base, base).is_none());
        assert!(ghost_transform(GripMode::Stretch, base, base, point(5.0, 5.0, 0.0)).is_none());
        assert!(
            ghost_transform(GripMode::Move, base, base, point(f64::NAN, 0.0, 0.0)).is_none()
        );
    }
}
