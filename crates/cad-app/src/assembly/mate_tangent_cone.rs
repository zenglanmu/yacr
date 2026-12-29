//! Tangent mate placement delta for a conical B-rep face against a planar,
//! spherical or cylindrical B-rep face (either selection order).
//!
//! A plane is tangent to a cone along one ruling exactly when the plane passes
//! through the cone apex `A` and its unit normal `n` satisfies
//! `dot(n, d) = side * sin(theta)` with the unit cone axis `d`, the half angle
//! `theta` in `(0, 90 degrees]` and `side in {+1, -1}` choosing one of the two
//! mirror-image tangent families. The sign of the current `dot(n, d)` picks the
//! family (a zero or numerically tiny value picks `+1`); `flipped` mirrors it.
//!
//! * Plane first (a moving cone): rotate the axis about the apex so it matches
//!   `side * sin * n + cos * u` (`u` the axis component perpendicular to the
//!   plane), then translate the apex along `n` onto the plane.
//! * Cone first (a moving plane): rotate the plane normal about its anchor to
//!   `side * sin * d + cos * u` (`u` the normal component perpendicular to the
//!   axis), then translate the plane along the new normal so it passes through
//!   the apex.
//!
//! Both moves keep the apex (plane first) or the plane anchor (cone first)
//! fixed while rotating, use `Transform3`'s `translation * rotated_about`
//! convention and are idempotent at the solved state. The cone must carry
//! `radius: None`, a valid finite half angle and a finite world apex; anything
//! else is refused.
//!
//! A sphere of radius `r_s` centred at `C` is tangent to the cone's lateral
//! surface when its signed distance to that surface,
//! `f = rho_c cos(theta) - u_c sin(theta)` (positive outside), equals
//! `side * r_s` with `side = +1` outside the cone and `side = -1` inside it;
//! the sign of the current `f` picks the family (`f >= -1e-12` picks `+1`)
//! and `flipped` mirrors it. With `e` the unit radial direction from the axis
//! to the centre and `d` the unit axis, the unit gradient
//! `g = cos(theta) e - sin(theta) d` changes `f` by `t` under a centre move
//! `t g`, so the sphere moves by `(side r_s - f) g` and the cone by
//! `(f - side r_s) g`. The tangency point `T = C - side r_s g` must lie on
//! the positive nappe: `u_T = dot(T - A, d) = u_c + side r_s sin(theta)` using
//! the final geometry must be non-negative, else the pair is refused. On the
//! axis (`rho_c <= 1e-12`) a deterministic perpendicular is used for `e`;
//! when the gradient move would cross the axis (the inside family), the
//! centre is moved onto the axis at the target axial station instead, keeping
//! the solve one-shot and idempotent.
//!
//! Cone/cylinder pairs are solved in `mate_tangent_cone_cylinder.rs`: the
//! unflipped external family translates the cylinder (cone first) or rotates
//! the cone about its apex and translates it onto the common tangent plane
//! (cylinder first); `flipped` is supported only for cylinder first (a fixed
//! perpendicular to the cylinder axis, idempotent), while cone first refuses
//! it because its two `v` sign choices are the same two unoriented planes.
//!
//! Cone/cone pairs are solved in `mate_tangent_cone_pair.rs`: the first cone
//! fixes the common tangent plane and contact ruling, and the second cone
//! rotates about its apex onto the plane's other side and moves its apex onto
//! that ruling. `flipped` selects the mirror tangent-plane family (`s = -1`);
//! both families are steady state and idempotent. Both half angles must be
//! strictly inside `(0, 90 degrees)` with `cos(theta) > 1e-12`; the plane/cone
//! and sphere/cone rules above keep accepting `theta = 90 degrees`.

use super::assembly_mate::{dot, normalized, rotated_about, rotation_between, MateRef};
use cad_domain::{Point3, Transform3};
include!("sub_scale.rs");
include!("plane_cone.rs");
