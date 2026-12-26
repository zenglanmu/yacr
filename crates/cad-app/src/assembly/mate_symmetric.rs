//! Symmetric mate placement delta: two planar B-rep faces mirrored across a
//! third planar B-rep face.
//!
//! The **second** reference's component moves. Its planar face is rotated
//! about its own anchor so its normal matches the mirror of the first face's
//! normal, then translated so its anchor lands on the mirror of the first
//! face's anchor. Rotating about the mirrored normal is never constrained;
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

/// The placement delta for a `Symmetric` mate.
///
/// `first` and `second` are the two planar faces and `plane` is the planar
/// symmetry face. The mirror targets are computed from the fixed first face:
/// `anchor' = reflect(first.anchor)` and `normal' = normalize(reflect(first.normal))`.
/// The second component is rotated about its own anchor to point its normal at
/// `normal'` (the deterministic 180-degree fallback in `rotation_between`
/// handles an opposite normal), then translated by `anchor' - second.anchor`.
/// Rotating about the second anchor keeps it fixed, so the translation can use
/// the unrotated anchor. Returns `None` for a flipped row or for any non-planar
/// reference.
pub(crate) fn symmetric_delta(
    first: MateRef,
    second: MateRef,
    plane: MateRef,
    flipped: bool,
) -> Option<Transform3> {
    if flipped {
        return None;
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
        assert_eq!(MateKind::Symmetric.token(), "symmetric");
    }
}
