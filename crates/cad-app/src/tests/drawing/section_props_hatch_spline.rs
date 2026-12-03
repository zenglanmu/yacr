//! `SECTIONPROPS`: HATCH- and spline-bounded closed planar profiles.
//!
//! Split out of `section_props.rs` for the code-size gate. Each test here pins
//! the exact path (arc-, ellipse- and spline-bounded boundary regions) of the
//! same read-only section-properties report. The shared fixture helpers stay in
//! `section_props.rs` and are imported below; only the helpers used by these
//! tests alone live in this file.

use super::section_props::{app_with, circle, run, select, summary};
use super::*;
use cad_domain::{
    BoundaryEdge, HatchFill, HatchGeometry, HatchLoop, HatchLoopFlags, HatchPatternType,
    HatchPlane, HatchStyle,
};
use cad_geometry::{clamped_uniform_knots, NurbsCurve};

fn bulged_circle(cx: f64, cy: f64, radius: f64, external: bool) -> HatchLoop {
    let k = radius / 2.0f64.sqrt();
    let mut flags = HatchLoopFlags::POLYLINE;
    if external {
        flags |= HatchLoopFlags::EXTERNAL;
    }
    HatchLoop::new(
        vec![
            [cx - k, cy - k],
            [cx + k, cy - k],
            [cx + k, cy + k],
            [cx - k, cy + k],
        ],
        vec![std::f64::consts::FRAC_PI_8.tan(); 4],
        HatchLoopFlags(flags),
    )
}

#[test]
fn section_props_integrates_an_arc_bounded_hatch_exactly() {
    let (hatch, reasons) = HatchGeometry::from_import(
        vec![bulged_circle(0.0, 0.0, 5.0, true)],
        HatchPlane::default(),
        HatchStyle::Normal,
        HatchFill::Solid,
        Vec::new(),
        None,
        HatchPatternType::Custom,
    );
    assert!(reasons.is_empty(), "{reasons:?}");
    let (mut app, mut session) =
        app_with(vec![ent(10, SemanticGeometry::Hatch(Box::new(hatch)), 10)]);
    select(&mut session, 10);
    let outcome = run(&mut app, &mut session, CommandPayload::None).expect("SECTIONPROPS");
    let summary = summary(&outcome);
    for expected in [
        "area=78.539816",
        "Sx=98.174770",
        "Sy=98.174770",
        "S1=98.174770",
        "S2=98.174770",
        "Zx=166.666667",
        "Zy=166.666667",
        "Z1=166.666667",
        "Z2=166.666667",
    ] {
        assert!(
            summary.message.contains(expected),
            "{expected}\n{}",
            summary.message
        );
    }
    assert!(
        !summary.message.contains("approximate"),
        "a circle made of exact arcs has exact S/Z: {}",
        summary.message
    );
    let exact = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "sectionprops.exact")
        .expect("sectionprops.exact");
    assert!(
        exact.message.contains("arc-bounded hatch"),
        "{}",
        exact.message
    );
}

#[test]
fn section_props_integrates_an_arc_hole_exactly() {
    let square = |min: f64, max: f64, external: bool| {
        let mut flags = HatchLoopFlags::POLYLINE;
        if external {
            flags |= HatchLoopFlags::EXTERNAL;
        }
        HatchLoop::new(
            vec![[min, min], [max, min], [max, max], [min, max]],
            vec![0.0; 4],
            HatchLoopFlags(flags),
        )
    };
    let (hatch, reasons) = HatchGeometry::from_import(
        vec![square(0.0, 10.0, true), bulged_circle(5.0, 5.0, 2.0, false)],
        HatchPlane::default(),
        HatchStyle::Normal,
        HatchFill::Solid,
        Vec::new(),
        None,
        HatchPatternType::Custom,
    );
    assert!(reasons.is_empty(), "{reasons:?}");
    let (mut app, mut session) =
        app_with(vec![ent(10, SemanticGeometry::Hatch(Box::new(hatch)), 10)]);
    select(&mut session, 10);
    let outcome = run(&mut app, &mut session, CommandPayload::None).expect("SECTIONPROPS");
    let summary = summary(&outcome);
    for expected in [
        "area=87.433629",
        "Ix=820.766963",
        "Sx=164.153393",
        "Sy=164.153393",
        "Zx=239.333333",
        "Zy=239.333333",
        "Z1=239.333333",
        "Z2=239.333333",
    ] {
        assert!(
            summary.message.contains(expected),
            "{expected}\n{}",
            summary.message
        );
    }
    assert!(
        !summary.message.contains("approximate"),
        "the square-with-round-hole S/Z is exact: {}",
        summary.message
    );
}

#[test]
fn section_props_unifies_a_conic_and_an_arc_hatch_exactly() {
    let (hatch, reasons) = HatchGeometry::from_import(
        vec![bulged_circle(20.0, 0.0, 5.0, true)],
        HatchPlane::default(),
        HatchStyle::Normal,
        HatchFill::Solid,
        Vec::new(),
        None,
        HatchPatternType::Custom,
    );
    assert!(reasons.is_empty(), "{reasons:?}");
    let (mut app, mut session) = app_with(vec![
        circle(10, 5.0),
        ent(20, SemanticGeometry::Hatch(Box::new(hatch)), 20),
    ]);
    session.selection.replace(vec![
        SelectionRef {
            document: DocumentId(1),
            entity: EntityId(10),
            instance: InstancePath::default(),
            sub_element: None,
        },
        SelectionRef {
            document: DocumentId(1),
            entity: EntityId(20),
            instance: InstancePath::default(),
            sub_element: None,
        },
    ]);
    let outcome = run(&mut app, &mut session, CommandPayload::None).expect("SECTIONPROPS");
    let summary = summary(&outcome);
    for expected in [
        "area=157.079633",
        "centroid=(10.000000, 0.000000)",
        "Sx=196.349541",
        "Sy=1112.647398",
        "Zx=333.333333",
        "Zy=1570.796327",
    ] {
        assert!(
            summary.message.contains(expected),
            "{expected}\n{}",
            summary.message
        );
    }
    assert!(
        !summary.message.contains("approximate"),
        "the mixed conic/arc selection is exact: {}",
        summary.message
    );
    let exact = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "sectionprops.exact")
        .expect("sectionprops.exact");
    assert!(
        exact.message.contains("conic and arc-boundary regions"),
        "{}",
        exact.message
    );
}

fn full_ellipse_loop(center: [f64; 2], major: [f64; 2], ratio: f64, external: bool) -> HatchLoop {
    let major_len = major[0].hypot(major[1]);
    let u = [major[0] / major_len, major[1] / major_len];
    let minor = [-u[1] * major_len * ratio, u[0] * major_len * ratio];
    let points: Vec<[f64; 2]> = (0..64)
        .map(|index| {
            let angle = std::f64::consts::TAU * index as f64 / 64.0;
            [
                center[0] + u[0] * major_len * angle.cos() + minor[0] * angle.sin(),
                center[1] + u[1] * major_len * angle.cos() + minor[1] * angle.sin(),
            ]
        })
        .collect();
    let bulges = vec![0.0; points.len()];
    let mut flags = HatchLoopFlags::POLYLINE;
    if external {
        flags |= HatchLoopFlags::EXTERNAL;
    }
    let mut loop_ = HatchLoop::new(points, bulges, HatchLoopFlags(flags));
    loop_.source_edges = Some(vec![BoundaryEdge::EllipticArc {
        center,
        major_axis: major,
        ratio,
        start_angle: 0.0,
        end_angle: std::f64::consts::TAU,
        ccw: true,
    }]);
    loop_
}

fn full_ellipse_hatch(center: [f64; 2], major: [f64; 2], ratio: f64) -> HatchGeometry {
    let (hatch, reasons) = HatchGeometry::from_import(
        vec![full_ellipse_loop(center, major, ratio, true)],
        HatchPlane::default(),
        HatchStyle::Normal,
        HatchFill::Solid,
        Vec::new(),
        None,
        HatchPatternType::Custom,
    );
    assert!(reasons.is_empty(), "{reasons:?}");
    hatch
}

#[test]
fn section_props_integrates_a_sampled_ellipse_hatch_exactly() {
    let hatch = full_ellipse_hatch([0.0, 0.0], [5.0, 0.0], 0.4);
    let (mut app, mut session) =
        app_with(vec![ent(10, SemanticGeometry::Hatch(Box::new(hatch)), 10)]);
    select(&mut session, 10);
    let outcome = run(&mut app, &mut session, CommandPayload::None).expect("SECTIONPROPS");
    let summary = summary(&outcome);
    for expected in [
        "area=31.415927",
        "Ix=31.415927",
        "Iy=196.349541",
        "Sx=15.707963",
        "Sy=39.269908",
        "S1=39.269908",
        "S2=15.707963",
        "Zx=26.666667",
        "Zy=66.666667",
        "Z1=66.666667",
        "Z2=26.666667",
    ] {
        assert!(
            summary.message.contains(expected),
            "{expected}\n{}",
            summary.message
        );
    }
    assert!(
        !summary.message.contains("approximate"),
        "a full-ellipse hatch is exact: {}",
        summary.message
    );
    let exact = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "sectionprops.exact")
        .expect("sectionprops.exact");
    assert!(
        exact.message.contains("arc-bounded hatch"),
        "{}",
        exact.message
    );
}

#[test]
fn section_props_integrates_a_sampled_ellipse_hole_exactly() {
    let square = |min: f64, max: f64, external: bool| {
        let mut flags = HatchLoopFlags::POLYLINE;
        if external {
            flags |= HatchLoopFlags::EXTERNAL;
        }
        HatchLoop::new(
            vec![[min, min], [max, min], [max, max], [min, max]],
            vec![0.0; 4],
            HatchLoopFlags(flags),
        )
    };
    let loops = vec![
        square(0.0, 10.0, true),
        full_ellipse_loop([5.0, 5.0], [2.0, 0.0], 0.5, false),
    ];
    let (hatch, reasons) = HatchGeometry::from_import(
        loops,
        HatchPlane::default(),
        HatchStyle::Normal,
        HatchFill::Solid,
        Vec::new(),
        None,
        HatchPatternType::Custom,
    );
    assert!(reasons.is_empty(), "{reasons:?}");
    let (mut app, mut session) =
        app_with(vec![ent(10, SemanticGeometry::Hatch(Box::new(hatch)), 10)]);
    select(&mut session, 10);
    let outcome = run(&mut app, &mut session, CommandPayload::None).expect("SECTIONPROPS");
    let summary = summary(&outcome);
    for expected in [
        "area=93.716815",
        "centroid=(5.000000, 5.000000)",
        "Ix=831.762537",
        "Iy=827.050148",
        "Sx=166.352507",
        "Sy=165.410030",
        "Zx=247.333333",
        "Zy=244.666667",
    ] {
        assert!(
            summary.message.contains(expected),
            "{expected}\n{}",
            summary.message
        );
    }
    assert!(
        !summary.message.contains("approximate"),
        "a square with a sampled ellipse hole is exact: {}",
        summary.message
    );
}

fn half_ellipse_hatch() -> HatchGeometry {
    let mut points: Vec<[f64; 2]> = (0..=32)
        .map(|index| {
            let angle = std::f64::consts::PI * index as f64 / 32.0;
            [5.0 * angle.cos(), 2.0 * angle.sin()]
        })
        .collect();
    // The diameter closes the loop from (-5, 0) back to (5, 0).
    let bulges = vec![0.0; points.len()];
    let mut loop_ = HatchLoop::new(
        std::mem::take(&mut points),
        bulges,
        HatchLoopFlags(HatchLoopFlags::EXTERNAL | HatchLoopFlags::POLYLINE),
    );
    loop_.source_edges = Some(vec![
        BoundaryEdge::EllipticArc {
            center: [0.0, 0.0],
            major_axis: [5.0, 0.0],
            ratio: 0.4,
            start_angle: 0.0,
            end_angle: std::f64::consts::PI,
            ccw: true,
        },
        BoundaryEdge::Line {
            start: [-5.0, 0.0],
            end: [5.0, 0.0],
        },
    ]);
    let (hatch, reasons) = HatchGeometry::from_import(
        vec![loop_],
        HatchPlane::default(),
        HatchStyle::Normal,
        HatchFill::Solid,
        Vec::new(),
        None,
        HatchPatternType::Custom,
    );
    assert!(reasons.is_empty(), "{reasons:?}");
    hatch
}

#[test]
fn section_props_integrates_a_partial_ellipse_hatch_exactly() {
    let hatch = half_ellipse_hatch();
    let (mut app, mut session) =
        app_with(vec![ent(10, SemanticGeometry::Hatch(Box::new(hatch)), 10)]);
    select(&mut session, 10);
    let outcome = run(&mut app, &mut session, CommandPayload::None).expect("SECTIONPROPS");
    let summary = summary(&outcome);
    for expected in [
        "area=15.707963",
        "centroid=(0.000000, 0.848826)",
        "Ix=4.390278",
        "Iy=98.174770",
        "Sx=3.813741",
        "Sy=19.634954",
        "S1=19.634954",
        "S2=3.813741",
        "Zx=7.079624",
        "Zy=33.333333",
        "Z1=33.333333",
        "Z2=7.079624",
    ] {
        assert!(
            summary.message.contains(expected),
            "{expected}\n{}",
            summary.message
        );
    }
    assert!(
        !summary.message.contains("approximate"),
        "a partial-ellipse hatch is exact: {}",
        summary.message
    );
    let exact = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "sectionprops.exact")
        .expect("sectionprops.exact");
    assert!(
        exact.message.contains("arc-bounded hatch"),
        "{}",
        exact.message
    );
}

fn mixed_arc_hatch() -> HatchGeometry {
    let mut points: Vec<[f64; 2]> = (0..=32)
        .map(|index| {
            let angle = std::f64::consts::PI * index as f64 / 32.0;
            [5.0 * angle.cos(), 2.0 * angle.sin()]
        })
        .collect();
    // Lower semicircle from (-5, 0) back to (5, 0); skip the shared endpoint.
    for index in 1..32 {
        let angle = std::f64::consts::PI + std::f64::consts::PI * index as f64 / 32.0;
        points.push([5.0 * angle.cos(), 5.0 * angle.sin()]);
    }
    let bulges = vec![0.0; points.len()];
    let mut loop_ = HatchLoop::new(
        points,
        bulges,
        HatchLoopFlags(HatchLoopFlags::EXTERNAL | HatchLoopFlags::POLYLINE),
    );
    loop_.source_edges = Some(vec![
        BoundaryEdge::EllipticArc {
            center: [0.0, 0.0],
            major_axis: [5.0, 0.0],
            ratio: 0.4,
            start_angle: 0.0,
            end_angle: std::f64::consts::PI,
            ccw: true,
        },
        BoundaryEdge::CircularArc {
            center: [0.0, 0.0],
            radius: 5.0,
            start_angle: std::f64::consts::PI,
            end_angle: std::f64::consts::TAU,
            ccw: true,
        },
    ]);
    let (hatch, reasons) = HatchGeometry::from_import(
        vec![loop_],
        HatchPlane::default(),
        HatchStyle::Normal,
        HatchFill::Solid,
        Vec::new(),
        None,
        HatchPatternType::Custom,
    );
    assert!(reasons.is_empty(), "{reasons:?}");
    hatch
}

#[test]
fn section_props_integrates_a_mixed_circular_elliptical_hatch_exactly() {
    let hatch = mixed_arc_hatch();
    let (mut app, mut session) =
        app_with(vec![ent(10, SemanticGeometry::Hatch(Box::new(hatch)), 10)]);
    select(&mut session, 10);
    let outcome = run(&mut app, &mut session, CommandPayload::None).expect("SECTIONPROPS");
    let summary = summary(&outcome);
    for expected in [
        "area=54.977871",
        "centroid=(-0.000000, -1.273240)",
        "Ix=172.018121",
        "Iy=343.611696",
        "Sx=46.157547",
        "Sy=68.722339",
        "Zx=82.721720",
        "Zy=116.666667",
    ] {
        assert!(
            summary.message.contains(expected),
            "{expected}\n{}",
            summary.message
        );
    }
    assert!(
        !summary.message.contains("approximate"),
        "a mixed circular/elliptical hatch is exact: {}",
        summary.message
    );
    let exact = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "sectionprops.exact")
        .expect("sectionprops.exact");
    assert!(
        exact.message.contains("arc-bounded hatch"),
        "{}",
        exact.message
    );
}

fn closed_cubic_spline(id: u128) -> (DbEntity, DbEntity) {
    let mut control_points = Vec::new();
    for index in 0..8 {
        let angle = std::f64::consts::TAU * index as f64 / 8.0;
        control_points.push(p3(5.0 * angle.cos(), 5.0 * angle.sin(), 0.0));
    }
    control_points.push(control_points[0]);
    let knots = clamped_uniform_knots(control_points.len(), 3);
    let weights = vec![1.0; control_points.len()];
    let spline = ent(
        id,
        SemanticGeometry::Spline {
            degree: 3,
            knots: knots.clone(),
            control_points: control_points.clone(),
            weights: weights.clone(),
            closed: true,
        },
        id as i64,
    );
    let curve = NurbsCurve::new(3, control_points, knots, weights).expect("spline");
    let (start, end) = curve.domain();
    let points: Vec<Point3> = (0..4096)
        .map(|index| {
            let t = start + (end - start) * index as f64 / 4096.0;
            curve.evaluate(t)
        })
        .collect();
    let sampled = ent(
        id + 1,
        SemanticGeometry::Polyline {
            points,
            bulges: vec![0.0; 4096],
            closed: true,
            width: 0.0,
        },
        (id + 1) as i64,
    );
    (spline, sampled)
}

fn summary_value(summary: &Diagnostic, key: &str) -> f64 {
    let needle = format!("{key}=");
    let start = summary
        .message
        .find(&needle)
        .unwrap_or_else(|| panic!("missing {key}\n{}", summary.message))
        + needle.len();
    let rest = &summary.message[start..];
    let end = rest.find([' ', '\n']).unwrap_or(rest.len());
    rest[..end].parse().expect("numeric summary value")
}

#[test]
fn section_props_integrates_a_closed_spline_exactly() {
    let (spline_entity, sampled_entity) = closed_cubic_spline(10);
    let (mut spline_app, mut spline_session) = app_with(vec![spline_entity]);
    select(&mut spline_session, 10);
    let spline_outcome =
        run(&mut spline_app, &mut spline_session, CommandPayload::None).expect("SECTIONPROPS");
    let spline_summary = summary(&spline_outcome);
    assert!(
        !spline_summary.message.contains("approximate"),
        "the closed spline S/Z is exact: {}",
        spline_summary.message
    );
    let exact = spline_outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "sectionprops.exact")
        .expect("sectionprops.exact");
    assert!(
        exact.message.contains("spline boundary regions"),
        "{}",
        exact.message
    );

    let (mut sampled_app, mut sampled_session) = app_with(vec![sampled_entity]);
    select(&mut sampled_session, 11);
    let sampled_outcome =
        run(&mut sampled_app, &mut sampled_session, CommandPayload::None).expect("SECTIONPROPS");
    let sampled_summary = summary(&sampled_outcome);
    for key in ["area", "Ix", "Iy", "Sx", "Sy", "Zx", "Zy"] {
        let exact_value = summary_value(spline_summary, key);
        let sampled_value = summary_value(sampled_summary, key);
        let scale = exact_value.abs().max(1.0);
        assert!(
            (exact_value - sampled_value).abs() / scale < 2e-3,
            "{key}: exact {exact_value} vs 4096-gon {sampled_value}"
        );
    }
}

fn rational_circle_spline(id: u128) -> DbEntity {
    let r = 5.0;
    let control_points = vec![
        p3(r, 0.0, 0.0),
        p3(r, r, 0.0),
        p3(0.0, r, 0.0),
        p3(-r, r, 0.0),
        p3(-r, 0.0, 0.0),
        p3(-r, -r, 0.0),
        p3(0.0, -r, 0.0),
        p3(r, -r, 0.0),
        p3(r, 0.0, 0.0),
    ];
    let w = std::f64::consts::FRAC_1_SQRT_2;
    let weights = vec![1.0, w, 1.0, w, 1.0, w, 1.0, w, 1.0];
    ent(
        id,
        SemanticGeometry::Spline {
            degree: 2,
            knots: vec![0.0, 0.0, 0.0, 1.0, 1.0, 2.0, 2.0, 3.0, 3.0, 4.0, 4.0, 4.0],
            control_points,
            weights,
            closed: true,
        },
        id as i64,
    )
}

#[test]
fn section_props_integrates_a_rational_circle_spline_exactly() {
    let (mut app, mut session) = app_with(vec![rational_circle_spline(10)]);
    select(&mut session, 10);
    let outcome = run(&mut app, &mut session, CommandPayload::None).expect("SECTIONPROPS");
    let summary = summary(&outcome);
    for expected in [
        "area=78.539816",
        "Ix=490.873852",
        "Iy=490.873852",
        "Sx=98.174770",
        "Sy=98.174770",
        "S1=98.174770",
        "S2=98.174770",
        "Zx=166.666667",
        "Zy=166.666667",
        "Z1=166.666667",
        "Z2=166.666667",
    ] {
        assert!(
            summary.message.contains(expected),
            "{expected}\n{}",
            summary.message
        );
    }
    assert!(
        !summary.message.contains("approximate"),
        "a rational circle spline is exact: {}",
        summary.message
    );
    let exact = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "sectionprops.exact")
        .expect("sectionprops.exact");
    assert!(
        exact.message.contains("spline boundary regions"),
        "{}",
        exact.message
    );
}

fn rational_cubic_circle_spline(id: u128) -> DbEntity {
    let r = 5.0;
    let q = std::f64::consts::FRAC_1_SQRT_2;
    // Quadratic quarter circle, then exact rational degree elevation to cubic.
    let h0 = [r, 0.0, 1.0];
    let h1 = [q * r, q * r, q];
    let h2 = [0.0, r, 1.0];
    let e0 = h0;
    let e1 = [
        (h0[0] + 2.0 * h1[0]) / 3.0,
        (h0[1] + 2.0 * h1[1]) / 3.0,
        (h0[2] + 2.0 * h1[2]) / 3.0,
    ];
    let e2 = [
        (2.0 * h1[0] + h2[0]) / 3.0,
        (2.0 * h1[1] + h2[1]) / 3.0,
        (2.0 * h1[2] + h2[2]) / 3.0,
    ];
    let e3 = h2;
    let quarter = [e0, e1, e2, e3].map(|h| [h[0] / h[2], h[1] / h[2]]);
    let quarter_weights = [e0[2], e1[2], e2[2], e3[2]];
    let mut control_points = Vec::new();
    let mut weights = Vec::new();
    for segment in 0..4 {
        let angle = std::f64::consts::FRAC_PI_2 * segment as f64;
        let (sin, cos) = angle.sin_cos();
        for index in 0..4 {
            if segment > 0 && index == 0 {
                continue;
            }
            let [x, y] = quarter[index];
            control_points.push(p3(cos * x - sin * y, sin * x + cos * y, 0.0));
            weights.push(quarter_weights[index]);
        }
    }
    ent(
        id,
        SemanticGeometry::Spline {
            degree: 3,
            knots: vec![
                0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 2.0, 2.0, 2.0, 3.0, 3.0, 3.0, 4.0, 4.0, 4.0, 4.0,
            ],
            control_points,
            weights,
            closed: true,
        },
        id as i64,
    )
}

#[test]
fn section_props_integrates_a_rational_cubic_circle_spline_exactly() {
    let (mut app, mut session) = app_with(vec![rational_cubic_circle_spline(10)]);
    select(&mut session, 10);
    let outcome = run(&mut app, &mut session, CommandPayload::None).expect("SECTIONPROPS");
    let summary = summary(&outcome);
    for expected in [
        "area=78.539816",
        "Ix=490.873852",
        "Iy=490.873852",
        "Sx=98.174770",
        "Sy=98.174770",
        "S1=98.174770",
        "S2=98.174770",
        "Zx=166.666667",
        "Zy=166.666667",
        "Z1=166.666667",
        "Z2=166.666667",
    ] {
        assert!(
            summary.message.contains(expected),
            "{expected}\n{}",
            summary.message
        );
    }
    assert!(
        !summary.message.contains("approximate"),
        "a rational cubic circle spline is exact: {}",
        summary.message
    );
    let exact = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "sectionprops.exact")
        .expect("sectionprops.exact");
    assert!(
        exact.message.contains("spline boundary regions"),
        "{}",
        exact.message
    );
}
