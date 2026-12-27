#![allow(unused_imports, unused_macros)]
use super::*;

/// The placement delta that makes two infinite lines collinear: rotate the
/// second line's direction onto the first (or its negation when `flipped`)
/// about the second anchor, then move the second anchor to its closest point on
/// the first line. Only the second component moves; the axial position stays
/// free because the move is perpendicular to the first direction. Used by the
/// axis/axis concentric mate and by axis/axis, axis/edge and edge/axis
/// coincident mates (the latter share the same linear-reference geometry).
pub(crate) fn line_coincident_delta(
    first_anchor: Point3,
    first_direction: Point3,
    second_anchor: Point3,
    second_direction: Point3,
    flipped: bool,
) -> Option<Transform3> {
    let d1 = normalized(first_direction)?;
    let d2 = normalized(second_direction)?;
    let target = if flipped {
        Point3 {
            x: -d1.x,
            y: -d1.y,
            z: -d1.z,
        }
    } else {
        d1
    };
    let rotation = rotation_between(d2, target)?;
    let rotated = rotated_about(second_anchor, &rotation);
    // The closest point on the first line to the second anchor: moving there
    // aligns the lines and keeps the axial slide free.
    let along = dot(
        Point3 {
            x: second_anchor.x - first_anchor.x,
            y: second_anchor.y - first_anchor.y,
            z: second_anchor.z - first_anchor.z,
        },
        d1,
    );
    let closest = Point3 {
        x: first_anchor.x + d1.x * along,
        y: first_anchor.y + d1.y * along,
        z: first_anchor.z + d1.z * along,
    };
    let translation = Transform3::translation(Point3 {
        x: closest.x - second_anchor.x,
        y: closest.y - second_anchor.y,
        z: closest.z - second_anchor.z,
    });
    Some(translation.matrix_mul(&rotated))
}

/// The placement delta that makes two linear references parallel: rotate the
/// second direction onto the first (or its negation when `flipped`) about the
/// second anchor. Only the second component rotates, so the position stays
/// free (offset lines stay offset and the axial slide is untouched). Used by
/// the axis/axis, axis/edge and edge/axis parallel mates.
pub(crate) fn line_parallel_delta(
    first_direction: Point3,
    second_anchor: Point3,
    second_direction: Point3,
    flipped: bool,
) -> Option<Transform3> {
    let d1 = normalized(first_direction)?;
    let d2 = normalized(second_direction)?;
    let target = if flipped {
        Point3 {
            x: -d1.x,
            y: -d1.y,
            z: -d1.z,
        }
    } else {
        d1
    };
    let rotation = rotation_between(d2, target)?;
    Some(rotated_about(second_anchor, &rotation))
}

/// The placement delta that makes two linear references perpendicular: rotate
/// the second direction onto the 90-degree direction closest to it in the
/// plane spanned by both (or its negation when `flipped`) about the second
/// anchor. Only the second component rotates, so the position stays free.
/// Used by the axis/axis, axis/edge and edge/axis perpendicular mates.
pub(crate) fn line_perpendicular_delta(
    first_direction: Point3,
    second_anchor: Point3,
    second_direction: Point3,
    flipped: bool,
) -> Option<Transform3> {
    let target = direction_at_angle(
        first_direction,
        second_direction,
        std::f64::consts::FRAC_PI_2,
    )?;
    let target = if flipped {
        Point3 {
            x: -target.x,
            y: -target.y,
            z: -target.z,
        }
    } else {
        target
    };
    let rotation = rotation_between(second_direction, target)?;
    Some(rotated_about(second_anchor, &rotation))
}

/// The placement delta for an angle mate between two linear references:
/// rotate the second direction about the second anchor to `value` degrees
/// from the first on its current side (mirrored when `flipped`). Shares the
/// face/edge angle formula, so a settled pair is a no-op and 0/180 degrees
/// have no flipped solution. Used by the axis/axis, axis/edge and edge/axis
/// angle mates.
pub(crate) fn line_angle_delta(
    first_direction: Point3,
    second_anchor: Point3,
    second_direction: Point3,
    value: Option<f64>,
    flipped: bool,
) -> Option<Transform3> {
    super::mate_flip::angle_side_delta(
        MateKind::Angle,
        value,
        first_direction,
        second_direction,
        second_anchor,
        flipped,
    )
}
