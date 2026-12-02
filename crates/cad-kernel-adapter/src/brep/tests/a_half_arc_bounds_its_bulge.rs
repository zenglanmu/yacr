#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn a_half_arc_bounds_its_bulge() {
    // A half circle from (1, 0) to (-1, 0) about +z bulges to y = 2, which an
    // endpoint-only estimate would miss entirely.
    let brep = BrepData {
        shells: vec![BrepShell {
            id: 0,
            faces: vec![BrepFace {
                id: 0,
                surface: BrepSurface::Plane {
                    origin: p(0.0, 0.0, 0.0),
                    normal: p(0.0, 0.0, 1.0),
                    u_dir: p(1.0, 0.0, 0.0),
                },
                reversed: false,
                loops: vec![BrepLoop {
                    edges: vec![BrepCurve::Arc {
                        center: p(0.0, 0.0, 0.0),
                        normal: p(0.0, 0.0, 1.0),
                        u_dir: p(1.0, 0.0, 0.0),
                        radius: 2.0,
                        start: p(2.0, 0.0, 0.0),
                        end: p(-2.0, 0.0, 0.0),
                    }],
                }],
                tolerance: None,
                domain: None,
            }],
        }],
        placement: None,
        tolerance: None,
        kernel_record: None,
    };
    let (min, max) = crate::solid_tolerance::brep_bounds(&brep).expect("bounds");
    assert!(max.y >= 2.0 - 1e-12, "the bulge reaches y = 2: {max:?}");
    assert!(
        min.x <= -2.0 + 1e-12 && max.x >= 2.0 - 1e-12,
        "the ends bound x: {min:?} {max:?}"
    );
}
#[test]
pub(crate) fn an_arc_on_a_cylinder_side_face_is_refused_by_name() {
    let face = BrepFace {
        id: 0,
        surface: BrepSurface::Cylinder {
            origin: p(0.0, 0.0, 0.0),
            axis: p(0.0, 0.0, 1.0),
            ref_dir: p(1.0, 0.0, 0.0),
            radius: 1.0,
        },
        reversed: false,
        loops: vec![
            BrepLoop {
                edges: vec![BrepCurve::Arc {
                    center: p(0.0, 0.0, 0.0),
                    normal: p(0.0, 0.0, 1.0),
                    u_dir: p(1.0, 0.0, 0.0),
                    radius: 1.0,
                    start: p(1.0, 0.0, 0.0),
                    end: p(0.0, 1.0, 0.0),
                }],
            },
            BrepLoop {
                edges: vec![BrepCurve::Arc {
                    center: p(0.0, 0.0, 1.0),
                    normal: p(0.0, 0.0, 1.0),
                    u_dir: p(1.0, 0.0, 0.0),
                    radius: 1.0,
                    start: p(1.0, 0.0, 1.0),
                    end: p(0.0, 1.0, 1.0),
                }],
            },
        ],
        tolerance: None,
        domain: None,
    };
    let err = tessellate_face(&face, 0.01, 0.35).expect_err("trimmed cylinder is P2.1b");
    assert!(err.is_unsupported());
    assert!(
        err.reason().contains("circular arc"),
        "the refusal names the arc: {}",
        err.reason()
    );
}
/// A 3×2 control net (`degree 2` in `u`, `1` in `v`), all weights 1: a surface
/// that bulges to `z = 0.5` between the control rows.
pub(crate) fn nurbs_hull_net() -> Vec<Vec<[f64; 4]>> {
    vec![
        vec![[0.0, 0.0, 0.0, 1.0], [0.0, 2.0, 0.0, 1.0]],
        vec![[1.0, 0.0, 1.0, 1.0], [1.0, 2.0, 1.0, 1.0]],
        vec![[2.0, 0.0, 0.0, 1.0], [2.0, 2.0, 0.0, 1.0]],
    ]
}
pub(crate) fn nurbs_face(id: u32) -> BrepFace {
    BrepFace {
        id,
        surface: BrepSurface::Nurbs {
            u_knots: vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            v_knots: vec![0.0, 0.0, 1.0, 1.0],
            points: nurbs_hull_net(),
        },
        reversed: false,
        loops: Vec::new(),
        domain: Some([[0.0, 1.0], [0.0, 1.0]]),
        tolerance: None,
    }
}
#[test]
pub(crate) fn a_nurbs_face_is_refused_naming_solidcore_tess() {
    let face = nurbs_face(4);
    let err = tessellate_face(&face, 0.01, 0.35).expect_err("no NURBS mesher in this build");
    assert!(err.is_unsupported(), "{err:?}");
    assert!(
        err.reason().contains("solidcore-tess"),
        "the refusal names the missing mesher: {}",
        err.reason()
    );
    assert!(
        err.reason().contains("nurbs"),
        "the refusal names the surface: {}",
        err.reason()
    );
}
/// The bounds estimate uses the **dehomogenised control net**, so it is a
/// superset of the surface (convex hull), never an under-estimate.
#[test]
pub(crate) fn the_nurbs_control_box_contains_sampled_points_of_the_surface() {
    let brep = BrepData {
        shells: vec![BrepShell {
            id: 0,
            faces: vec![nurbs_face(0)],
        }],
        placement: None,
        tolerance: None,
        kernel_record: None,
    };
    let (min, max) = crate::solid_tolerance::brep_bounds(&brep).expect("bounds");
    // The control net's own extent: u in [0, 2], v in [0, 2], z in [0, 1].
    assert!(
        min.x.abs() < 1e-12 && (max.x - 2.0).abs() < 1e-12,
        "{min:?} {max:?}"
    );
    assert!(
        min.y.abs() < 1e-12 && (max.y - 2.0).abs() < 1e-12,
        "{min:?} {max:?}"
    );
    assert!(
        min.z.abs() < 1e-12 && (max.z - 1.0).abs() < 1e-12,
        "{min:?} {max:?}"
    );

    // Evaluate the exact surface (a Bézier patch: degree (2, 1) with the knots
    // above) at a grid and check every point is inside the box.
    let net = nurbs_hull_net();
    let bernstein2 = |t: f64| [(1.0 - t) * (1.0 - t), 2.0 * t * (1.0 - t), t * t];
    let bernstein1 = |s: f64| [1.0 - s, s];
    let mut saw_bulge = false;
    for i in 0..=10 {
        for j in 0..=10 {
            let u = i as f64 / 10.0;
            let v = j as f64 / 10.0;
            let bu = bernstein2(u);
            let bv = bernstein1(v);
            let mut point = p(0.0, 0.0, 0.0);
            for (a, row) in net.iter().enumerate() {
                for (b, coefficient) in row.iter().enumerate() {
                    let basis = bu[a] * bv[b];
                    point.x += basis * coefficient[0];
                    point.y += basis * coefficient[1];
                    point.z += basis * coefficient[2];
                }
            }
            assert!(
                point.x >= min.x - 1e-12 && point.x <= max.x + 1e-12,
                "{point:?}"
            );
            assert!(
                point.y >= min.y - 1e-12 && point.y <= max.y + 1e-12,
                "{point:?}"
            );
            assert!(
                point.z >= min.z - 1e-12 && point.z <= max.z + 1e-12,
                "{point:?}"
            );
            if point.z > 0.25 {
                saw_bulge = true;
            }
        }
    }
    assert!(
        saw_bulge,
        "the sampled surface really leaves the control rows"
    );
    assert!(
        max.z >= 1.0 - 1e-12,
        "the box comes from the control net, which reaches z = 1"
    );
}
