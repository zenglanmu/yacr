//! `HOLE FACE` area centroid and face-region containment contracts.
//!
//! The selected planar face is synthesized by replacing the unit-box top face
//! loops (the same fixture shape `hole_face.rs` uses for a slanted face). The
//! fake modeler records the cutter `Transform`, so the hole centre is pinned
//! independently of the kernel; the real kernel is not linked here.
//!
//! The face centre is the area centroid of the face region (shoelace polygon
//! area/centroid, inner loops subtracted), not the old average of boundary
//! samples. The hole circle, with radius `max(main, CBORE, CSINK mouth)`, must
//! lie inside the outer loop and outside every inner loop with every boundary
//! edge at least `radius - 1e-9` away; otherwise `hole.face_bounds` and zero
//! writes.
//!
//! Ring topology is validated before the centroid arithmetic: `HOLE FACE`
//! requires exactly one outer loop that strictly contains every other loop and
//! pairwise-disjoint, non-nested inner loops. An illegal topology (for example
//! an inner loop equal to the outer loop) is now `hole.face_loops` and zero
//! writes, while a valid topology that cannot hold the hole circle stays
//! `hole.face_bounds`. The topology contracts live in `hole_face_loops.rs`.

use super::*;
use cad_domain::{BrepCurve, BrepLoop, Point3};

use super::extrude_profile::{exact_target, refusal_text};
use super::hole::{run_hole, select, stored_shell_id, BODY};
use super::hole_face::{
    approx, expect_point, face_fixture, face_hole, face_of, top_face_mut, transform_of, with_exact,
    FaceHoleCall, SHIFTED_SHELL, TRANSFORMED_SHELL,
};
use super::solids::{p, plane_face};

/// A CCW square cycle in the plane `z` (the outward top normal is +Z).
fn square(x: f64, y: f64, size: f64, z: f64) -> Vec<Point3> {
    vec![
        p(x, y, z),
        p(x + size, y, z),
        p(x + size, y + size, z),
        p(x, y + size, z),
    ]
}

/// Replace the unit box's top face with a plane through `outer` plus optional
/// inner loops, keeping the display mesh and face id 1.
fn face_from_cycles(outer: &[Point3], holes: &[&[Point3]]) -> DbEntity {
    let outer_face = plane_face(1, outer);
    let hole_faces: Vec<_> = holes.iter().map(|cycle| plane_face(0, cycle)).collect();
    let (entity, _) = with_exact(exact_target(BODY), move |brep| {
        let face = top_face_mut(brep);
        face.surface = outer_face.surface.clone();
        face.reversed = false;
        face.loops = Vec::new();
        face.loops.push(outer_face.loops[0].clone());
        for hole in hole_faces {
            face.loops.push(hole.loops[0].clone());
        }
    });
    entity
}

/// Replace the top face loops while keeping the unit box's plane surface.
fn top_face_with_loops(loops: Vec<BrepLoop>) -> DbEntity {
    let (entity, _) = with_exact(exact_target(BODY), move |brep| {
        let face = top_face_mut(brep);
        face.reversed = false;
        face.loops = loops;
    });
    entity
}

/// Independent polygon centroid from the shoelace sums (projected XY).
fn polygon_centroid_2d(points: &[Point3]) -> [f64; 2] {
    let count = points.len();
    let mut twice_area = 0.0;
    let mut weighted_x = 0.0;
    let mut weighted_y = 0.0;
    for index in 0..count {
        let a = points[index];
        let b = points[(index + 1) % count];
        let cross = a.x * b.y - b.x * a.y;
        twice_area += cross;
        weighted_x += (a.x + b.x) * cross;
        weighted_y += (a.y + b.y) * cross;
    }
    // 6A = 3 * twice_area.
    let factor = 1.0 / (3.0 * twice_area);
    [weighted_x * factor, weighted_y * factor]
}

/// A face-form payload with a counterbore.
fn face_hole_cbore(
    diameter: f64,
    depth: Option<f64>,
    cbore_diameter: f64,
    cbore_depth: f64,
) -> HoleInput {
    HoleInput {
        counterbore: Some(HoleCounterbore {
            diameter: cbore_diameter,
            depth: cbore_depth,
        }),
        ..face_hole(diameter, depth)
    }
}

/// A face-form payload with a countersink.
fn face_hole_csink(
    diameter: f64,
    depth: Option<f64>,
    sink_diameter: f64,
    sink_angle: f64,
) -> HoleInput {
    HoleInput {
        countersink: Some(HoleCountersink {
            diameter: sink_diameter,
            angle: sink_angle,
        }),
        ..face_hole(diameter, depth)
    }
}

fn expect_face_bounds_refusal(label: &str, entity: DbEntity, input: HoleInput, radius_text: &str) {
    let (mut app, mut session, calls) = face_fixture(vec![entity]);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    let before = revision(&app);
    let error = run_hole(&mut app, &mut session, input).expect_err(label);
    let text = refusal_text(error);
    assert!(text.starts_with("hole.face_bounds"), "{label}: {text}");
    let expected = format!("the hole (radius {radius_text}) does not fit inside the face boundary");
    assert!(
        text.contains(&expected),
        "{label}: expected {expected:?} in {text:?}"
    );
    assert_eq!(revision(&app), before, "{label}: no revision");
    assert!(!app.can_undo(&DocumentId(1)), "{label}: no undo");
    assert_eq!(
        stored_shell_id(&app),
        0,
        "{label}: the stored body is unchanged"
    );
    assert!(calls.lock().unwrap().is_empty(), "{label}: no kernel call");
}

fn expect_face_bounds_code(label: &str, entity: DbEntity, detail: &str) {
    let (mut app, mut session, calls) = face_fixture(vec![entity]);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    let before = revision(&app);
    let error = run_hole(&mut app, &mut session, face_hole(0.4, Some(0.5))).expect_err(label);
    let text = refusal_text(error);
    assert!(text.starts_with("hole.face_bounds"), "{label}: {text}");
    assert!(
        text.contains(detail),
        "{label}: expected {detail:?} in {text:?}"
    );
    assert_eq!(revision(&app), before, "{label}: no revision");
    assert!(!app.can_undo(&DocumentId(1)), "{label}: no undo");
    assert_eq!(
        stored_shell_id(&app),
        0,
        "{label}: the stored body is unchanged"
    );
    assert!(calls.lock().unwrap().is_empty(), "{label}: no kernel call");
}

fn expect_face_loops_code(label: &str, entity: DbEntity, detail: &str) {
    let (mut app, mut session, calls) = face_fixture(vec![entity]);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    let before = revision(&app);
    let error = run_hole(&mut app, &mut session, face_hole(0.4, Some(0.5))).expect_err(label);
    let text = refusal_text(error);
    assert!(text.starts_with("hole.face_loops"), "{label}: {text}");
    assert!(
        text.contains("the face rings are not one outer loop with holes"),
        "{label}: {text}"
    );
    assert!(
        text.contains(detail),
        "{label}: expected {detail:?} in {text:?}"
    );
    assert_eq!(revision(&app), before, "{label}: no revision");
    assert!(!app.can_undo(&DocumentId(1)), "{label}: no undo");
    assert_eq!(
        stored_shell_id(&app),
        0,
        "{label}: the stored body is unchanged"
    );
    assert!(calls.lock().unwrap().is_empty(), "{label}: no kernel call");
}

#[test]
fn hole_face_uses_the_area_centroid_of_a_rectangular_face() {
    // A 4 x 2 rectangle: centroid (2, 1, 1).
    let outer = vec![
        p(0.0, 0.0, 1.0),
        p(4.0, 0.0, 1.0),
        p(4.0, 2.0, 1.0),
        p(0.0, 2.0, 1.0),
    ];
    let entity = face_from_cycles(&outer, &[]);
    let (mut app, mut session, calls) = face_fixture(vec![entity]);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    let before_revision = revision(&app);
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();
    let outcome = run_hole(&mut app, &mut session, face_hole(0.4, Some(0.5)))
        .expect("HOLE FACE on a rectangle");
    assert_eq!(outcome.objects, vec![ObjectId(BODY)]);
    assert_eq!(revision(&app).0, before_revision.0 + 1, "one revision");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_entities,
        "the target is replaced in place, not duplicated"
    );
    assert_eq!(
        stored_shell_id(&app),
        SHIFTED_SHELL,
        "the subtract result was stored"
    );
    assert!(
        outcome.diagnostics.iter().any(|diagnostic| {
            diagnostic.code == "hole.applied"
                && diagnostic.message.contains("face-normal")
                && diagnostic.message.contains("face centroid")
        }),
        "the face success is reported with its centre"
    );

    let recorded = calls.lock().unwrap().clone();
    assert_eq!(recorded.len(), 3, "extrude, transform, subtract");
    let FaceHoleCall::Extrude {
        profile,
        direction,
        distance,
    } = &recorded[0]
    else {
        panic!("the first call must be the local extrusion");
    };
    let BrepCurve::Circle { radius, .. } = &profile[0] else {
        panic!("the local profile must be a circle");
    };
    assert!(approx(*radius, 0.2), "radius is diameter / 2");
    expect_point(*direction, 0.0, 0.0, -1.0);
    assert!(approx(*distance, 0.5), "the blind depth is the given depth");
    let transform = transform_of(&recorded[1]);
    expect_point(transform.apply_point(p(0.0, 0.0, 0.0)), 2.0, 1.0, 1.0);
    expect_point(transform.apply_vector(p(0.0, 0.0, -1.0)), 0.0, 0.0, -1.0);
    let FaceHoleCall::Subtract { left, right } = &recorded[2] else {
        panic!("the third call must be the subtract");
    };
    assert_eq!(
        left.shells[0].id, 0,
        "the subtract starts from the target body"
    );
    assert_eq!(
        right.shells[0].id, TRANSFORMED_SHELL,
        "the subtract uses the transformed cutter"
    );

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("UNDO");
    assert_eq!(
        stored_shell_id(&app),
        0,
        "one undo restores the exact pre-hole body"
    );
}

#[test]
fn hole_face_center_is_the_polygon_area_centroid_not_the_boundary_sample_average() {
    // An L-shaped face: (0,0)-(4,0)-(4,2)-(2,2)-(2,4)-(0,4).
    let outer = [
        p(0.0, 0.0, 1.0),
        p(4.0, 0.0, 1.0),
        p(4.0, 2.0, 1.0),
        p(2.0, 2.0, 1.0),
        p(2.0, 4.0, 1.0),
        p(0.0, 4.0, 1.0),
    ];
    let centroid = polygon_centroid_2d(&outer);
    assert!(
        approx(centroid[0], 5.0 / 3.0) && approx(centroid[1], 5.0 / 3.0),
        "the L-shaped face centroid is (5/3, 5/3), got {centroid:?}"
    );
    // The old code averaged the Line start/end samples (each vertex twice):
    // (0+4+4+2+2+0)/6 = 2 and (0+0+2+2+4+4)/6 = 2.
    let old_x = outer.iter().map(|point| point.x).sum::<f64>() / outer.len() as f64;
    let old_y = outer.iter().map(|point| point.y).sum::<f64>() / outer.len() as f64;
    assert!(
        !(approx(centroid[0], old_x) && approx(centroid[1], old_y)),
        "the area centroid must differ from the old sample average ({old_x}, {old_y})"
    );
    assert!(
        approx(old_x, 2.0) && approx(old_y, 2.0),
        "the old boundary-sample average of this L is (2, 2)"
    );

    let entity = face_from_cycles(&outer, &[]);
    let (mut app, mut session, calls) = face_fixture(vec![entity]);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    let before = revision(&app);
    run_hole(&mut app, &mut session, face_hole(0.4, Some(0.5)))
        .expect("HOLE FACE on an L-shaped face");
    assert_eq!(revision(&app).0, before.0 + 1, "one revision");
    let recorded = calls.lock().unwrap().clone();
    assert_eq!(recorded.len(), 3, "extrude, transform, subtract");
    let transform = transform_of(&recorded[1]);
    let origin = transform.apply_point(p(0.0, 0.0, 0.0));
    expect_point(origin, centroid[0], centroid[1], 1.0);
    expect_point(transform.apply_vector(p(0.0, 0.0, -1.0)), 0.0, 0.0, -1.0);
    assert!(
        !(approx(origin.x, old_x) && approx(origin.y, old_y)),
        "the hole centre is not the old boundary-sample average"
    );
}

#[test]
fn hole_face_with_an_inner_loop_subtracts_the_hole_area_from_the_centroid() {
    // Outer 40x40 square and a 6x6 inner square near the upper right corner;
    // the inner loop is clockwise to pin the orientation-independent |area|.
    let outer = square(0.0, 0.0, 40.0, 1.0);
    let mut inner = square(30.0, 30.0, 6.0, 1.0);
    inner.reverse();
    let outer_centroid = polygon_centroid_2d(&outer);
    let inner_centroid = polygon_centroid_2d(&inner);
    assert!(approx(outer_centroid[0], 20.0) && approx(outer_centroid[1], 20.0));
    assert!(approx(inner_centroid[0], 33.0) && approx(inner_centroid[1], 33.0));
    let outer_area = 40.0 * 40.0;
    let inner_area = 6.0 * 6.0;
    let total = outer_area - inner_area;
    let expected_x = (outer_area * outer_centroid[0] - inner_area * inner_centroid[0]) / total;
    let expected_y = (outer_area * outer_centroid[1] - inner_area * inner_centroid[1]) / total;
    assert!(
        approx(expected_x, (1600.0 * 20.0 - 36.0 * 33.0) / 1564.0)
            && approx(expected_y, (1600.0 * 20.0 - 36.0 * 33.0) / 1564.0),
        "the area-weighted centroid is (7703/391, 7703/391)"
    );
    assert!(
        !approx(expected_x, 20.0),
        "subtracting the off-centre inner loop moves the centroid"
    );

    let entity = face_from_cycles(&outer, &[inner.as_slice()]);
    let (mut app, mut session, calls) = face_fixture(vec![entity]);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    let before = revision(&app);
    let outcome = run_hole(&mut app, &mut session, face_hole(4.0, Some(0.5)))
        .expect("HOLE FACE in the ring material");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "hole.applied"),
        "the in-material hole is applied"
    );
    assert_eq!(revision(&app).0, before.0 + 1, "one revision");
    assert_eq!(
        stored_shell_id(&app),
        SHIFTED_SHELL,
        "the subtract result was stored"
    );
    let recorded = calls.lock().unwrap().clone();
    assert_eq!(recorded.len(), 3, "extrude, transform, subtract");
    let transform = transform_of(&recorded[1]);
    expect_point(
        transform.apply_point(p(0.0, 0.0, 0.0)),
        expected_x,
        expected_y,
        1.0,
    );
    expect_point(transform.apply_vector(p(0.0, 0.0, -1.0)), 0.0, 0.0, -1.0);
}

#[test]
fn hole_face_refuses_a_hole_that_does_not_clear_an_inner_loop() {
    let outer = square(0.0, 0.0, 40.0, 1.0);
    let inner = square(30.0, 30.0, 6.0, 1.0);
    // The centroid is (7703/391, 7703/391) ~= (19.70, 19.70); its closest
    // point on the inner [30,36]^2 loop is the corner (30, 30), at
    // sqrt(2) * (30 - 7703/391) ~= 14.57. Radius 15 overlaps the inner loop
    // while the outer boundary is ~19.70 away.
    let entity = face_from_cycles(&outer, &[inner.as_slice()]);
    expect_face_bounds_refusal(
        "hole overlapping the inner loop",
        entity,
        face_hole(30.0, Some(0.5)),
        "15.00",
    );
}

#[test]
fn hole_face_refuses_a_hole_that_crosses_the_outer_boundary() {
    let outer = square(0.0, 0.0, 40.0, 1.0);
    // Centroid (20, 20), distance 20 to every outer edge; radius 25 overflows.
    let entity = face_from_cycles(&outer, &[]);
    expect_face_bounds_refusal(
        "hole crossing the outer boundary",
        entity,
        face_hole(50.0, Some(0.5)),
        "25.00",
    );
}

#[test]
fn hole_face_refuses_a_centroid_that_falls_inside_an_inner_loop() {
    let outer = square(0.0, 0.0, 40.0, 1.0);
    // Concentric 12x12 inner square: the area centroid (20, 20) is inside the
    // inner hole; radius 2 is 6 away from every inner edge, so only the
    // "centroid belongs to the material" test refuses.
    let inner = square(14.0, 14.0, 12.0, 1.0);
    let entity = face_from_cycles(&outer, &[inner.as_slice()]);
    expect_face_bounds_refusal(
        "centroid inside the inner loop",
        entity,
        face_hole(4.0, Some(0.5)),
        "2.00",
    );
}

#[test]
fn hole_face_refuses_a_centroid_outside_a_concave_face_even_when_the_radius_clears_every_edge() {
    // U-shaped face: the area centroid (5, 53/12) lies in the top notch
    // [3,7]x[3,10], outside the material. Its closest edge is the notch bottom
    // at 53/12 - 3 = 17/12 ~= 1.42, so radius 1 clears every edge and only the
    // outer-loop point-in-polygon test can refuse.
    let outer = [
        p(0.0, 0.0, 1.0),
        p(10.0, 0.0, 1.0),
        p(10.0, 10.0, 1.0),
        p(7.0, 10.0, 1.0),
        p(7.0, 3.0, 1.0),
        p(3.0, 3.0, 1.0),
        p(3.0, 10.0, 1.0),
        p(0.0, 10.0, 1.0),
    ];
    let centroid = polygon_centroid_2d(&outer);
    assert!(
        approx(centroid[0], 5.0) && approx(centroid[1], 53.0 / 12.0),
        "the U-shaped face centroid is (5, 53/12), got {centroid:?}"
    );
    let entity = face_from_cycles(&outer, &[]);
    expect_face_bounds_refusal(
        "centroid outside the concave face",
        entity,
        face_hole(2.0, Some(0.5)),
        "1.00",
    );
}

#[test]
fn hole_face_bounds_checks_the_largest_cutter_radius_for_cbore_and_csink() {
    // Counterbore: main radius 0.1 fits the unit square, but the counterbore
    // radius 0.6 exceeds the 0.5 centroid-to-edge distance.
    let (mut app, mut session, calls) = face_fixture(vec![exact_target(BODY)]);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    let before = revision(&app);
    let error = run_hole(
        &mut app,
        &mut session,
        face_hole_cbore(0.2, Some(0.5), 1.2, 0.2),
    )
    .expect_err("counterbore larger than the face");
    let text = refusal_text(error);
    assert!(text.starts_with("hole.face_bounds"), "{text}");
    assert!(
        text.contains("the hole (radius 0.60) does not fit inside the face boundary"),
        "{text}"
    );
    assert_eq!(revision(&app), before, "no revision");
    assert!(!app.can_undo(&DocumentId(1)), "no undo");
    assert_eq!(stored_shell_id(&app), 0, "no result was committed");
    assert!(calls.lock().unwrap().is_empty(), "no kernel call");

    // A counterbore that fits (radius 0.4 < 0.5) still cuts.
    let (mut app, mut session, calls) = face_fixture(vec![exact_target(BODY)]);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    let outcome = run_hole(
        &mut app,
        &mut session,
        face_hole_cbore(0.2, Some(0.5), 0.8, 0.2),
    )
    .expect("counterbore inside the face");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "hole.applied"),
        "the fitting counterbore is applied"
    );
    assert_eq!(
        calls.lock().unwrap().len(),
        6,
        "cbore extrude/transform/subtract, main extrude/transform/subtract"
    );
    assert_eq!(
        stored_shell_id(&app),
        SHIFTED_SHELL,
        "the subtract result was stored"
    );

    // Countersink: main radius 0.1 fits, but the mouth radius 0.6 does not.
    // Angle 120 degrees makes the cone height (0.6-0.1)/tan(60) ~= 0.289 < 0.5,
    // so the feature validates and only the face fit refuses.
    let (mut app, mut session, calls) = face_fixture(vec![exact_target(BODY)]);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    let before = revision(&app);
    let error = run_hole(
        &mut app,
        &mut session,
        face_hole_csink(0.2, Some(0.5), 1.2, 120.0),
    )
    .expect_err("countersink larger than the face");
    let text = refusal_text(error);
    assert!(text.starts_with("hole.face_bounds"), "{text}");
    assert!(
        text.contains("the hole (radius 0.60) does not fit inside the face boundary"),
        "{text}"
    );
    assert_eq!(revision(&app), before, "no revision");
    assert!(!app.can_undo(&DocumentId(1)), "no undo");
    assert_eq!(stored_shell_id(&app), 0, "no result was committed");
    assert!(calls.lock().unwrap().is_empty(), "no kernel call");
}

#[test]
fn hole_face_refuses_degenerate_or_unbounded_face_areas_with_face_bounds() {
    // Collinear closed loop: three distinct points, zero area.
    let collinear = BrepLoop {
        edges: vec![
            BrepCurve::Line {
                start: p(0.0, 0.0, 1.0),
                end: p(1.0, 0.0, 1.0),
            },
            BrepCurve::Line {
                start: p(1.0, 0.0, 1.0),
                end: p(2.0, 0.0, 1.0),
            },
            BrepCurve::Line {
                start: p(2.0, 0.0, 1.0),
                end: p(0.0, 0.0, 1.0),
            },
        ],
    };
    expect_face_bounds_code(
        "a collinear zero-area loop",
        top_face_with_loops(vec![collinear]),
        "no finite area",
    );

    // An unsupported curve mixed with a sampled curve cannot be bounded.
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
    expect_face_bounds_code(
        "an unsupported mixed boundary curve",
        top_face_with_loops(vec![mixed]),
        "unsupported boundary curve",
    );
}

#[test]
fn hole_face_refuses_an_inner_loop_equal_to_the_outer_loop_with_face_loops() {
    // The pre-round-119 fixture asserted `hole.face_bounds` here because a
    // largest-area outer loop minus an identical inner loop left zero material
    // area. The topology check now runs first: neither identical ring strictly
    // contains the other's vertices, so no outer loop candidate exists and the
    // stable code is `hole.face_loops` (still zero writes / no kernel call).
    let unit = square(0.0, 0.0, 1.0, 1.0);
    let entity = face_from_cycles(&unit, &[unit.as_slice()]);
    expect_face_loops_code(
        "an inner loop equal to the outer loop",
        entity,
        "no ring contains the others",
    );
}
