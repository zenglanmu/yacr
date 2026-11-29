//! Neutral surfaces → the record's surface, and the exact NURBS form a labelled
//! curved face must carry.
//!
//! Two jobs, both about the *form* rather than the label:
//!
//! 1. [`write`] turns a neutral [`BrepSurface`] into what the record holds: a
//!    `Plane` label (with the frame the loop writer projects into), a **labelled
//!    curved** surface (`Cylinder`/`Cone`/`Sphere`/`Torus`, which the record
//!    requires to carry a NURBS form), or a **form** surface (a neutral
//!    [`BrepSurface::Nurbs`] is the record's `Spline`/`RationalSpline` label
//!    itself).
//! 2. [`form_of`] builds that form with `solidcore`'s own `eval::form::surface`:
//!    the exact rational tensor-product NURBS of the analytic surface over a
//!    parameter box, and the box in the form's parameters. The kernel proves the
//!    label against it when the record is built, so the two are the same
//!    geometry by construction rather than by our arithmetic.
//!
//! # Why the box is derived from the loops
//!
//! A record face's `domain` is in its **`parameters()`** surface: for a face that
//! carries a NURBS form, that is the *form's* parameters, and every producer
//! chooses its own (the pinned kernel writes a cylinder's u in radians, a
//! sphere's in quarters of a turn over `[0, 1]`). [`cad_domain::BrepFace::domain`]
//! carries the producer's box verbatim, so its numbers cannot be handed to
//! `form::surface` — that call reads *label* parameters (an angle and a height).
//! The box is therefore derived from the face's own boundary geometry
//! ([`label_box`]), which is exact and parameterisation-free, and the written
//! domain is the form's box that `form::surface` returns for it. The neutral
//! domain is still **required** (a curved face that states none is refused by
//! name): its presence is the producer's statement that the face is a trimmed
//! patch of the label rather than something this build may invent.
//!
//! # Frames
//!
//! A record frame is right-handed with `z = x_axis × y_axis`; `x_axis` is the
//! angle's reference direction and `z` the axis (a sphere's pole, a torus's
//! normal). The neutral fields are the same frame, so `y = z × x` reproduces it
//! exactly. A degenerate frame is refused by name, never repaired.

#![allow(unused_imports, unused_macros)]
use cad_domain::{BrepCurve, BrepFace, BrepSurface, Point3};
use solidcore_record::brep::{Curve, Frame, Surface};

use super::loops::PlaneFrame;
use super::units::{point, record_point};
use super::{add, cross, dot, finite_point, is_axis, mul, normalize, sub};
use crate::error::LiftRefusal;

#[cfg(test)]
mod tests {
    use super::*;

    fn cylinder_surface() -> BrepSurface {
        BrepSurface::Cylinder {
            origin: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            axis: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            ref_dir: Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
            radius: 1.0,
        }
    }

    fn make_face(surface: BrepSurface, domain: Option<[[f64; 2]; 2]>) -> BrepFace {
        BrepFace {
            id: 7,
            surface,
            reversed: false,
            loops: Vec::new(),
            domain,
            tolerance: None,
        }
    }

    fn net(weights: [f64; 3]) -> Vec<Vec<[f64; 4]>> {
        vec![
            vec![[0.0, 0.0, 0.0, weights[0]], [0.0, 1.0, 0.0, 1.0]],
            vec![[1.0, 0.0, 0.0, 1.0], [1.0, 1.0, 0.0, weights[1]]],
            vec![[2.0, 0.0, 0.0, 1.0], [2.0, 1.0, 0.0, weights[2]]],
        ]
    }

    fn form(weights: [f64; 3]) -> Surface {
        let face = make_face(
            BrepSurface::Nurbs {
                u_knots: vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
                v_knots: vec![0.0, 0.0, 1.0, 1.0],
                points: net(weights),
            },
            Some([[0.0, 1.0], [0.0, 1.0]]),
        );
        match write(&face).expect("a well-formed net writes") {
            Written::Form { label } => label,
            _ => panic!("a form face writes as a form label"),
        }
    }

    /// Every weight exactly `1.0` is the record's `Spline` (no weights at all);
    /// any other weight is its `RationalSpline`. Neither is rounded into the
    /// other: a weight of `1.0000000001` is a different surface.
    #[test]
    fn a_unit_weight_net_is_a_spline_and_any_other_weight_a_rational_spline() {
        assert!(matches!(form([1.0, 1.0, 1.0]), Surface::Spline { .. }));
        for weight in [1.0000000001, 0.5, 2.0] {
            assert!(
                matches!(form([1.0, weight, 1.0]), Surface::RationalSpline { .. }),
                "weight {weight}"
            );
        }
    }

    /// A weight that cannot be a point of a surface is refused by name, never
    /// nudged to `1.0` and never divided by.
    #[test]
    fn a_non_positive_or_non_finite_weight_is_refused_by_name() {
        for weight in [0.0, -1.0, 1e-13, f64::NAN] {
            let face = make_face(
                BrepSurface::Nurbs {
                    u_knots: vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
                    v_knots: vec![0.0, 0.0, 1.0, 1.0],
                    points: net([1.0, weight, 1.0]),
                },
                Some([[0.0, 1.0], [0.0, 1.0]]),
            );
            let refusal = write(&face).expect_err("a weight below 1e-12 is refused");
            assert_eq!(
                refusal.code,
                crate::error::LIFT_UNSUPPORTED,
                "weight {weight}"
            );
            assert!(
                refusal.detail.contains("weight") && refusal.detail.contains("(1, 1)"),
                "the refusal names the coefficient: {}",
                refusal.detail
            );
        }
    }

    /// A curved face must state its box; a plane must not need one.
    #[test]
    fn a_curved_face_without_a_domain_is_refused_by_name() {
        let face = make_face(cylinder_surface(), None);
        let refusal = write(&face).expect_err("a curved face without a box is refused");
        assert_eq!(refusal.code, crate::error::LIFT_UNSUPPORTED);
        assert!(
            refusal.detail.contains("(u, v) domain") && refusal.detail.contains("cylinder"),
            "the refusal names the face and the gap: {}",
            refusal.detail
        );

        // A stated box that is not a box is refused too, not ignored.
        for domain in [
            [[0.0, f64::NAN], [0.0, 1.0]],
            [[1.0, 0.0], [0.0, 1.0]],
            [[0.0, 1.0], [2.0, 2.0]],
        ] {
            let face = make_face(cylinder_surface(), Some(domain));
            let refusal = write(&face).expect_err("a degenerate box is refused");
            assert_eq!(refusal.code, crate::error::LIFT_UNSUPPORTED, "{domain:?}");
            assert!(
                refusal.detail.contains("not a positive finite box"),
                "{domain:?}"
            );
        }
    }
}
mod samples;
mod written;
pub(crate) use samples::{
    arc_on_its_own_arcs, circle_form, circular_form, conic_frame, form_of, parameter_scale,
    rescaled, samples,
};
pub(crate) use written::{
    form_surface, frame, frame_fields, label_box, require_domain, write, CurvedKind, Written,
};
