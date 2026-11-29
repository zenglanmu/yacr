#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn p(x: f64, y: f64) -> Point3 {
    Point3 { x, y, z: 0.0 }
}
#[test]
pub(crate) fn line_bounds_are_exact() {
    let g = SemanticGeometry::Line {
        start: p(1.0, 2.0),
        end: p(5.0, -3.0),
    };
    let b = DefaultGeometryEngine.bounds(&g).unwrap();
    assert_eq!(b.min, p(1.0, -3.0));
    assert_eq!(b.max, p(5.0, 2.0));
}
#[test]
pub(crate) fn circle_tessellation_respects_tolerance() {
    let g = SemanticGeometry::Circle {
        center: p(0.0, 0.0),
        normal: Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
        radius: 100.0,
    };
    let coarse = tessellate_geometry(
        &g,
        TessellationParams {
            tolerance: 1.0,
            max_segments: 4096,
            min_segments: 8,
        },
    );
    let fine = tessellate_geometry(
        &g,
        TessellationParams {
            tolerance: 0.01,
            max_segments: 4096,
            min_segments: 8,
        },
    );
    assert!(fine.len() > coarse.len());
    // All points lie on the circle.
    for q in &fine {
        assert!((length(*q) - 100.0).abs() < 1e-6);
    }
}
#[test]
pub(crate) fn bulge_semicircle_hits_lower_apex_for_ccw() {
    let pts = vec![p(0.0, 0.0), p(2.0, 0.0)];
    let out = polyline_with_bulges(&pts, &[1.0, 0.0], false, TessellationParams::default());
    let apex = out.iter().find(|q| (q.x - 1.0).abs() < 1e-6).unwrap();
    assert!((apex.y + 1.0).abs() < 1e-6, "apex y = {}", apex.y);
}
#[test]
pub(crate) fn transform_round_trips_translation() {
    let mut m = [[0.0f64; 4]; 4];
    m[0][0] = 1.0;
    m[1][1] = 1.0;
    m[2][2] = 1.0;
    m[3][3] = 1.0;
    m[0][3] = 10.0;
    m[1][3] = 20.0;
    let t = Transform3 { matrix: m };
    let g = SemanticGeometry::Point(p(1.0, 1.0));
    let out = DefaultGeometryEngine.transform(&g, &t).unwrap();
    assert_eq!(out, SemanticGeometry::Point(p(11.0, 21.0)));
}
#[test]
pub(crate) fn ray_hits_work_plane() {
    let plane = WorkPlane {
        origin: p(0.0, 0.0),
        u: Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
        v: Point3 {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        },
    };
    let ray = Ray3 {
        origin: Point3 {
            x: 0.0,
            y: 0.0,
            z: 5.0,
        },
        direction: Point3 {
            x: 0.0,
            y: 0.0,
            z: -1.0,
        },
    };
    let hit = DefaultGeometryEngine
        .ray_plane(&ray, &plane, &TolerancePolicy::default())
        .unwrap();
    assert!(hit.is_some());
    assert!(distance(hit.unwrap(), p(0.0, 0.0)) < 1e-9);
}
#[test]
pub(crate) fn local_intersection_finds_crossing_lines() {
    let a = SemanticGeometry::Line {
        start: p(-1.0, 0.0),
        end: p(1.0, 0.0),
    };
    let b = SemanticGeometry::Line {
        start: p(0.0, -1.0),
        end: p(0.0, 1.0),
    };
    let hits = DefaultGeometryEngine
        .intersect_local(&a, &b, &TolerancePolicy::default())
        .unwrap();
    assert_eq!(hits.len(), 1);
    assert!(distance(hits[0], p(0.0, 0.0)) < 1e-9);
}
#[test]
pub(crate) fn infinite_line_intersection_distinguishes_point_parallel_and_collinear() {
    let tol = 1e-9;
    // Two crossing lines meet at exactly one point.
    match infinite_line_intersection(p(-1.0, 0.0), p(1.0, 0.0), p(0.0, -1.0), p(0.0, 1.0), tol) {
        LineIntersection::Point(c) => {
            assert!(c.x.abs() < 1e-9 && c.y.abs() < 1e-9, "{c:?}");
        }
        other => panic!("crossing lines must report a point, got {other:?}"),
    }
    // Parallel, distinct lines: no intersection (never a fabricated corner).
    assert_eq!(
        infinite_line_intersection(p(0.0, 0.0), p(1.0, 0.0), p(0.0, 1.0), p(1.0, 1.0), tol),
        LineIntersection::Parallel
    );
    // Collinear lines share infinitely many points: distinct from Parallel.
    assert_eq!(
        infinite_line_intersection(p(0.0, 0.0), p(1.0, 0.0), p(2.0, 0.0), p(3.0, 0.0), tol),
        LineIntersection::Collinear
    );
    // The extension case FILLET/CHAMFER need: the segments do not touch, but the
    // infinite lines cross at (2, 0).
    match infinite_line_intersection(p(0.0, 0.0), p(1.0, 0.0), p(2.0, 3.0), p(2.0, 1.0), tol) {
        LineIntersection::Point(c) => {
            assert!((c.x - 2.0).abs() < 1e-9, "corner x = {}", c.x);
            assert!(c.y.abs() < 1e-9, "corner y = {}", c.y);
        }
        other => panic!("the lines cross beyond the segments, got {other:?}"),
    }
    // A degenerate (zero-length) line has no direction: reported as Parallel.
    assert_eq!(
        infinite_line_intersection(p(1.0, 1.0), p(1.0, 1.0), p(0.0, 0.0), p(1.0, 0.0), tol),
        LineIntersection::Parallel
    );
}
#[test]
pub(crate) fn bulge_arc_geometry_recovers_a_semicircle_and_has_no_zero_bulge_arc() {
    // bulge = 1 ⇒ tan(θ/4) = 1 ⇒ θ = π: a unit-radius semicircle over a 2-unit
    // chord. The recovered arc must pass through the two chord endpoints.
    let normal = Point3 {
        x: 0.0,
        y: 0.0,
        z: 1.0,
    };
    let arc = bulge_arc_geometry(p(0.0, 0.0), p(2.0, 0.0), 1.0, normal)
        .expect("a nonzero bulge is an arc");
    match arc {
        SemanticGeometry::Arc {
            center,
            radius,
            start,
            sweep,
            ..
        } => {
            assert!((radius - 1.0).abs() < 1e-9, "radius = {radius}");
            assert!(
                (sweep.abs() - std::f64::consts::PI).abs() < 1e-9,
                "sweep = {sweep}"
            );
            let at = |angle: f64| Point3 {
                x: center.x + radius * angle.cos(),
                y: center.y + radius * angle.sin(),
                z: center.z,
            };
            let first = at(start);
            let last = at(start + sweep);
            assert!(
                distance(first, p(0.0, 0.0)) < 1e-9 && distance(last, p(2.0, 0.0)) < 1e-9,
                "the arc must span the chord: {first:?} .. {last:?}"
            );
        }
        other => panic!("expected an Arc, got {other:?}"),
    }
    // A zero bulge is a straight segment: no arc to recover.
    assert!(bulge_arc_geometry(p(0.0, 0.0), p(2.0, 0.0), 0.0, normal).is_none());
}
#[test]
pub(crate) fn arc_sweep_to_bulge_round_trips_through_bulge_arc_geometry() {
    let normal = Point3 {
        x: 0.0,
        y: 0.0,
        z: 1.0,
    };
    let a = p(0.0, 0.0);
    let b = p(1.0, 0.0);
    for sweep in [
        std::f64::consts::FRAC_PI_2,
        std::f64::consts::PI,
        -std::f64::consts::FRAC_PI_2,
        -1.5,
        0.013,
    ] {
        let bulge = arc_sweep_to_bulge(sweep).expect("a sweep inside (-2π, 2π) has a bulge");
        assert!(bulge.is_finite(), "sweep {sweep} gave bulge {bulge}");
        let arc = bulge_arc_geometry(a, b, bulge, normal).expect("a nonzero sweep is an arc");
        let SemanticGeometry::Arc {
            normal: arc_normal,
            start,
            sweep: recovered,
            ..
        } = arc
        else {
            panic!("expected an Arc for sweep {sweep}, got {arc:?}");
        };
        assert!(
            (recovered - sweep).abs() <= 1e-12,
            "sweep {sweep} round-tripped to {recovered} via bulge {bulge}"
        );
        // The arc keeps the caller's plane normal; the sweep carries the sign.
        assert!(
            (arc_normal.z - 1.0).abs() <= 1e-12,
            "arc normal z = {} for sweep {sweep}",
            arc_normal.z
        );
        // Sample the traversal: its directed plane normal follows the sweep sign.
        let radial = |angle: f64| Point3 {
            x: angle.cos(),
            y: angle.sin(),
            z: 0.0,
        };
        let step = sweep.signum() * 1e-3;
        let turn = cross(radial(start), radial(start + step));
        assert!(
            turn.z.signum() == sweep.signum(),
            "sweep {sweep} turns the wrong way (turn.z = {})",
            turn.z
        );
    }
}
#[test]
pub(crate) fn arc_sweep_to_bulge_treats_zero_as_a_straight_segment() {
    assert_eq!(arc_sweep_to_bulge(0.0), Some(0.0));
    assert_eq!(arc_sweep_to_bulge(-0.0), Some(0.0));
}
#[test]
pub(crate) fn arc_sweep_to_bulge_refuses_a_full_turn_and_non_finite_sweeps() {
    let tau = std::f64::consts::TAU;
    for sweep in [
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        tau,
        -tau,
        tau + 1e-9,
        -tau - 1e-9,
        10.0,
        -10.0,
    ] {
        assert!(
            arc_sweep_to_bulge(sweep).is_none(),
            "sweep {sweep} must not be one bulge segment"
        );
    }
}
#[test]
pub(crate) fn arc_sweep_to_bulge_stays_finite_just_under_a_full_turn() {
    let tau = std::f64::consts::TAU;
    for sweep in [tau - 1e-9, tau - 1e-12, -tau + 1e-9, -tau + 1e-12] {
        let bulge = arc_sweep_to_bulge(sweep).expect("just under a full turn is one segment");
        assert!(bulge.is_finite(), "sweep {sweep} gave bulge {bulge}");
        assert!(
            bulge.abs() > 1.0,
            "a near-full turn has |bulge| >> 1: {bulge}"
        );
    }
}
pub(crate) fn sample_image() -> SemanticGeometry {
    SemanticGeometry::Image {
        origin: p(1.0, 2.0),
        u: Point3 {
            x: 0.5,
            y: 0.0,
            z: 0.0,
        },
        v: Point3 {
            x: 0.0,
            y: 0.25,
            z: 0.0,
        },
        pixels: [640.0, 480.0],
        file: Some("logo.png".to_string()),
        clip: None,
        visible: true,
        adjust: ImageAdjust::default(),
    }
}
#[test]
pub(crate) fn image_and_mask_are_finite_with_finite_placement() {
    assert!(geometry_is_finite(&sample_image()));
    assert!(geometry_is_finite(&SemanticGeometry::Mask {
        boundary: vec![p(0.0, 0.0), p(1.0, 0.0), p(1.0, 1.0)],
        inverted: false,
    }));
    let poisoned = SemanticGeometry::Image {
        origin: p(f64::NAN, 0.0),
        u: Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
        v: Point3 {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        },
        pixels: [10.0, 10.0],
        file: None,
        clip: None,
        visible: true,
        adjust: ImageAdjust::default(),
    };
    assert!(!geometry_is_finite(&poisoned));
}
#[test]
pub(crate) fn transform_moves_image_origin_but_not_pixels() {
    let mut m = [[0.0f64; 4]; 4];
    m[0][0] = 2.0;
    m[1][1] = 2.0;
    m[2][2] = 2.0;
    m[3][3] = 1.0;
    m[0][3] = 10.0;
    m[1][3] = 20.0;
    let t = Transform3 { matrix: m };
    let out = DefaultGeometryEngine
        .transform(&sample_image(), &t)
        .unwrap();
    match out {
        SemanticGeometry::Image {
            origin,
            u,
            v,
            pixels,
            ..
        } => {
            assert_eq!(origin, p(12.0, 24.0));
            assert_eq!(u, p(1.0, 0.0));
            assert_eq!(v, p(0.0, 0.5));
            assert_eq!(pixels, [640.0, 480.0]);
        }
        other => panic!("expected Image, got {other:?}"),
    }
}
#[test]
pub(crate) fn mask_tessellates_to_a_closed_boundary() {
    let mask = SemanticGeometry::Mask {
        boundary: vec![p(0.0, 0.0), p(1.0, 0.0), p(1.0, 1.0)],
        inverted: false,
    };
    let out = tessellate_geometry(&mask, TessellationParams::default());
    assert_eq!(out.len(), 4);
    assert_eq!(out.first(), out.last());
}
