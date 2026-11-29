#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn line_geometry(start: (f64, f64), end: (f64, f64)) -> SemanticGeometry {
    SemanticGeometry::Line {
        start: p3(start.0, start.1, 0.0),
        end: p3(end.0, end.1, 0.0),
    }
}
pub(crate) fn arc_geometry(
    center: (f64, f64),
    radius: f64,
    start: f64,
    sweep: f64,
) -> SemanticGeometry {
    SemanticGeometry::Arc {
        center: p3(center.0, center.1, 0.0),
        normal: p3(0.0, 0.0, 1.0),
        radius,
        start,
        sweep,
    }
}
/// The four `LINE` entities of an axis-aligned square outline, on layer 0.
pub(crate) fn line_rectangle(
    base: u128,
    min: f64,
    max: f64,
) -> Vec<(u128, LayerId, SemanticGeometry)> {
    vec![
        (base, LayerId(0), line_geometry((min, min), (max, min))),
        (base + 1, LayerId(0), line_geometry((max, min), (max, max))),
        (base + 2, LayerId(0), line_geometry((max, max), (min, max))),
        (base + 3, LayerId(0), line_geometry((min, max), (min, min))),
    ]
}
/// A rectangle of `LINE`s whose left half is separated by an internal wall from
/// `(5, 0)` to `(5, 10)` — a two-face subdivision with two degree-3 T-junctions.
pub(crate) fn t_junction_rectangle() -> Vec<(u128, LayerId, SemanticGeometry)> {
    vec![
        (1, LayerId(0), line_geometry((0.0, 0.0), (5.0, 0.0))),
        (2, LayerId(0), line_geometry((5.0, 0.0), (10.0, 0.0))),
        (3, LayerId(0), line_geometry((10.0, 0.0), (10.0, 10.0))),
        (4, LayerId(0), line_geometry((10.0, 10.0), (5.0, 10.0))),
        (5, LayerId(0), line_geometry((5.0, 10.0), (0.0, 10.0))),
        (6, LayerId(0), line_geometry((0.0, 10.0), (0.0, 0.0))),
        (7, LayerId(0), line_geometry((5.0, 0.0), (5.0, 10.0))),
    ]
}
#[test]
pub(crate) fn four_lines_around_the_seed_become_one_exact_hatch_loop() {
    let (mut app, mut session) = point_app(line_rectangle(1, 0.0, 10.0));
    run_point(&mut app, &mut session, p3(2.0, 3.0, 0.0))
        .expect("a closed rectangle of LINEs hatches");
    let hatch = the_hatch(&app);
    assert_eq!(hatch.loops().len(), 1, "one face, one loop");
    let loop_ = &hatch.loops()[0];
    assert_eq!(
        loop_.points,
        vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]],
        "one vertex per LINE edge, in the counter-clockwise face walk"
    );
    assert_eq!(
        loop_.bulges,
        vec![0.0; 4],
        "LINE edges are bulge-0 segments"
    );
    let area = filled_area(hatch);
    assert!((area - 100.0).abs() < 1e-6, "rectangle area {area}");
    assert_eq!(hatch.seeds(), &[[2.0, 3.0]], "the seed stays group 98");
    assert_eq!(entity_count(&app), 5, "four retained edges plus the hatch");
}
#[test]
pub(crate) fn nested_line_rectangles_keep_the_outer_and_its_island() {
    let mut entities = line_rectangle(1, 0.0, 10.0);
    entities.extend(line_rectangle(5, 3.0, 7.0));

    // Between the two rectangles: the outer one is the containing face and the
    // inner one is its island.
    let (mut app, mut session) = point_app(entities.clone());
    run_point(&mut app, &mut session, p3(1.0, 1.0, 0.0)).expect("the annulus hatches");
    let hatch = the_hatch(&app);
    assert_eq!(hatch.loops().len(), 2, "outer rectangle plus one island");
    let area = filled_area(hatch);
    assert!((area - 84.0).abs() < 1e-6, "annulus area {area} vs 84");

    // Inside the inner rectangle: it is the smallest containing face and has no
    // island of its own.
    let (mut app, mut session) = point_app(entities);
    run_point(&mut app, &mut session, p3(5.0, 5.0, 0.0)).expect("the inner square hatches");
    let hatch = the_hatch(&app);
    assert_eq!(hatch.loops().len(), 1, "the inner rectangle alone");
    let area = filled_area(hatch);
    assert!((area - 16.0).abs() < 1e-6, "inner area {area} vs 16");
}
#[test]
pub(crate) fn a_t_junction_branch_walks_the_face_that_holds_the_seed() {
    // Two halves of equal area meet at two degree-3 nodes. The face walk (not a
    // refusal) must pick the half containing the seed.
    let (mut app, mut session) = point_app(t_junction_rectangle());
    run_point(&mut app, &mut session, p3(2.0, 5.0, 0.0)).expect("the left face hatches");
    let hatch = the_hatch(&app);
    assert_eq!(hatch.loops().len(), 1, "one face around the seed");
    let loop_ = &hatch.loops()[0];
    assert_eq!(
        loop_.points,
        vec![[0.0, 0.0], [5.0, 0.0], [5.0, 10.0], [0.0, 10.0]],
        "the left half, bounded by the internal wall"
    );
    assert_eq!(loop_.bulges, vec![0.0; 4]);
    let area = filled_area(hatch);
    assert!((area - 50.0).abs() < 1e-6, "left half area {area} vs 50");

    // The right half is the other face of the same graph.
    let (mut app, mut session) = point_app(t_junction_rectangle());
    run_point(&mut app, &mut session, p3(8.0, 5.0, 0.0)).expect("the right face hatches");
    let hatch = the_hatch(&app);
    let loop_ = &hatch.loops()[0];
    assert_eq!(
        loop_.points,
        vec![[5.0, 0.0], [10.0, 0.0], [10.0, 10.0], [5.0, 10.0]],
    );
    let area = filled_area(hatch);
    assert!((area - 50.0).abs() < 1e-6, "right half area {area} vs 50");
}
#[test]
pub(crate) fn a_dangling_line_on_the_boundary_is_ignored() {
    // An inward spur attached to the right edge ends inside the rectangle. A
    // degree-1 chain bounds no face, so it is pruned and never fails the pick.
    let mut entities = line_rectangle(1, 0.0, 10.0);
    entities.push((9, LayerId(0), line_geometry((10.0, 5.0), (6.0, 5.0))));
    let (mut app, mut session) = point_app(entities);
    run_point(&mut app, &mut session, p3(2.0, 2.0, 0.0))
        .expect("the dangling spur does not fail the pick");
    let hatch = the_hatch(&app);
    assert_eq!(hatch.loops().len(), 1);
    assert_eq!(hatch.loops()[0].points.len(), 4, "the spur adds no vertex");
    let area = filled_area(hatch);
    assert!((area - 100.0).abs() < 1e-6, "rectangle area {area}");
    assert_eq!(entity_count(&app), 6, "the spur is retained, not deleted");
}
#[test]
pub(crate) fn a_semicircle_closed_by_its_chord_is_an_exact_lens_not_sampled_chords() {
    // A half disc: one exact semicircle plus the diameter LINE. The two-edge face
    // is split exactly into two quarter arcs so the creation-path validator sees
    // three vertices — the bulge stays `tan(sweep / 4)` per sub-arc, never a
    // sampled chord.
    let entities = vec![
        (
            1,
            LayerId(0),
            arc_geometry((5.0, 0.0), 5.0, 0.0, std::f64::consts::PI),
        ),
        (2, LayerId(0), line_geometry((0.0, 0.0), (10.0, 0.0))),
    ];
    let (mut app, mut session) = point_app(entities);
    run_point(&mut app, &mut session, p3(5.0, 2.0, 0.0)).expect("the half disc hatches");
    let hatch = the_hatch(&app);
    assert_eq!(hatch.loops().len(), 1);
    let loop_ = &hatch.loops()[0];
    assert_eq!(
        loop_.points.len(),
        3,
        "the arc is split into two exact quarters"
    );
    let quarters = std::f64::consts::FRAC_PI_8.tan();
    let mut arc_bulges: Vec<f64> = loop_
        .bulges
        .iter()
        .copied()
        .filter(|bulge| *bulge != 0.0)
        .collect();
    arc_bulges.sort_by(f64::total_cmp);
    assert_eq!(
        arc_bulges,
        vec![quarters, quarters],
        "exact quarter-arc bulges"
    );
    // Every vertex of the loop stays on the circle: no sampled chord vertex.
    for point in &loop_.points {
        let radius = (point[0] - 5.0).hypot(point[1]);
        assert!((radius - 5.0).abs() < 1e-12, "{point:?} is off the circle");
    }
    // The exact half-disc area, not a chord-polygon approximation.
    let area = filled_area(hatch);
    let expected = std::f64::consts::PI * 25.0 / 2.0;
    assert!(
        (area - expected).abs() < 0.2,
        "half-disc area {area} vs {expected}"
    );
}
#[test]
pub(crate) fn a_semicircle_edge_keeps_the_exact_tan_pi_over_four_bulge() {
    // One semicircle bulging over the top plus a three-line skirt: a four-edge face
    // whose chord polygon is non-degenerate, so the semicircle stays **one** bulge
    // segment with exactly `tan(pi / 4)`.
    let entities = vec![
        (
            1,
            LayerId(0),
            arc_geometry((5.0, 0.0), 5.0, 0.0, std::f64::consts::PI),
        ),
        (2, LayerId(0), line_geometry((0.0, 0.0), (0.0, -4.0))),
        (3, LayerId(0), line_geometry((0.0, -4.0), (10.0, -4.0))),
        (4, LayerId(0), line_geometry((10.0, -4.0), (10.0, 0.0))),
    ];
    let (mut app, mut session) = point_app(entities);
    run_point(&mut app, &mut session, p3(5.0, 1.0, 0.0)).expect("the arc-and-lines face hatches");
    let hatch = the_hatch(&app);
    assert_eq!(hatch.loops().len(), 1);
    let loop_ = &hatch.loops()[0];
    let expected_points = [[10.0, 0.0], [0.0, 0.0], [0.0, -4.0], [10.0, -4.0]];
    assert_eq!(
        loop_.points.len(),
        expected_points.len(),
        "one vertex per edge"
    );
    for (actual, expected) in loop_.points.iter().zip(expected_points) {
        assert!(
            (actual[0] - expected[0]).abs() < 1e-12 && (actual[1] - expected[1]).abs() < 1e-12,
            "vertex {actual:?} vs {expected:?}"
        );
    }
    assert_eq!(
        loop_.bulges,
        vec![std::f64::consts::FRAC_PI_4.tan(), 0.0, 0.0, 0.0],
        "the semicircle is exactly tan(sweep / 4), never sampled chords"
    );
    let area = filled_area(hatch);
    let expected = std::f64::consts::PI * 25.0 / 2.0 + 40.0;
    assert!((area - expected).abs() < 0.2, "area {area} vs {expected}");
}
#[test]
pub(crate) fn edge_face_pick_refusals_and_ignores_match_the_entity_rules() {
    // A seed outside every LINE face: no boundary found, no transaction.
    let (mut app, mut session) = point_app(line_rectangle(1, 0.0, 10.0));
    assert_point_refused(
        &mut app,
        &mut session,
        p3(20.0, 20.0, 0.0),
        "hatch.boundary_not_found",
    );

    // A seed on a LINE edge: the analytic on-edge refusal, no transaction.
    let (mut app, mut session) = point_app(line_rectangle(1, 0.0, 10.0));
    assert_point_refused(
        &mut app,
        &mut session,
        p3(0.0, 5.0, 0.0),
        "hatch.boundary_on_edge",
    );

    // A hidden inner LINE square is ignored: only the visible outer face remains.
    let mut entities = line_rectangle(1, 0.0, 10.0);
    for (id, _, geometry) in line_rectangle(5, 3.0, 7.0) {
        entities.push((id, LayerId(1), geometry));
    }
    let (mut app, mut session) = point_app(entities);
    session.layer_overrides.set(LayerId(1), false);
    run_point(&mut app, &mut session, p3(5.0, 5.0, 0.0)).expect("the visible outer face hatches");
    let hatch = the_hatch(&app);
    assert_eq!(hatch.loops().len(), 1, "the hidden face is ignored");
    assert!((filled_area(hatch) - 100.0).abs() < 1e-6);

    // LINE edges at another elevation are ignored (same z-filter as entities).
    let mut entities = line_rectangle(1, 0.0, 10.0);
    for (id, layer, geometry) in line_rectangle(5, 3.0, 7.0) {
        let mut geometry = geometry;
        if let SemanticGeometry::Line { start, end } = &mut geometry {
            start.z = 5.0;
            end.z = 5.0;
        }
        entities.push((id, layer, geometry));
    }
    let (mut app, mut session) = point_app(entities);
    run_point(&mut app, &mut session, p3(5.0, 5.0, 0.0)).expect("only the seed-plane face is used");
    assert_eq!(
        the_hatch(&app).loops().len(),
        1,
        "the z=5 edges are skipped"
    );

    // An ARC about a non-upward normal never joins the edge graph.
    let mut entities = line_rectangle(1, 0.0, 10.0);
    entities.push((
        9,
        LayerId(0),
        SemanticGeometry::Arc {
            center: p3(5.0, 5.0, 0.0),
            normal: p3(1.0, 0.0, 0.0),
            radius: 50.0,
            start: 0.0,
            sweep: std::f64::consts::PI,
        },
    ));
    let (mut app, mut session) = point_app(entities);
    run_point(&mut app, &mut session, p3(2.0, 2.0, 0.0)).expect("the +Z rectangle hatches");
    assert_eq!(the_hatch(&app).loops().len(), 1, "the YZ arc is ignored");

    // One transaction / one undo step: undo restores the pre-command count.
    let (mut app, mut session) = point_app(line_rectangle(1, 0.0, 10.0));
    let before = entity_count(&app);
    run_point(&mut app, &mut session, p3(2.0, 2.0, 0.0)).expect("the rectangle hatches");
    assert_eq!(entity_count(&app), before + 1);
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(entity_count(&app), before, "undo removes only the hatch");
    assert_eq!(undo_depth(&app), 0);
}
