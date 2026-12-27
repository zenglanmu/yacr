//! Symmetric mate placement delta: two references mirrored across a planar
//! B-rep symmetry face.
//!
//! The **second** reference's component moves. Two planar faces are mirrored
//! by rotating the second face about its own anchor so its normal matches the
//! mirror of the first face's normal, then translating its anchor onto the
//! mirror of the first face's anchor. Two linear references (a mesh edge or a
//! cylindrical/conical axis, in any combination) are mirrored by rotating the
//! second reference about its own anchor so its direction is parallel to the
//! mirror of the first direction (the nearer of the two opposite directions,
//! so a settled line is a fixed point) and translating its anchor
//! perpendicular onto the mirrored line, leaving the position along that line
//! free. Two spherical centres are mirrored by translating the second centre
//! onto the mirror of the first centre, without rotating the component.
//! `flipped` is not a supported spelling and returns `None`.

use super::assembly_mate::{dot, normalized, rotated_about, rotation_between, MateRef};
use cad_domain::{Point3, Transform3};

fn sub(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x - b.x,
        y: a.y - b.y,
        z: a.z - b.z,
    }
}

fn scale(v: Point3, factor: f64) -> Point3 {
    Point3 {
        x: v.x * factor,
        y: v.y * factor,
        z: v.z * factor,
    }
}

/// The mirror of `point` across the plane through `origin` with unit `normal`.
fn reflect_point(point: Point3, origin: Point3, normal: Point3) -> Point3 {
    let signed = dot(sub(point, origin), normal);
    sub(point, scale(normal, 2.0 * signed))
}

/// The mirror of the direction `vector` across the plane with unit `normal`.
fn reflect_direction(vector: Point3, normal: Point3) -> Point3 {
    let signed = dot(vector, normal);
    sub(vector, scale(normal, 2.0 * signed))
}

/// The anchor and direction of a linear reference (a mesh edge or a
/// cylindrical/conical face axis).
fn line_reference(reference: MateRef) -> Option<(Point3, Point3)> {
    match reference {
        MateRef::Edge { anchor, direction }
        | MateRef::Axis {
            anchor, direction, ..
        } => Some((anchor, direction)),
        _ => None,
    }
}

/// The placement delta that mirrors two linear references across a planar
/// symmetry face.
///
/// `first` and `second` are edges or axes and `plane` is the planar symmetry
/// face. The first line is mirrored about the plane:
/// `anchor' = reflect(first.anchor)` and
/// `direction' = normalize(reflect(first.direction))`. The second component is
/// rotated about its own anchor so its direction is parallel to `direction'`
/// (the nearer of `direction'` and `-direction'`, so a settled line is not
/// rotated back), then translated by the perpendicular component of
/// `second.anchor - anchor'` relative to the mirrored line; its position along
/// the mirrored line is left free. Returns `None` for a non-linear reference
/// or a non-planar plane.
pub(crate) fn symmetric_line_delta(
    first: MateRef,
    second: MateRef,
    plane: MateRef,
) -> Option<Transform3> {
    let (first_anchor, first_direction) = line_reference(first)?;
    let (second_anchor, second_direction) = line_reference(second)?;
    let MateRef::Face {
        anchor: plane_anchor,
        normal: plane_normal,
    } = plane
    else {
        return None;
    };
    let plane_normal = normalized(plane_normal)?;
    let first_direction = normalized(first_direction)?;
    let second_direction = normalized(second_direction)?;
    let mirror_anchor = reflect_point(first_anchor, plane_anchor, plane_normal);
    let mirror_direction = normalized(reflect_direction(first_direction, plane_normal))?;
    let target = if dot(second_direction, mirror_direction) >= 0.0 {
        mirror_direction
    } else {
        scale(mirror_direction, -1.0)
    };
    let rotation = rotation_between(second_direction, target)?;
    let rotated = rotated_about(second_anchor, &rotation);
    let offset = sub(second_anchor, mirror_anchor);
    let along = dot(offset, mirror_direction);
    let perpendicular = sub(offset, scale(mirror_direction, along));
    let translation = Transform3::translation(scale(perpendicular, -1.0));
    Some(translation.matrix_mul(&rotated))
}

/// The placement delta that mirrors two spherical centres across a planar
/// symmetry face.
///
/// `first_anchor` and `second_anchor` are the world centres of the two
/// spheres and `plane_anchor`/`plane_normal` describe the planar symmetry
/// face. The second centre is translated onto the mirror of the first centre
/// (`target = reflect_point(first_anchor)`), so the second component only
/// translates and never rotates. A settled pair yields the identity
/// translation, which the solver's no-op check skips. Returns `None` for a
/// zero-length plane normal.
pub(crate) fn symmetric_point_delta(
    first_anchor: Point3,
    second_anchor: Point3,
    plane_anchor: Point3,
    plane_normal: Point3,
) -> Option<Transform3> {
    let plane_normal = normalized(plane_normal)?;
    let target = reflect_point(first_anchor, plane_anchor, plane_normal);
    Some(Transform3::translation(sub(target, second_anchor)))
}

/// The placement delta for a `Symmetric` mate.
///
/// `first` and `second` are either two planar faces, two linear references
/// (edges/axes, in any combination) or two spherical centres and `plane` is
/// the planar symmetry face.
/// For faces the mirror targets are computed from the fixed first face:
/// `anchor' = reflect(first.anchor)` and `normal' = normalize(reflect(first.normal))`.
/// The second component is rotated about its own anchor to point its normal at
/// `normal'` (the deterministic 180-degree fallback in `rotation_between`
/// handles an opposite normal), then translated by `anchor' - second.anchor`.
/// Rotating about the second anchor keeps it fixed, so the translation can use
/// the unrotated anchor. Linear references use [`symmetric_line_delta`] and
/// spherical centres use [`symmetric_point_delta`].
/// Returns `None` for a flipped row, a mixed face/linear pair or for any
/// non-planar or mixed reference.
pub(crate) fn symmetric_delta(
    first: MateRef,
    second: MateRef,
    plane: MateRef,
    flipped: bool,
) -> Option<Transform3> {
    if flipped {
        return None;
    }
    if line_reference(first).is_some() && line_reference(second).is_some() {
        return symmetric_line_delta(first, second, plane);
    }
    if let (
        MateRef::Center {
            anchor: first_anchor,
            ..
        },
        MateRef::Center {
            anchor: second_anchor,
            ..
        },
        MateRef::Face {
            anchor: plane_anchor,
            normal: plane_normal,
        },
    ) = (first, second, plane)
    {
        return symmetric_point_delta(first_anchor, second_anchor, plane_anchor, plane_normal);
    }
    let (
        MateRef::Face {
            anchor: first_anchor,
            normal: first_normal,
        },
        MateRef::Face {
            anchor: second_anchor,
            normal: second_normal,
        },
        MateRef::Face {
            anchor: plane_anchor,
            normal: plane_normal,
        },
    ) = (first, second, plane)
    else {
        return None;
    };
    let plane_normal = normalized(plane_normal)?;
    let first_normal = normalized(first_normal)?;
    let mirror_anchor = reflect_point(first_anchor, plane_anchor, plane_normal);
    let mirror_normal = normalized(reflect_direction(first_normal, plane_normal))?;
    let rotation = rotation_between(second_normal, mirror_normal)?;
    let rotated = rotated_about(second_anchor, &rotation);
    let translation = Transform3::translation(sub(mirror_anchor, second_anchor));
    Some(translation.matrix_mul(&rotated))
}

#[cfg(test)]
mod tests {
    use super::*;
    use cad_domain::MateKind;

    fn p(x: f64, y: f64, z: f64) -> Point3 {
        Point3 { x, y, z }
    }

    fn face(anchor: Point3, normal: Point3) -> MateRef {
        MateRef::Face { anchor, normal }
    }

    fn apply_point(transform: &Transform3, point: Point3) -> Point3 {
        let m = &transform.matrix;
        p(
            m[0][0] * point.x + m[0][1] * point.y + m[0][2] * point.z + m[0][3],
            m[1][0] * point.x + m[1][1] * point.y + m[1][2] * point.z + m[1][3],
            m[2][0] * point.x + m[2][1] * point.y + m[2][2] * point.z + m[2][3],
        )
    }

    fn apply_direction(transform: &Transform3, direction: Point3) -> Point3 {
        let m = &transform.matrix;
        p(
            m[0][0] * direction.x + m[0][1] * direction.y + m[0][2] * direction.z,
            m[1][0] * direction.x + m[1][1] * direction.y + m[1][2] * direction.z,
            m[2][0] * direction.x + m[2][1] * direction.y + m[2][2] * direction.z,
        )
    }

    fn is_identity(transform: &Transform3) -> bool {
        let identity = Transform3::identity().matrix;
        (0..3).all(|row| {
            (0..4)
                .all(|column| (transform.matrix[row][column] - identity[row][column]).abs() < 1e-9)
        })
    }

    #[test]
    fn the_second_face_lands_on_the_mirror_of_the_first() {
        // Symmetry plane: z = 0, normal +Z.
        let plane = face(p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0));
        // First face: plane z = 10, normal -Z, anchored at (0, 0, 10).
        let first = face(p(0.0, 0.0, 10.0), p(0.0, 0.0, -1.0));
        // Second face: plane z = 3, normal -Z, anchored at (2, 3, 3).
        let second = face(p(2.0, 3.0, 3.0), p(0.0, 0.0, -1.0));
        let delta = symmetric_delta(first, second, plane, false).expect("symmetric delta");

        let moved_anchor = apply_point(&delta, p(2.0, 3.0, 3.0));
        let moved_normal = apply_direction(&delta, p(0.0, 0.0, -1.0));
        assert!(
            (moved_anchor.x).abs() < 1e-9
                && (moved_anchor.y).abs() < 1e-9
                && (moved_anchor.z + 10.0).abs() < 1e-9,
            "the anchor mirrors across z = 0: {moved_anchor:?}"
        );
        assert!(
            (moved_normal.z - 1.0).abs() < 1e-9,
            "the normal mirrors across z = 0: {moved_normal:?}"
        );

        // Re-solving the settled pair is a no-op.
        let settled = face(moved_anchor, moved_normal);
        let again = symmetric_delta(first, settled, plane, false).expect("settled symmetric delta");
        assert!(is_identity(&again), "{again:?}");

        // Rotating the moved face about its (mirrored) normal is preserved.
        let rotated = face(moved_anchor, moved_normal);
        let delta = symmetric_delta(first, rotated, plane, false).expect("rotated delta");
        assert!(is_identity(&delta), "{delta:?}");
    }

    #[test]
    fn an_oblique_mirror_plane_maps_a_face_to_its_mirror() {
        // Symmetry plane: x + y = 0 (normal (1, 1, 0)/sqrt 2).
        let s = std::f64::consts::FRAC_1_SQRT_2;
        let plane = face(p(0.0, 0.0, 0.0), p(s, s, 0.0));
        // First face: plane x = 10, normal +X, anchored at (10, 0, 0).
        let first = face(p(10.0, 0.0, 0.0), p(1.0, 0.0, 0.0));
        // Second face: plane y = 6, normal +Y, anchored at (4, 6, 1).
        let second = face(p(4.0, 6.0, 1.0), p(0.0, 1.0, 0.0));
        let delta = symmetric_delta(first, second, plane, false).expect("symmetric delta");

        // Mirror of (10, 0, 0) across x + y = 0: (0, -10, 0).
        let moved_anchor = apply_point(&delta, p(4.0, 6.0, 1.0));
        assert!(
            moved_anchor.x.abs() < 1e-9
                && (moved_anchor.y + 10.0).abs() < 1e-9
                && moved_anchor.z.abs() < 1e-9,
            "{moved_anchor:?}"
        );
        // Mirror of +X across x + y = 0: -Y.
        let moved_normal = apply_direction(&delta, p(0.0, 1.0, 0.0));
        assert!(
            moved_normal.x.abs() < 1e-9 && (moved_normal.y + 1.0).abs() < 1e-9,
            "{moved_normal:?}"
        );

        let settled = face(moved_anchor, moved_normal);
        assert!(is_identity(
            &symmetric_delta(first, settled, plane, false).expect("settled delta")
        ));
    }

    #[test]
    fn two_linear_references_mirror_across_the_plane() {
        // Symmetry plane: z = 0, normal +Z.
        let plane = face(p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0));
        let x = p(1.0, 0.0, 0.0);
        let axis = |anchor: Point3, direction: Point3| MateRef::Axis {
            anchor,
            direction,
            radius: Some(3.0),
            half_angle: None,
            apex: None,
        };
        // First axis along X through (0, 0, 6); second along Y through
        // (3, 0, 10).
        let first = axis(p(0.0, 0.0, 6.0), x);
        let second = axis(p(3.0, 0.0, 10.0), p(0.0, 1.0, 0.0));
        let delta = symmetric_delta(first, second, plane, false).expect("linear delta");

        let moved_anchor = apply_point(&delta, p(3.0, 0.0, 10.0));
        let moved_direction = apply_direction(&delta, p(0.0, 1.0, 0.0));
        // The anchor lands on the mirrored line y = 0, z = -6 (x is free and
        // kept); the direction aligns with the mirror of X, which is X.
        assert!(
            (moved_anchor.x - 3.0).abs() < 1e-9
                && moved_anchor.y.abs() < 1e-9
                && (moved_anchor.z + 6.0).abs() < 1e-9,
            "{moved_anchor:?}"
        );
        assert!(
            (moved_direction.x - 1.0).abs() < 1e-9
                && moved_direction.y.abs() < 1e-9
                && moved_direction.z.abs() < 1e-9,
            "{moved_direction:?}"
        );

        let settled = axis(moved_anchor, moved_direction);
        let again = symmetric_delta(first, settled, plane, false).expect("settled delta");
        assert!(is_identity(&again), "{again:?}");

        // The anti-parallel settled direction is neither rotated nor moved.
        let reversed = axis(moved_anchor, p(-1.0, 0.0, 0.0));
        let idle = symmetric_delta(first, reversed, plane, false).expect("reversed delta");
        assert!(is_identity(&idle), "{idle:?}");
    }

    #[test]
    fn two_spherical_centres_mirror_across_the_plane() {
        let plane = face(p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0));
        let center = |anchor: Point3| MateRef::Center {
            anchor,
            radius: 3.0,
        };
        let first = center(p(0.0, 0.0, 6.0));
        let second = center(p(3.0, 0.0, 10.0));
        let delta = symmetric_delta(first, second, plane, false).expect("centre delta");
        let moved = apply_point(&delta, p(3.0, 0.0, 10.0));
        assert!(
            moved.x.abs() < 1e-9 && moved.y.abs() < 1e-9 && (moved.z + 6.0).abs() < 1e-9,
            "{moved:?}"
        );
        // Only translation: the second centre moves, directions stay put.
        let moved_x = apply_direction(&delta, p(1.0, 0.0, 0.0));
        assert!(
            (moved_x.x - 1.0).abs() < 1e-9 && moved_x.y.abs() < 1e-9 && moved_x.z.abs() < 1e-9,
            "{moved_x:?}"
        );
        let settled = center(moved);
        assert!(is_identity(
            &symmetric_delta(first, settled, plane, false).expect("settled centre delta")
        ));

        // Oblique plane x + z = 0: the mirror of (5, 0, 6) is (-6, 0, -5).
        let s = std::f64::consts::FRAC_1_SQRT_2;
        let oblique = face(p(0.0, 0.0, 0.0), p(s, 0.0, s));
        let oblique_first = center(p(5.0, 0.0, 6.0));
        let oblique_second = center(p(0.0, 0.0, 0.0));
        let oblique_delta = symmetric_delta(oblique_first, oblique_second, oblique, false)
            .expect("oblique centre delta");
        let oblique_moved = apply_point(&oblique_delta, p(0.0, 0.0, 0.0));
        assert!(
            (oblique_moved.x + 6.0).abs() < 1e-9
                && oblique_moved.y.abs() < 1e-9
                && (oblique_moved.z + 5.0).abs() < 1e-9,
            "{oblique_moved:?}"
        );
    }

    #[test]
    fn symmetric_delta_refuses_flip_and_non_planar_references() {
        let x = p(1.0, 0.0, 0.0);
        let plane = face(p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0));
        let face_ref = face(p(1.0, 0.0, 0.0), x);
        let edge_ref = MateRef::Edge {
            anchor: p(0.0, 0.0, 0.0),
            direction: x,
        };
        let axis_ref = MateRef::Axis {
            anchor: p(0.0, 0.0, 0.0),
            direction: x,
            radius: Some(3.0),
            half_angle: None,
            apex: None,
        };
        let center_ref = MateRef::Center {
            anchor: p(0.0, 0.0, 0.0),
            radius: 3.0,
        };
        assert!(symmetric_delta(face_ref, face_ref, plane, true).is_none());
        assert!(symmetric_delta(edge_ref, face_ref, plane, false).is_none());
        assert!(symmetric_delta(face_ref, edge_ref, plane, false).is_none());
        assert!(symmetric_delta(face_ref, face_ref, edge_ref, false).is_none());
        assert!(symmetric_delta(axis_ref, face_ref, plane, false).is_none());
        assert!(symmetric_delta(face_ref, face_ref, axis_ref, false).is_none());
        assert!(symmetric_delta(center_ref, face_ref, plane, false).is_none());
        assert!(symmetric_delta(face_ref, center_ref, plane, false).is_none());
        assert!(symmetric_delta(face_ref, face_ref, center_ref, false).is_none());
        assert!(symmetric_delta(center_ref, edge_ref, plane, false).is_none());
        assert!(symmetric_delta(edge_ref, center_ref, plane, false).is_none());
        assert!(symmetric_delta(center_ref, center_ref, edge_ref, false).is_none());
        assert!(symmetric_delta(center_ref, center_ref, axis_ref, false).is_none());
        assert!(symmetric_delta(center_ref, center_ref, center_ref, false).is_none());
        assert!(symmetric_delta(center_ref, center_ref, plane, true).is_none());
        assert_eq!(MateKind::Symmetric.token(), "symmetric");
    }
}
