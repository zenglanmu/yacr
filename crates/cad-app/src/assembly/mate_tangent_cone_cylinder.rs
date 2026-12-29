//! Tangent mate placement delta for a conical B-rep face against a cylindrical
//! B-rep face (either selection order).
//!
//! A plane `P` through the cone apex `A` with unit normal `n` is tangent to the
//! cone along one ruling exactly when `dot(n, d) = s sin(theta)` with the unit
//! cone axis `d`, half angle `theta` in `(0, 90 degrees]` and `s in {+1, -1}`;
//! the cone lies on the side of `P` where `dot(n, x - A)` has the sign of `s`.
//! The cylinder (axis anchor `C`, unit direction `e`, radius `R > 0`) is tangent
//! to `P` when `dot(n, e) = 0` and its axis is at signed distance `-s R` from
//! `P`, which puts the cylinder on the side opposite the cone: the tangency is
//! external (the two surfaces touch without crossing `P`).
//!
//! * Cone first (the cylinder moves): `h = |d - dot(d, e) e|`. A unit normal in
//!   the plane perpendicular to `e` with `dot(n, d) = s sin(theta)` exists when
//!   `h > 0` and `h >= sin(theta)`; with
//!   `u = normalize(d - dot(d, e) e)` and `v = normalize(cross(e, u))`,
//!   `n(s) = (s sin(theta) / h) u + (sqrt(h^2 - sin^2(theta)) / h) v`.
//!   Unflipped picks the family whose current signed axis-to-plane distance
//!   `dot(n(s), C - A)` is closer to its target `-s R` (a tie picks `+1`), so a
//!   settled pair in either family re-solves to the identity. The cylinder
//!   translates by `n * (-s R - dot(n, C - A))`; `e` stays fixed.
//! * Cylinder first (the cone moves): `n` is the unit radial direction from the
//!   cylinder axis to the apex (`(A - C) - dot(A - C, e) e`, normalized), or a
//!   deterministic perpendicular to `e` when the apex lies on the axis. The
//!   plane is `dot(n, x - C) = R` (`s = +1`). The cone axis rotates about the
//!   apex to `d' = sin(theta) n + cos(theta) u`, with `u` the unit component of
//!   the old axis perpendicular to `n` (a deterministic perpendicular to `n`
//!   when the axis is parallel to it), then the apex translates onto the plane
//!   at `dot(n, A - C) = R`. The combined delta is
//!   `translation * rotated_about(apex)`, and re-solving the settled pair is
//!   the identity (`n` and `u` are unchanged).
//!
//! `flipped` is supported only for the cylinder-first order:
//!
//! * Cylinder first, `flipped`: the plane normal is the deterministic
//!   `perpendicular_to(e)` (independent of the apex, so it does not move when
//!   the cone is placed), the plane stays `dot(n, x - C) = R`, the cone rotates
//!   to `d' = sin(theta) n + cos(theta) u` as above, and the apex translates
//!   onto the plane at `dot(n, A' - C) = R`. Because `n` is fixed, re-solving
//!   is the identity and the repeated solve is bitwise identical. When the
//!   apex lies on the cylinder axis the unflipped fallback already uses
//!   `perpendicular_to(e)`, so both spellings coincide there.
//! * Cone first, `flipped` is refused (`Some(None)`): reversing `v` gives
//!   `n'(s) = -n(-s)`, the same two unoriented tangent planes with the opposite
//!   normal orientation, so there is no independent flipped solution (a
//!   `MATEFLIP` would be a no-op or merely a tie-break artifact). Only the
//!   unflipped cone-first family above is solved.
//!
//! Invalid references are refused before any geometry is used: a cone needs
//! `radius: None`, a finite half angle in `(0, 90 degrees]`, a finite apex and a
//! normalizable axis direction; a cylinder needs `radius: Some(R)` with finite
//! `R > 0`, no half angle or apex, a finite anchor and a normalizable axis
//! direction. `Some(None)` marks a handled pair that cannot be solved (an
//! invalid reference, `h <= 1e-12`, or `h < sin(theta)`) and `None` marks a
//! pair that is not a cone/cylinder reference pair at all.

use super::assembly_mate::{cross, dot, normalized, rotated_about, rotation_between, MateRef};
use cad_domain::{Point3, Transform3};
include!("sub_scale_length.rs");

#[cfg(test)]
mod tests {
    include!("cone_cylinder.rs");

    #[test]
    fn old_plane_cone_and_sphere_cylinder_pairs_are_unchanged() {
        // Plane/cone: the old example still tilts the axis to dot(n, d) = 0.5
        // and its flipped family mirrors it.
        let plane = MateRef::Face {
            anchor: p(0.0, 0.0, 0.0),
            normal: p(0.0, 0.0, 1.0),
        };
        let apex = p(2.0, 3.0, 4.0);
        let cone_ref = cone(apex, p(0.0, 0.0, 1.0), THIRTY_DEGREES);
        let plane_cone = tangent_delta(plane, cone_ref, false).expect("plane/cone delta");
        let direction = apply_direction(&plane_cone, p(0.0, 0.0, 1.0));
        assert!(near(dot(p(0.0, 0.0, 1.0), direction), 0.5), "{direction:?}");
        assert!(near(apply_point(&plane_cone, apex).z, 0.0));
        let flipped = tangent_delta(plane, cone_ref, true).expect("flipped plane/cone delta");
        let flipped_direction = apply_direction(&flipped, p(0.0, 0.0, 1.0));
        assert!(near(dot(p(0.0, 0.0, 1.0), flipped_direction), -0.5));
        assert!(tangent_delta_cone(plane, cone_ref, false).is_some());
        assert!(tangent_delta_cone_cylinder(plane, cone_ref, false).is_none());

        // Sphere/cylinder: external radial tangency, no flipped side, and the
        // new module does not handle those references.
        let sphere = MateRef::Center {
            anchor: p(5.0, 0.0, 0.0),
            radius: 2.0,
        };
        let cylinder_ref = cylinder(p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0), 1.0);
        let sphere_cylinder = tangent_delta(cylinder_ref, sphere, false).expect("sphere/cylinder");
        assert!(is_pure_translation(&sphere_cylinder));
        let moved_center = apply_point(&sphere_cylinder, p(5.0, 0.0, 0.0));
        assert!(near(moved_center.x, 3.0), "{moved_center:?}");
        assert!(near(moved_center.y, 0.0) && near(moved_center.z, 0.0));
        assert!(tangent_delta(cylinder_ref, sphere, true).is_none());
        assert!(tangent_delta_cone_cylinder(cylinder_ref, sphere, false).is_none());
        assert!(tangent_delta_cone_cylinder(sphere, cylinder_ref, false).is_none());

        // Cone/cone is still not a cone-first/cylinder-second pair, but the
        // cone/cone module now solves it.
        let other_cone = cone(p(5.0, 0.0, 0.0), p(0.0, 0.0, 1.0), THIRTY_DEGREES);
        assert!(tangent_delta_cone_cylinder(cone_ref, other_cone, false).is_none());
        assert!(tangent_delta_cone(cone_ref, other_cone, false)
            .expect("handled cone/cone pair")
            .is_some());
        assert!(tangent_pair_supported(Some(cone_ref), Some(other_cone)));
    }
}
