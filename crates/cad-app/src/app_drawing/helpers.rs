#![allow(unused_imports, unused_macros)]
use super::*;
#[cfg(test)]
mod tests {
    use super::{plan_chamfer, plan_fillet, TwoLineInput};
    use cad_domain::{Point3, SemanticGeometry};

    fn p(x: f64, y: f64) -> Point3 {
        Point3 { x, y, z: 0.0 }
    }
    /// The L corner: L1 the +x axis, L2 the +y axis, picked on the +x/+y arms.
    fn corner_input() -> TwoLineInput {
        TwoLineInput {
            first: (p(0.0, 0.0), p(10.0, 0.0)),
            pick_first: p(8.0, 0.0),
            second: (p(0.0, 0.0), p(0.0, 10.0)),
            pick_second: p(0.0, 8.0),
        }
    }
    /// The plan-level refusals the session typed channel cannot carry (it refuses
    /// a negative/non-finite value before it can reach the command), so they are
    /// pinned directly on the pure helpers.
    #[test]
    fn plan_refuses_negative_or_non_finite_distance_and_radius() {
        let input = corner_input();
        for bad in [-1.0, f64::NAN, f64::INFINITY] {
            assert!(
                plan_chamfer(&input, bad, 1.0, 1e-9).is_err(),
                "CHAMFER A = {bad} must be refused"
            );
            assert!(
                plan_chamfer(&input, 1.0, bad, 1e-9).is_err(),
                "CHAMFER B = {bad} must be refused"
            );
            assert!(
                plan_fillet(&input, bad, 1e-9).is_err(),
                "FILLET R = {bad} must be refused"
            );
        }
    }
    #[test]
    fn plan_refuses_a_degenerate_line_and_a_collinear_pair() {
        // A zero-length first line has no direction.
        let degenerate = TwoLineInput {
            first: (p(0.0, 0.0), p(0.0, 0.0)),
            pick_first: p(8.0, 0.0),
            second: (p(0.0, 0.0), p(0.0, 10.0)),
            pick_second: p(0.0, 8.0),
        };
        assert!(plan_chamfer(&degenerate, 1.0, 1.0, 1e-9).is_err());
        // Collinear lines share no unique corner.
        let collinear = TwoLineInput {
            first: (p(0.0, 0.0), p(10.0, 0.0)),
            pick_first: p(8.0, 0.0),
            second: (p(2.0, 0.0), p(3.0, 0.0)),
            pick_second: p(2.5, 0.0),
        };
        assert!(plan_fillet(&collinear, 1.0, 1e-9).is_err());
    }
    #[test]
    fn fillet_zero_radius_equals_chamfer_zero_zero_at_the_plan_level() {
        let input = corner_input();
        let chamfer = plan_chamfer(&input, 0.0, 0.0, 1e-9).unwrap();
        let fillet = plan_fillet(&input, 0.0, 1e-9).unwrap();
        assert_eq!(chamfer.first, fillet.first);
        assert_eq!(chamfer.second, fillet.second);
        assert!(chamfer.inserted.is_none() && fillet.inserted.is_none());
    }
    #[test]
    fn fillet_centre_is_at_the_radius_from_both_lines() {
        let edit = plan_fillet(&corner_input(), 2.0, 1e-9).unwrap();
        match edit.inserted {
            Some(SemanticGeometry::Arc { center, radius, .. }) => {
                assert!((radius - 2.0).abs() < 1e-9);
                // Distance from the centre to the x-axis (L1) and y-axis (L2).
                assert!((center.y.abs() - radius).abs() < 1e-9, "{center:?}");
                assert!((center.x.abs() - radius).abs() < 1e-9, "{center:?}");
            }
            other => panic!("expected a tangent ARC, got {other:?}"),
        }
    }
}
mod apply_drawing_patches;
mod next_transaction_id;
mod plan_fillet;
pub(crate) use apply_drawing_patches::apply_drawing_patches;
pub(crate) use next_transaction_id::{
    class_name, corner_frame, corner_tolerance, current_dim_style, distance, geometry_kind,
    is_finite_point, is_multiline_text_source, next_transaction_id, offset_tolerance, plan_chamfer,
    point_from, resolve_created_text_style, resolve_created_text_style_named, retarget,
    straight_line, unit_xy, CornerFrame, TwoLineEdit, TwoLineInput, TEXT_STYLE_NAME,
};
pub(crate) use plan_fillet::{
    normalize_signed, offset_arc, offset_circle, offset_line, plan_fillet,
};
