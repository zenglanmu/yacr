#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn transform_moves_source_edges_with_the_loops() {
    let mut loop_ = rect(0.0, 0.0, 10.0, 10.0);
    loop_.source_edges = Some(vec![BoundaryEdge::Line {
        start: [0.0, 0.0],
        end: [10.0, 0.0],
    }]);
    let hatch = HatchGeometry::new(
        vec![loop_],
        HatchPlane::default(),
        HatchStyle::Normal,
        HatchFill::Solid,
        Vec::new(),
        None,
        HatchPatternType::UserDefined,
    )
    .expect("valid hatch");
    let moved = hatch
        .transformed(&Transform3::translation(Point3 {
            x: 5.0,
            y: 0.0,
            z: 0.0,
        }))
        .expect("translate");
    let edges = moved.loops()[0]
        .source_edges
        .as_ref()
        .expect("source edges survive the transform");
    match &edges[0] {
        BoundaryEdge::Line { start, end } => {
            assert!((start[0] - 5.0).abs() < 1e-9, "{start:?}");
            assert!((end[0] - 15.0).abs() < 1e-9, "{end:?}");
        }
        other => panic!("expected a line edge, got {other:?}"),
    }
}

// ---------------------------------------------------------------------------
// Import-path depth probes (ADR B6: the import path never rejects, so a loop
// may touch another loop's boundary).
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn import_depth_probes_several_vertices_when_the_first_touches_a_boundary() {
    // The triangle's first vertex sits on the outer loop's right edge, where the
    // even-odd crossing test reports "outside"; its other two vertices are
    // strictly inside. The creation path would reject this set, but the import
    // path keeps it, so a first-vertex-only depth would call the triangle an
    // outer loop and `Ignore` would fill it instead of dropping it.
    let loops = vec![
        rect(0.0, 0.0, 10.0, 10.0),
        HatchLoop::new(
            vec![[10.0, 5.0], [2.0, 2.0], [2.0, 8.0]],
            Vec::new(),
            HatchLoopFlags::default(),
        ),
    ];
    let (hatch, reasons) = HatchGeometry::from_import(
        loops,
        HatchPlane::default(),
        HatchStyle::Ignore,
        HatchFill::Solid,
        Vec::new(),
        None,
        HatchPatternType::UserDefined,
    );
    assert!(reasons.is_empty(), "{reasons:?}");
    // `Ignore` keeps depth-0 loops only: the outer square (100), not the
    // triangle (24) that is nested inside it.
    assert!((display_area(&hatch) - 100.0).abs() < 1e-6);
}
/// Fill-level guard for `sample_loop`: a four-quadrant loop whose bulges match
/// the arc side samples onto the analytic circle, and one whose bulges do not
/// samples the inward scallop — in both vertex orders and both bulge signs.
///
/// The equivalent **display**-level assertions live in
/// `cad-geometry/tests/bulge_display.rs`; the two must never diverge again (the
/// display used to mirror every arc across its chord while the fill did not).
#[test]
pub(crate) fn bulged_hatch_loop_samples_follow_the_bulge_sign_not_the_winding() {
    let radius = 10.0;
    let bulge = std::f64::consts::FRAC_PI_8.tan();
    let mut ccw_points: Vec<[f64; 2]> = (0..4)
        .map(|index| {
            let angle = index as f64 * std::f64::consts::FRAC_PI_2;
            let (sin, cos) = angle.sin_cos();
            [radius * cos, radius * sin]
        })
        .collect();
    let scallop = radius * (std::f64::consts::SQRT_2 - 1.0);
    for ccw in [true, false] {
        if !ccw {
            ccw_points.reverse();
        }
        for sign in [1.0, -1.0] {
            let loop_ = HatchLoop::new(
                ccw_points.clone(),
                vec![sign * bulge; 4],
                HatchLoopFlags::default(),
            );
            let ring = sample_loop(&loop_);
            let (min, max) = ring.iter().fold((f64::INFINITY, 0.0f64), |acc, q| {
                let r = q[0].hypot(q[1]);
                (acc.0.min(r), acc.1.max(r))
            });
            assert!(
                max <= radius + 1e-9,
                "ccw={ccw} sign={sign}: a fill sample overshoots the circle (max {max})"
            );
            if ccw == (sign > 0.0) {
                assert!(
                    (min - radius).abs() < 1e-9,
                    "ccw={ccw} sign={sign}: expected the analytic circle, min {min}"
                );
            } else {
                assert!(
                    (min - scallop).abs() < 1e-9,
                    "ccw={ccw} sign={sign}: expected the scallop apex {scallop}, min {min}"
                );
            }
        }
    }
}
/// Regression guard for the hatch **fill** sampler (`geometry::push_bulge_points`):
/// the loop samples must lie on the analytic circle and bow to the side the
/// signed bulge encodes. The mirrored centre this guards against mirrored every
/// fill edge, while the semicircle-only tests used before were invariant.
#[test]
pub(crate) fn hatch_fill_bulge_samples_match_the_analytic_arc() {
    bulge_cases::assert_table_is_hand_computed();
    for case in bulge_cases::table() {
        let mut out: Vec<[f64; 2]> = Vec::new();
        push_bulge_points(&mut out, case.p0, case.p1, case.bulge);
        bulge_cases::assert_samples(
            "cad-domain hatch fill (push_bulge_points)",
            &case,
            &out,
            1e-9 * (1.0 + case.radius),
        );
        // The sampler caps its angular step at 0.05 rad with at least 2 steps.
        let steps = ((case.included_angle.abs() / 0.05).ceil() as usize).clamp(2, 4096);
        let half_step = 0.5 * case.included_angle.abs() / steps as f64;
        bulge_cases::assert_apex(
            "cad-domain hatch fill (push_bulge_points)",
            &case,
            &out,
            2.0 * case.radius * (1.0 - half_step.cos()) + 1e-9,
        );
    }
}
