//! `HOLE FACE` exact area and area centroid for `Line`/`Circle`/`Arc` boundary
//! loops (closed-form Green-theorem integrals).
//!
//! The helper contracts pin the exact loop integrals against analytic values
//! and show where they differ from the 64-chord sampled polygon; the
//! end-to-end contracts pin the cutter `Transform` translation (the hole
//! centre) for a circular inner loop, a pure semicircle, a full circle and a
//! line+arc slot. Ring topology (simplicity, nesting and outer/inner
//! classification) is exact on the true curves for `Line`/`Circle`/`Arc` loops
//! since r128/r129; the hole centre's material membership is exact for
//! `Line`/`Circle`/`Arc` loops (`hole_face_inside.rs`) and the hole-circle fit
//! measures the exact curve distance (`hole_face_fit.rs`), so the fit-only
//! cases live there.

use super::*;
use cad_domain::{BrepCurve, BrepLoop, BrepPlacement, Point3};

use super::extrude_profile::{exact_target, refusal_text};
use super::hole::{run_hole, select, stored_shell_id, BODY};
use super::hole_face::{
    face_fixture, face_hole, face_of, top_face_mut, transform_of, with_exact, SHIFTED_SHELL,
};
use super::solids::{p, plane_face};

const PI: f64 = std::f64::consts::PI;

/// A CCW square cycle at `z = 1` (the outward top normal is +Z).
fn square_cycle(x: f64, y: f64, size: f64) -> Vec<Point3> {
    vec![
        p(x, y, 1.0),
        p(x + size, y, 1.0),
        p(x + size, y + size, 1.0),
        p(x, y + size, 1.0),
    ]
}

/// The line-only loop around `cycle`.
fn line_loop(cycle: &[Point3]) -> BrepLoop {
    plane_face(0, cycle).loops[0].clone()
}

/// A full-circle loop about `normal` at `center`.
fn circle_loop_axis(center: Point3, radius: f64, normal: Point3) -> BrepLoop {
    BrepLoop {
        edges: vec![BrepCurve::Circle {
            center,
            normal,
            u_dir: p(1.0, 0.0, 0.0),
            radius,
        }],
    }
}

/// A full-circle loop in the top-face plane.
fn circle_loop(center: Point3, radius: f64) -> BrepLoop {
    circle_loop_axis(center, radius, p(0.0, 0.0, 1.0))
}

/// Line (0,0)-(10,0) then the CCW upper semicircle from (10,0) to (0,0).
fn upper_semicircle_loop() -> BrepLoop {
    BrepLoop {
        edges: vec![
            BrepCurve::Line {
                start: p(0.0, 0.0, 1.0),
                end: p(10.0, 0.0, 1.0),
            },
            BrepCurve::Arc {
                center: p(5.0, 0.0, 1.0),
                normal: p(0.0, 0.0, 1.0),
                u_dir: p(1.0, 0.0, 0.0),
                radius: 5.0,
                start: p(10.0, 0.0, 1.0),
                end: p(0.0, 0.0, 1.0),
            },
        ],
    }
}

/// The same upper semicircle point set traversed clockwise: the line runs the
/// other way and the arc normal is `-Z`.
fn reversed_upper_semicircle_loop() -> BrepLoop {
    BrepLoop {
        edges: vec![
            BrepCurve::Line {
                start: p(10.0, 0.0, 1.0),
                end: p(0.0, 0.0, 1.0),
            },
            BrepCurve::Arc {
                center: p(5.0, 0.0, 1.0),
                normal: p(0.0, 0.0, -1.0),
                u_dir: p(1.0, 0.0, 0.0),
                radius: 5.0,
                start: p(0.0, 0.0, 1.0),
                end: p(10.0, 0.0, 1.0),
            },
        ],
    }
}

/// The lower semicircle (mirror of `upper_semicircle_loop` in y).
fn lower_semicircle_loop() -> BrepLoop {
    BrepLoop {
        edges: vec![
            BrepCurve::Line {
                start: p(0.0, 0.0, 1.0),
                end: p(10.0, 0.0, 1.0),
            },
            BrepCurve::Arc {
                center: p(5.0, 0.0, 1.0),
                normal: p(0.0, 0.0, -1.0),
                u_dir: p(1.0, 0.0, 0.0),
                radius: 5.0,
                start: p(10.0, 0.0, 1.0),
                end: p(0.0, 0.0, 1.0),
            },
        ],
    }
}

/// A 20x10 slot: bottom line, right half arc (center (20,5)), top line, left
/// half arc (center (0,5)).
fn slot_loop() -> BrepLoop {
    BrepLoop {
        edges: vec![
            BrepCurve::Line {
                start: p(0.0, 0.0, 1.0),
                end: p(20.0, 0.0, 1.0),
            },
            BrepCurve::Arc {
                center: p(20.0, 5.0, 1.0),
                normal: p(0.0, 0.0, 1.0),
                u_dir: p(1.0, 0.0, 0.0),
                radius: 5.0,
                start: p(20.0, 0.0, 1.0),
                end: p(20.0, 10.0, 1.0),
            },
            BrepCurve::Line {
                start: p(20.0, 10.0, 1.0),
                end: p(0.0, 10.0, 1.0),
            },
            BrepCurve::Arc {
                center: p(0.0, 5.0, 1.0),
                normal: p(0.0, 0.0, 1.0),
                u_dir: p(1.0, 0.0, 0.0),
                radius: 5.0,
                start: p(0.0, 10.0, 1.0),
                end: p(0.0, 0.0, 1.0),
            },
        ],
    }
}

/// Replace the unit box's top-face loops while keeping its plane surface.
fn face_with_loops(loops: Vec<BrepLoop>) -> DbEntity {
    let (entity, _) = with_exact(exact_target(BODY), move |brep| {
        let face = top_face_mut(brep);
        face.reversed = false;
        face.loops = loops;
    });
    entity
}

/// The exact loop area/centroid helper called in the unit top-face frame
/// (`z = 1`, identity placement, `u = +X`, `v = +Y`, outward normal `+Z`).
fn loop_stats(loop_: &BrepLoop, sampled: &[[f64; 2]]) -> (f64, [f64; 2]) {
    crate::app_hole::face_region::face_area::loop_area_centroid(
        loop_,
        BrepPlacement::identity(),
        p(0.0, 0.0, 1.0),
        p(1.0, 0.0, 0.0),
        p(0.0, 1.0, 0.0),
        p(0.0, 0.0, 1.0),
        sampled,
    )
    .expect("the loop encloses a finite area")
}

/// Independent shoelace reference for the sampled 2D polygon.
fn polygon_stats(points: &[[f64; 2]]) -> (f64, [f64; 2]) {
    let count = points.len();
    let mut twice_area = 0.0;
    let mut weighted_x = 0.0;
    let mut weighted_y = 0.0;
    for index in 0..count {
        let a = points[index];
        let b = points[(index + 1) % count];
        let cross = a[0] * b[1] - b[0] * a[1];
        twice_area += cross;
        weighted_x += (a[0] + b[0]) * cross;
        weighted_y += (a[1] + b[1]) * cross;
    }
    let area = 0.5 * twice_area;
    let factor = 1.0 / (6.0 * area);
    (area.abs(), [weighted_x * factor, weighted_y * factor])
}

fn assert_point_close(actual: Point3, expected: [f64; 3], label: &str) {
    let got = [actual.x, actual.y, actual.z];
    for (index, axis) in ["x", "y", "z"].iter().enumerate() {
        assert!(
            (got[index] - expected[index]).abs() < 1e-6,
            "{label}: {axis} expected {}, got {} (point {actual:?})",
            expected[index],
            got[index]
        );
    }
}

/// Run one successful `HOLE FACE` blind hole on face 0/1, verify one revision,
/// the three kernel calls and the undo, and return the cutter origin (the hole
/// centre on the top face).
fn applied_face_hole_center(entity: DbEntity, diameter: f64, label: &str) -> Point3 {
    let (mut app, mut session, calls) = face_fixture(vec![entity]);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    let before = revision(&app);
    let outcome = run_hole(&mut app, &mut session, face_hole(diameter, Some(0.5)))
        .unwrap_or_else(|error| panic!("{label}: {error:?}"));
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "hole.applied"),
        "{label}: the hole is applied"
    );
    assert_eq!(revision(&app).0, before.0 + 1, "{label}: one revision");
    assert_eq!(
        stored_shell_id(&app),
        SHIFTED_SHELL,
        "{label}: the subtract result was stored"
    );
    let recorded = calls.lock().unwrap().clone();
    assert_eq!(recorded.len(), 3, "{label}: extrude, transform, subtract");
    let transform = transform_of(&recorded[1]);
    let center = transform.apply_point(p(0.0, 0.0, 0.0));
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap_or_else(|error| panic!("{label}: UNDO {error:?}"));
    assert_eq!(
        stored_shell_id(&app),
        0,
        "{label}: one undo restores the exact pre-hole body"
    );
    center
}

#[test]
fn loop_area_centroid_matches_shoelace_for_line_only_loops() {
    let square = [
        p(0.0, 0.0, 1.0),
        p(40.0, 0.0, 1.0),
        p(40.0, 40.0, 1.0),
        p(0.0, 40.0, 1.0),
    ];
    let (area, centroid) = loop_stats(&line_loop(&square), &[]);
    let sampled = [[0.0, 0.0], [40.0, 0.0], [40.0, 40.0], [0.0, 40.0]];
    let (sample_area, sample_centroid) = polygon_stats(&sampled);
    assert!((area - 1600.0).abs() < 1e-9, "square area {area}");
    assert!((centroid[0] - 20.0).abs() < 1e-9 && (centroid[1] - 20.0).abs() < 1e-9);
    assert!((area - sample_area).abs() < 1e-9);
    assert!((centroid[0] - sample_centroid[0]).abs() < 1e-9);
    assert!((centroid[1] - sample_centroid[1]).abs() < 1e-9);

    let rectangle = [
        p(0.0, 0.0, 1.0),
        p(4.0, 0.0, 1.0),
        p(4.0, 2.0, 1.0),
        p(0.0, 2.0, 1.0),
    ];
    let (area, centroid) = loop_stats(&line_loop(&rectangle), &[]);
    assert!((area - 8.0).abs() < 1e-9, "rectangle area {area}");
    assert!((centroid[0] - 2.0).abs() < 1e-9 && (centroid[1] - 1.0).abs() < 1e-9);
}

#[test]
fn loop_area_centroid_integrates_full_circles_exactly() {
    let expected_area = 100.0 * PI;
    let (area, centroid) = loop_stats(&circle_loop(p(30.0, 20.0, 1.0), 10.0), &[]);
    assert!((area - expected_area).abs() < 1e-9, "circle area {area}");
    assert!(
        (centroid[0] - 30.0).abs() < 1e-9 && (centroid[1] - 20.0).abs() < 1e-9,
        "circle centroid {centroid:?}"
    );
    // The 64-chord inscribed polygon has area 3200·sin(π/32) ≈ 313.6548491.
    let sampled_area = 0.5 * 64.0 * 10.0 * 10.0 * (PI / 32.0).sin();
    assert!(
        (area - sampled_area).abs() > 1e-3,
        "the exact area {area} must differ from the sampled area {sampled_area}"
    );

    // A reversed curve normal traverses the same point set the other way in
    // the face plane: the absolute area and the centroid do not change.
    let reversed = circle_loop_axis(p(30.0, 20.0, 1.0), 10.0, p(0.0, 0.0, -1.0));
    let (area, centroid) = loop_stats(&reversed, &[]);
    assert!((area - expected_area).abs() < 1e-9);
    assert!((centroid[0] - 30.0).abs() < 1e-9 && (centroid[1] - 20.0).abs() < 1e-9);

    // A reflected placement reverses the placement handedness and maps the
    // centre (8, 20) to (8, -20); the loop still has area 64π.
    let reflected = BrepPlacement {
        matrix: [[1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, 1.0]],
        translation: p(0.0, 0.0, 0.0),
        scale: 1.0,
    };
    let (area, centroid) = crate::app_hole::face_region::face_area::loop_area_centroid(
        &circle_loop(p(8.0, 20.0, 1.0), 8.0),
        reflected,
        p(0.0, 0.0, 1.0),
        p(1.0, 0.0, 0.0),
        p(0.0, 1.0, 0.0),
        p(0.0, 0.0, 1.0),
        &[],
    )
    .expect("the reflected circle has a finite area");
    assert!((area - 64.0 * PI).abs() < 1e-9, "reflected area {area}");
    assert!(
        (centroid[0] - 8.0).abs() < 1e-9 && (centroid[1] + 20.0).abs() < 1e-9,
        "reflected centroid {centroid:?}"
    );
}

#[test]
fn loop_area_centroid_integrates_a_semicircle_and_handles_reversal() {
    let expected_area = 12.5 * PI;
    let expected_y = 20.0 / (3.0 * PI);

    let (area, centroid) = loop_stats(&upper_semicircle_loop(), &[]);
    assert!(
        (area - expected_area).abs() < 1e-9,
        "semicircle area {area}"
    );
    assert!(
        (centroid[0] - 5.0).abs() < 1e-9 && (centroid[1] - expected_y).abs() < 1e-9,
        "semicircle centroid {centroid:?}"
    );

    // Sampled half-64-gon: (0,0), (10,0), then angles k·π/32 for k = 1..31.
    let mut sampled = vec![[0.0, 0.0], [10.0, 0.0]];
    for k in 1..32 {
        let angle = PI * k as f64 / 32.0;
        sampled.push([5.0 + 5.0 * angle.cos(), 5.0 * angle.sin()]);
    }
    let (sampled_area, sampled_centroid) = polygon_stats(&sampled);
    assert!(
        (area - sampled_area).abs() > 1e-3,
        "the exact area {area} must differ from the sampled area {sampled_area}"
    );
    assert!(
        (centroid[1] - sampled_centroid[1]).abs() > 1e-3,
        "the exact centroid y {} must differ from the sampled centroid y {}",
        centroid[1],
        sampled_centroid[1]
    );

    // Reversing the loop direction keeps the same area and centroid.
    let (area, centroid) = loop_stats(&reversed_upper_semicircle_loop(), &[]);
    assert!((area - expected_area).abs() < 1e-9);
    assert!((centroid[0] - 5.0).abs() < 1e-9 && (centroid[1] - expected_y).abs() < 1e-9);

    // The lower semicircle mirrors the centroid in y.
    let (area, centroid) = loop_stats(&lower_semicircle_loop(), &[]);
    assert!((area - expected_area).abs() < 1e-9);
    assert!((centroid[0] - 5.0).abs() < 1e-9);
    assert!(
        (centroid[1] + expected_y).abs() < 1e-9,
        "lower semicircle centroid {centroid:?}"
    );
}

#[test]
fn loop_area_centroid_integrates_a_line_arc_slot_exactly() {
    let (area, centroid) = loop_stats(&slot_loop(), &[]);
    let expected_area = 200.0 + 25.0 * PI;
    assert!((area - expected_area).abs() < 1e-9, "slot area {area}");
    assert!(
        (centroid[0] - 10.0).abs() < 1e-9 && (centroid[1] - 5.0).abs() < 1e-9,
        "slot centroid {centroid:?}"
    );

    // Sampled polygon: line start, 32 right-arc points, top line start, 32
    // left-arc points.
    let mut sampled = vec![[0.0, 0.0]];
    for k in 0..32 {
        let angle = -PI / 2.0 + PI * k as f64 / 32.0;
        sampled.push([20.0 + 5.0 * angle.cos(), 5.0 + 5.0 * angle.sin()]);
    }
    sampled.push([20.0, 10.0]);
    for k in 0..32 {
        let angle = PI / 2.0 + PI * k as f64 / 32.0;
        sampled.push([5.0 * angle.cos(), 5.0 + 5.0 * angle.sin()]);
    }
    let (sampled_area, sampled_centroid) = polygon_stats(&sampled);
    assert!(
        (area - sampled_area).abs() > 1e-3,
        "the exact area {area} must differ from the sampled area {sampled_area}"
    );
    // The slot is symmetric, so its centroid agrees with the sampled centroid.
    assert!((centroid[0] - sampled_centroid[0]).abs() < 1e-9);
    assert!((centroid[1] - sampled_centroid[1]).abs() < 1e-9);
}

#[test]
fn loop_area_centroid_falls_back_to_the_sampled_polygon_for_an_unsupported_edge() {
    let sampled = [[0.0, 0.0], [4.0, 0.0], [4.0, 2.0], [0.0, 2.0]];
    let unsupported = BrepLoop {
        edges: vec![BrepCurve::Unsupported {
            type_key: "test.unsupported".into(),
        }],
    };
    let (area, centroid) = loop_stats(&unsupported, &sampled);
    assert!((area - 8.0).abs() < 1e-9, "fallback area {area}");
    assert!((centroid[0] - 2.0).abs() < 1e-9 && (centroid[1] - 1.0).abs() < 1e-9);

    let mixed = BrepLoop {
        edges: vec![
            BrepCurve::Line {
                start: p(0.0, 0.0, 1.0),
                end: p(1.0, 0.0, 1.0),
            },
            BrepCurve::Unsupported {
                type_key: "test.unsupported".into(),
            },
        ],
    };
    let (area, centroid) = loop_stats(&mixed, &sampled);
    assert!((area - 8.0).abs() < 1e-9);
    assert!((centroid[0] - 2.0).abs() < 1e-9 && (centroid[1] - 1.0).abs() < 1e-9);
}

#[test]
fn hole_face_still_refuses_a_mixed_unsupported_loop_before_the_kernel() {
    // The helper fallback never turns an end-to-end Unsupported loop into a
    // success: `sample_loop` refuses it first, with zero writes.
    let mixed = BrepLoop {
        edges: vec![
            BrepCurve::Line {
                start: p(0.0, 0.0, 1.0),
                end: p(1.0, 0.0, 1.0),
            },
            BrepCurve::Unsupported {
                type_key: "test.unsupported".into(),
            },
        ],
    };
    let (mut app, mut session, calls) = face_fixture(vec![face_with_loops(vec![mixed])]);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    let before = revision(&app);
    let error = run_hole(&mut app, &mut session, face_hole(0.4, Some(0.5)))
        .expect_err("a mixed unsupported loop");
    let text = refusal_text(error);
    assert!(text.starts_with("hole.face_bounds"), "{text}");
    assert!(text.contains("unsupported boundary curve"), "{text}");
    assert_eq!(revision(&app), before, "no revision");
    assert!(!app.can_undo(&DocumentId(1)), "no undo");
    assert!(calls.lock().unwrap().is_empty(), "no kernel call");
}

#[test]
fn hole_face_uses_the_exact_circle_area_and_centroid_for_an_inner_loop() {
    let outer = line_loop(&square_cycle(0.0, 0.0, 40.0));
    // The inner circle stays strictly inside the square (its 64-chord ring
    // would touch x = 0 when the centre is at x = 0 + radius).
    let inner = circle_loop(p(10.0, 20.0, 1.0), 8.0);
    let entity = face_with_loops(vec![outer, inner]);
    let center = applied_face_hole_center(entity, 2.0, "the circular inner loop");

    let outer_area = 1600.0;
    let inner_area = 64.0 * PI;
    let expected_x = (outer_area * 20.0 - inner_area * 10.0) / (outer_area - inner_area);
    assert_point_close(center, [expected_x, 20.0, 1.0], "the circular inner loop");

    // The 64-chord inner polygon has area 2048·sin(π/32) ≈ 200.7391033949,
    // giving a sampled region centroid x ≈ 21.4346, while the exact value is
    // ≈ 21.4372 (difference ≈ 2.6e-3).
    let sampled_area = 0.5 * 64.0 * 8.0 * 8.0 * (PI / 32.0).sin();
    let sampled_x = (outer_area * 20.0 - sampled_area * 10.0) / (outer_area - sampled_area);
    assert!(
        (center.x - sampled_x).abs() > 1e-3,
        "the exact centroid {} must differ from the sampled centroid {sampled_x}",
        center.x
    );
}

#[test]
fn hole_face_uses_the_exact_semicircle_centroid() {
    let entity = face_with_loops(vec![upper_semicircle_loop()]);
    let center = applied_face_hole_center(entity, 2.0, "the semicircle");
    let expected_y = 20.0 / (3.0 * PI);
    assert_point_close(center, [5.0, expected_y, 1.0], "the semicircle");

    // The 32-chord half polygon has centroid y ≈ 2.1203612109 while the exact
    // value is ≈ 2.1220659079 (difference ≈ 1.705e-3).
    let mut sampled = vec![[0.0, 0.0], [10.0, 0.0]];
    for k in 1..32 {
        let angle = PI * k as f64 / 32.0;
        sampled.push([5.0 + 5.0 * angle.cos(), 5.0 * angle.sin()]);
    }
    let (_, sampled_centroid) = polygon_stats(&sampled);
    assert!(
        (expected_y - sampled_centroid[1]).abs() > 1e-3,
        "the exact centroid y {expected_y} must differ from the sampled centroid y {}",
        sampled_centroid[1]
    );
}

#[test]
fn hole_face_uses_the_exact_full_circle_centroid() {
    let entity = face_with_loops(vec![circle_loop(p(30.0, 20.0, 1.0), 10.0)]);
    let center = applied_face_hole_center(entity, 2.0, "the full circle");
    assert_point_close(center, [30.0, 20.0, 1.0], "the full circle");

    let (area, centroid) = loop_stats(&circle_loop(p(30.0, 20.0, 1.0), 10.0), &[]);
    assert!((area - 100.0 * PI).abs() < 1e-9);
    assert!((centroid[0] - 30.0).abs() < 1e-9 && (centroid[1] - 20.0).abs() < 1e-9);
    let sampled_area = 0.5 * 64.0 * 10.0 * 10.0 * (PI / 32.0).sin();
    assert!((area - sampled_area).abs() > 1e-3);
}

#[test]
fn hole_face_uses_the_exact_slot_area_and_centroid() {
    let entity = face_with_loops(vec![slot_loop()]);
    let center = applied_face_hole_center(entity, 2.0, "the slot");
    assert_point_close(center, [10.0, 5.0, 1.0], "the slot");

    let (area, centroid) = loop_stats(&slot_loop(), &[]);
    assert!((area - (200.0 + 25.0 * PI)).abs() < 1e-9);
    assert!((centroid[0] - 10.0).abs() < 1e-9 && (centroid[1] - 5.0).abs() < 1e-9);
}
