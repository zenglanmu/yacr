//! `HPGAPTOL` gap tolerance and HATCH boundary gap bridging (Round 60).
//!
//! Pins the declared rule end to end:
//!
//! * `HPGAPTOL` is a session mirror (default `0.0`); `0` bridges nothing and
//!   keeps the pre-tolerance `hatch.boundary_open` refusal text byte for byte.
//! * A positive value pairs **free endpoints** (degree-one nodes of the
//!   clustered `LINE`/`ARC` graph) whose distance is `<= HPGAPTOL`, greedily
//!   from the smallest gap up with ties by node index, each endpoint used at
//!   most once; every accepted pair becomes a straight segment (bulge `0`)
//!   between the two endpoints. No source edge is moved, extended or trimmed,
//!   no bridge entity is created, and a bridge is never an association source.
//! * The bridged loop flows through the ordinary `HatchGeometry::new` creation
//!   validator: exact bulges are preserved, the fill display/area is derived
//!   from it, and a bridge that makes the loop self-intersect is refused by
//!   name with zero writes.
//! * The internal-point path (`HATCHPOINT` and HATCH Pick points) uses the same
//!   rule before dangling chains are pruned; `HPGAPTOL 0` leaves a gapped open
//!   chain undiscovered (`hatch.boundary_not_found`).

#![allow(unused_imports, unused_macros)]
use super::*;

use super::hatch::{
    entity_count, filled_area, hatch_app, pattern_lines, run, the_hatch, undo_depth, user_defined,
};
use super::hatch_internal_point::assert_point_refused;
use super::hatch_stitch::{arc, assert_point, exact_area, line, refuses, PI};
use crate::command_id::hatch::HatchPickOptions;

/// Four sides of the [0,10]² square where the last side stops `gap` short of
/// the first vertex, leaving one open gap at the lower-left corner.
fn gapped_square(gap: f64) -> Vec<(u128, SemanticGeometry)> {
    vec![
        line(1, (0.0, 0.0), (10.0, 0.0)),
        line(2, (10.0, 0.0), (10.0, 10.0)),
        line(3, (10.0, 10.0), (0.0, 10.0)),
        line(4, (0.0, 10.0), (0.0, gap)),
    ]
}

fn run_point(
    app: &mut Application,
    session: &mut SessionState,
    seed: Point3,
) -> CadResult<CommandOutcome> {
    execute(
        app,
        session,
        CommandId::HatchPoint,
        CommandPayload::HatchPoint { seed },
    )
}

/// Drive HATCH Pick points (the `HatchPoints` payload) with one seed.
fn run_pick_points(
    app: &mut Application,
    session: &mut SessionState,
    seed: Point3,
) -> CadResult<CommandOutcome> {
    execute(
        app,
        session,
        CommandId::Hatch,
        CommandPayload::HatchPoints {
            seeds: vec![seed],
            options: HatchPickOptions::default(),
        },
    )
}

fn diagnostic<'a>(outcome: &'a CommandOutcome, code: &str) -> Option<&'a Diagnostic> {
    outcome.diagnostics.iter().find(|row| row.code == code)
}

#[test]
pub(crate) fn hpgaptol_defaults_to_zero_and_a_gap_chain_keeps_the_old_refusal() {
    let (mut app, mut session) = hatch_app(gapped_square(0.2));
    assert_eq!(session.hpgap_tol(), 0.0, "the documented default is 0");
    refuses(
        &mut app,
        &mut session,
        &[1, 2, 3, 4],
        &[
            "hatch.boundary_open",
            "4 unconsumed",
            "1e-6",
            "a larger gap is never bridged",
        ],
    );
    assert_eq!(
        entity_count(&app),
        4,
        "no bridge or hatch entity was written"
    );
}

#[test]
pub(crate) fn hpgaptol_bridges_a_missing_corner_into_one_hatch_with_exact_geometry() {
    let (mut app, mut session) = hatch_app(gapped_square(0.2));
    session
        .set_hpgap_tol(0.5)
        .expect("0.5 is a valid tolerance");
    user_defined(&mut session, 2.0, 0.0, false);
    let outcome = run(&mut app, &mut session, &[1, 2, 3, 4]).expect("the 0.2 gap is bridged");
    assert_eq!(
        outcome.objects.len(),
        1,
        "one hatch entity, no bridge entity"
    );

    let hatch = the_hatch(&app);
    assert_eq!(hatch.loops().len(), 1, "one loop per bridged chain");
    let loop_ = &hatch.loops()[0];
    assert_eq!(
        loop_.points.len(),
        5,
        "four source vertices plus the free endpoint the bridge closes"
    );
    for (actual, expected) in loop_.points.iter().zip([
        [0.0, 0.0],
        [10.0, 0.0],
        [10.0, 10.0],
        [0.0, 10.0],
        [0.0, 0.2],
    ]) {
        assert_point(*actual, expected);
    }
    assert_eq!(
        loop_.bulges,
        vec![0.0; 5],
        "a bridge is a straight segment (bulge 0) like every LINE"
    );
    let area = exact_area(&loop_.points, &loop_.bulges);
    assert!(
        (area - 100.0).abs() < 1e-12,
        "the bridged boundary still encloses 100 square units, got {area}"
    );

    // The pattern display is derived from the bridged loop: spacing 2 / angle 0
    // over [0,10]² is five horizontal lines of length 10.
    let (count, total) = pattern_lines(hatch);
    assert_eq!(count, 5, "five horizontal pattern lines");
    assert!((total - 50.0).abs() < 1e-9, "total pattern length {total}");

    let summary = diagnostic(&outcome, "drawing.hatch").expect("hatch summary diagnostic");
    assert!(
        summary.message.contains("4 LINE/ARC edge(s)"),
        "a bridge is not counted as a selected edge: {}",
        summary.message
    );
    let gap = diagnostic(&outcome, "hatch.gap_bridged").expect("gap bridged diagnostic");
    assert!(
        gap.message.contains("1 open endpoint gap(s)"),
        "{}",
        gap.message
    );
    assert!(gap.message.contains("HPGAPTOL 0.5"), "{}", gap.message);
    assert!(
        gap.message.contains("source entities are unchanged"),
        "{}",
        gap.message
    );

    // The bridge is not an association source: the path lists the four source
    // LINE entities only, in traversal order.
    let assoc = hatch.assoc().expect("HPASSOC 1 records the association");
    assert_eq!(assoc.paths().len(), 1);
    assert_eq!(
        assoc.paths()[0].boundaries,
        vec![EntityId(1), EntityId(2), EntityId(3), EntityId(4)]
    );
    assert_eq!(entity_count(&app), 5, "four retained LINEs plus one hatch");
    assert_eq!(undo_depth(&app), 1, "one transaction / one undo step");
}

#[test]
pub(crate) fn hpgaptol_bridged_hatch_derives_its_solid_fill_area() {
    let (mut app, mut session) = hatch_app(gapped_square(0.2));
    session.set_hpgap_tol(0.5).expect("valid tolerance");
    run(&mut app, &mut session, &[1, 2, 3, 4]).expect("the gap is bridged");
    let hatch = the_hatch(&app);
    let filled = filled_area(hatch);
    assert!(
        (filled - 100.0).abs() < 0.2,
        "the solid fill covers the bridged square, got {filled}"
    );
}

#[test]
pub(crate) fn hpgaptol_gap_equal_to_the_tolerance_bridges_and_a_larger_gap_is_refused() {
    // Gap exactly equal to the tolerance closes (`<=` rule).
    let (mut app, mut session) = hatch_app(gapped_square(0.5));
    session.set_hpgap_tol(0.5).expect("valid tolerance");
    run(&mut app, &mut session, &[1, 2, 3, 4]).expect("a gap equal to HPGAPTOL is bridged");
    let hatch = the_hatch(&app);
    assert_eq!(hatch.loops().len(), 1);
    assert_eq!(hatch.loops()[0].points.len(), 5);
    assert!((exact_area(&hatch.loops()[0].points, &hatch.loops()[0].bulges) - 100.0).abs() < 1e-12);

    // Gap 0.75 with HPGAPTOL 0.5 stays open and names the tolerance.
    let (mut app, mut session) = hatch_app(gapped_square(0.75));
    session.set_hpgap_tol(0.5).expect("valid tolerance");
    refuses(
        &mut app,
        &mut session,
        &[1, 2, 3, 4],
        &[
            "hatch.boundary_open",
            "4 unconsumed",
            "HPGAPTOL is 0.5",
            "a gap larger than HPGAPTOL is never bridged",
        ],
    );
    assert_eq!(entity_count(&app), 4);
}

#[test]
pub(crate) fn hpgaptol_bridges_two_open_chains_into_one_loop_with_two_gaps() {
    // Two three-sided open rectangles on opposite sides of x = 0, each missing
    // the x = 0 side: chain A free ends (0,0)/(0,10), chain B free ends
    // (0,0.3)/(0,10.3). The two nearest gaps (0.3 each) join both chains into one
    // loop: area 100 + 100 = 200, eight vertices, two bridge segments.
    let edges = vec![
        line(1, (0.0, 0.0), (10.0, 0.0)),
        line(2, (10.0, 0.0), (10.0, 10.0)),
        line(3, (10.0, 10.0), (0.0, 10.0)),
        line(4, (0.0, 10.3), (-10.0, 10.3)),
        line(5, (-10.0, 10.3), (-10.0, 0.3)),
        line(6, (-10.0, 0.3), (0.0, 0.3)),
    ];
    let (mut app, mut session) = hatch_app(edges);
    session.set_hpgap_tol(0.5).expect("valid tolerance");
    let outcome = run(&mut app, &mut session, &[1, 2, 3, 4, 5, 6]).expect("both gaps bridge");
    let hatch = the_hatch(&app);
    assert_eq!(hatch.loops().len(), 1, "both chains join into one loop");
    let loop_ = &hatch.loops()[0];
    assert_eq!(
        loop_.points.len(),
        8,
        "six source vertices plus two bridge ends"
    );
    for (actual, expected) in loop_.points.iter().zip([
        [0.0, 0.0],
        [10.0, 0.0],
        [10.0, 10.0],
        [0.0, 10.0],
        [0.0, 10.3],
        [-10.0, 10.3],
        [-10.0, 0.3],
        [0.0, 0.3],
    ]) {
        assert_point(*actual, expected);
    }
    assert_eq!(loop_.bulges, vec![0.0; 8]);
    let area = exact_area(&loop_.points, &loop_.bulges);
    assert!(
        (area - 200.0).abs() < 1e-9,
        "the two bridged rectangles enclose 200 square units, got {area}"
    );
    let gap = diagnostic(&outcome, "hatch.gap_bridged").expect("gap diagnostic");
    assert!(
        gap.message.contains("2 open endpoint gap(s)"),
        "{}",
        gap.message
    );
    assert!(gap.message.contains("HPGAPTOL 0.5"), "{}", gap.message);
    let assoc = hatch.assoc().expect("association");
    assert_eq!(
        assoc.paths()[0].boundaries,
        vec![
            EntityId(1),
            EntityId(2),
            EntityId(3),
            EntityId(4),
            EntityId(5),
            EntityId(6)
        ]
    );
}

#[test]
pub(crate) fn hpgaptol_arc_chain_gap_keeps_the_exact_bulges() {
    // A circle of radius 5 drawn as two half-circle ARCs where the second arc
    // stops 0.02 rad short: its end is ~0.1 world units from the first arc's
    // start. HPGAPTOL 0.2 bridges the gap with one straight segment; both arcs
    // stay exact bulges (nothing is sampled), and the area is the circle minus
    // the small missing circular segment.
    let edges = vec![
        arc(1, (0.0, 0.0), 5.0, 0.0, PI),
        arc(2, (0.0, 0.0), 5.0, PI, PI - 0.02),
    ];
    let (mut app, mut session) = hatch_app(edges);
    session.set_hpgap_tol(0.2).expect("valid tolerance");
    let outcome = run(&mut app, &mut session, &[1, 2]).expect("the arc chain gap is bridged");
    let hatch = the_hatch(&app);
    assert_eq!(hatch.loops().len(), 1);
    let loop_ = &hatch.loops()[0];
    assert_eq!(
        loop_.points.len(),
        3,
        "one vertex per segment (two arcs + bridge)"
    );
    assert_eq!(loop_.bulges.len(), 3);
    assert!(
        (loop_.bulges[0] - 1.0).abs() < 1e-12,
        "the half-turn arc keeps tan(pi/4) = 1 (got {})",
        loop_.bulges[0]
    );
    assert_eq!(loop_.bulges[2], 0.0, "the bridge is straight");
    let expected_second = ((PI - 0.02) / 4.0).tan();
    assert!(
        (loop_.bulges[1] - expected_second).abs() < 1e-12,
        "the partial arc keeps tan(sweep/4): {} vs {expected_second}",
        loop_.bulges[1]
    );
    assert_point(loop_.points[0], [5.0, 0.0]);
    assert_point(loop_.points[1], [-5.0, 0.0]);
    let expected_area = PI * 25.0 - 12.5 * (0.02 - 0.02_f64.sin());
    let area = exact_area(&loop_.points, &loop_.bulges);
    assert!(
        (area - expected_area).abs() < 1e-9,
        "bridged arc area {area} vs {expected_area}"
    );
    let filled = filled_area(hatch);
    assert!(
        (filled - expected_area).abs() < 0.2,
        "filled area {filled} vs {expected_area}"
    );
    let gap = diagnostic(&outcome, "hatch.gap_bridged").expect("gap diagnostic");
    assert!(
        gap.message.contains("1 open endpoint gap(s)"),
        "{}",
        gap.message
    );
    let assoc = hatch.assoc().expect("association");
    assert_eq!(
        assoc.paths()[0].boundaries,
        vec![EntityId(1), EntityId(2)],
        "the bridge adds no source entity"
    );
}

#[test]
pub(crate) fn hpgaptol_greedy_nearest_matching_uses_each_free_endpoint_once() {
    // Chain A is three sides of [0,10]² with free ends p=(0,0) and q=(0,10).
    // LINE 4 is a free segment (0.2,10)-(0.4,10): r is 0.2 from q, s is 0.4 from
    // q, and r/s are 0.2 apart. The greedy nearest-gap order (ties by ascending
    // node-index pair) accepts q–r first, so r and q are used; the r–s and q–s
    // candidates are then skipped. p and s keep the merged chain open, so the
    // command refuses naming four unconsumed source edges — no guess is made.
    let edges = vec![
        line(1, (0.0, 0.0), (10.0, 0.0)),
        line(2, (10.0, 0.0), (10.0, 10.0)),
        line(3, (10.0, 10.0), (0.0, 10.0)),
        line(4, (0.2, 10.0), (0.4, 10.0)),
    ];
    let (mut app, mut session) = hatch_app(edges);
    session.set_hpgap_tol(0.5).expect("valid tolerance");
    refuses(
        &mut app,
        &mut session,
        &[1, 2, 3, 4],
        &[
            "hatch.boundary_open",
            "4 unconsumed of 4 selected",
            "HPGAPTOL is 0.5",
        ],
    );
    assert_eq!(entity_count(&app), 4, "a refused bridge writes nothing");
}

#[test]
pub(crate) fn hpgaptol_bridge_that_makes_the_loop_self_intersect_is_refused_with_zero_writes() {
    // The open chain's free ends (0,0) and (1,1) are sqrt(2) apart (bridged at
    // HPGAPTOL 2), but the straight bridge (1,1)->(0,0) crosses the interior
    // vertical edge x = 0.5 (y 0.25..10) at (0.5, 0.5). The creation validator
    // refuses the self-intersecting loop by name; nothing is repaired or written.
    let edges = vec![
        line(1, (0.0, 0.0), (10.0, 0.0)),
        line(2, (10.0, 0.0), (10.0, 10.0)),
        line(3, (10.0, 10.0), (0.5, 10.0)),
        line(4, (0.5, 10.0), (0.5, 0.25)),
        line(5, (0.5, 0.25), (1.0, 1.0)),
    ];
    let (mut app, mut session) = hatch_app(edges);
    session.set_hpgap_tol(2.0).expect("valid tolerance");
    refuses(
        &mut app,
        &mut session,
        &[1, 2, 3, 4, 5],
        &[
            "HATCH boundary rejected",
            "hatch boundary loop is self-intersecting",
        ],
    );
    assert_eq!(entity_count(&app), 5, "only the five source LINEs exist");
}

#[test]
pub(crate) fn hpgaptol_point_discovery_bridges_a_gap_and_zero_leaves_it_undiscovered() {
    // HPGAPTOL 0.5: HATCHPOINT discovers the bridged rectangle around (5,5).
    let (mut app, mut session) = hatch_app(gapped_square(0.2));
    session.set_hpgap_tol(0.5).expect("valid tolerance");
    let outcome = run_point(&mut app, &mut session, p3(5.0, 5.0, 0.0))
        .expect("the bridged rectangle contains the seed");
    let hatch = the_hatch(&app);
    assert_eq!(hatch.loops().len(), 1);
    let loop_ = &hatch.loops()[0];
    assert_eq!(loop_.points.len(), 5);
    let area = exact_area(&loop_.points, &loop_.bulges);
    assert!((area - 100.0).abs() < 1e-12, "bridged point area {area}");
    let boundary = diagnostic(&outcome, "hatch.point_boundary").expect("point boundary summary");
    assert!(
        boundary.message.contains("4 LINE/ARC edge(s)"),
        "{}",
        boundary.message
    );
    let gap = diagnostic(&outcome, "hatch.gap_bridged").expect("gap diagnostic");
    assert!(
        gap.message.contains("1 open endpoint gap(s)"),
        "{}",
        gap.message
    );
    assert!(gap.message.contains("HPGAPTOL 0.5"), "{}", gap.message);
    let assoc = hatch.assoc().expect("association");
    assert_eq!(
        assoc.paths()[0].boundaries,
        vec![EntityId(1), EntityId(2), EntityId(3), EntityId(4)]
    );

    // HPGAPTOL 0 (the default): the same open chain bounds no face, so the pick
    // is the existing `hatch.boundary_not_found` refusal and writes nothing.
    let (mut app, mut session) = hatch_app(gapped_square(0.2));
    assert_point_refused(
        &mut app,
        &mut session,
        p3(5.0, 5.0, 0.0),
        "hatch.boundary_not_found",
    );

    // A gap larger than the tolerance is not bridged either: 0.5 < 0.75.
    let (mut app, mut session) = hatch_app(gapped_square(0.75));
    session.set_hpgap_tol(0.5).expect("valid tolerance");
    assert_point_refused(
        &mut app,
        &mut session,
        p3(5.0, 5.0, 0.0),
        "hatch.boundary_not_found",
    );
}

#[test]
pub(crate) fn hpgaptol_pick_points_hatch_payload_bridges_a_gap() {
    let (mut app, mut session) = hatch_app(gapped_square(0.2));
    session.set_hpgap_tol(0.5).expect("valid tolerance");
    let outcome = run_pick_points(&mut app, &mut session, p3(5.0, 5.0, 0.0))
        .expect("HATCH Pick points bridges the gap");
    assert_eq!(outcome.objects.len(), 1);
    let hatch = the_hatch(&app);
    assert_eq!(hatch.loops().len(), 1);
    let loop_ = &hatch.loops()[0];
    assert_eq!(loop_.points.len(), 5);
    let area = exact_area(&loop_.points, &loop_.bulges);
    assert!((area - 100.0).abs() < 1e-12, "pick-point area {area}");
    assert!(
        diagnostic(&outcome, "hatch.points_boundary").is_some(),
        "the pick-points boundary summary is still emitted: {:?}",
        outcome.diagnostics
    );
    let gap = diagnostic(&outcome, "hatch.gap_bridged").expect("gap diagnostic");
    assert!(
        gap.message.contains("1 open endpoint gap(s)"),
        "{}",
        gap.message
    );
    assert!(gap.message.contains("HPGAPTOL 0.5"), "{}", gap.message);
    let assoc = hatch.assoc().expect("association");
    assert_eq!(
        assoc.paths()[0].boundaries,
        vec![EntityId(1), EntityId(2), EntityId(3), EntityId(4)]
    );
}

#[test]
pub(crate) fn hpgaptol_does_not_bridge_a_gap_already_within_the_stitching_tolerance() {
    // 5e-7 is below the absolute 1e-6 stitching tolerance: the endpoints are one
    // node, the chain closes with its four own vertices, and no bridge is
    // counted or reported even though HPGAPTOL is 0.5.
    let (mut app, mut session) = hatch_app(gapped_square(5e-7));
    session.set_hpgap_tol(0.5).expect("valid tolerance");
    let outcome = run(&mut app, &mut session, &[1, 2, 3, 4])
        .expect("a sub-tolerance gap closes without a bridge");
    let hatch = the_hatch(&app);
    assert_eq!(hatch.loops().len(), 1);
    assert_eq!(
        hatch.loops()[0].points.len(),
        4,
        "no extra bridge vertex for an already-joined endpoint"
    );
    assert!(
        diagnostic(&outcome, "hatch.gap_bridged").is_none(),
        "an already-joined endpoint is not a gap: {:?}",
        outcome.diagnostics
    );
}

#[test]
pub(crate) fn hpgaptol_degenerate_two_vertex_bridge_is_refused_with_zero_writes() {
    // A single LINE whose two endpoints are 0.2 apart: HPGAPTOL 0.5 pairs them
    // into one bridge, but a line plus the straight bridge back is a two-vertex
    // zero-area loop. The plane resolution refuses it by name
    // (`hatch.boundary_degenerate`) before any write; no bridge entity exists.
    let edges = vec![line(1, (0.0, 0.0), (0.2, 0.0))];
    let (mut app, mut session) = hatch_app(edges);
    session.set_hpgap_tol(0.5).expect("valid tolerance");
    refuses(
        &mut app,
        &mut session,
        &[1],
        &["hatch.boundary_degenerate", "enclose no area", "2 edge(s)"],
    );
    assert_eq!(entity_count(&app), 1, "the source LINE is untouched");
}
