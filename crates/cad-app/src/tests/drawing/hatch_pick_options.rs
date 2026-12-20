//! HATCH **Pick points** creation-time boundary options contract tests.
//!
//! Pins the P0 boundary set, Remove boundaries (`excluded`) and Add boundaries
//! (`additions`) behaviour on the one `HatchPoints` resolve/create pipeline:
//! discovered candidates carry source entity ids, a boundary set filters the
//! pick-point sources (never Select Objects, never a whole-drawing fallback),
//! removal excludes sources **before** re-discovery (source entities retained),
//! additions merge whole closed loops, and invalid refs/conflicts refuse by name
//! with no transaction.

#![allow(unused_imports, unused_macros)]
use super::*;

use crate::command_id::hatch::HatchPickOption;
use cad_domain::InstancePath;

use super::hatch::{circle, entity_count, filled_area, square, the_hatch, undo_depth};
use super::hatch_internal_point::{line_rectangle, point_app};
use crate::command_id::hatch::HatchPickOptions;
use crate::selection::model_ref;

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn rect_geometry(x0: f64, y0: f64, x1: f64, y1: f64, z: f64) -> SemanticGeometry {
    SemanticGeometry::Polyline {
        points: vec![p3(x0, y0, z), p3(x1, y0, z), p3(x1, y1, z), p3(x0, y1, z)],
        bulges: vec![0.0; 4],
        closed: true,
        width: 0.0,
    }
}

fn open_polyline() -> SemanticGeometry {
    SemanticGeometry::Polyline {
        points: vec![p3(0.0, 0.0, 0.0), p3(2.0, 0.0, 0.0), p3(2.0, 2.0, 0.0)],
        bulges: vec![0.0; 3],
        closed: false,
        width: 0.0,
    }
}

fn nested_fixture() -> Vec<(u128, LayerId, SemanticGeometry)> {
    vec![
        (1, LayerId(0), square(1, 0.0, 10.0, 0.0).1),
        (2, LayerId(0), square(2, 3.0, 7.0, 0.0).1),
    ]
}

fn single_outer() -> Vec<(u128, LayerId, SemanticGeometry)> {
    vec![(1, LayerId(0), square(1, 0.0, 10.0, 0.0).1)]
}

fn refs(ids: &[u128]) -> Vec<SelectionRef> {
    ids.iter()
        .map(|id| model_ref(DocumentId(1), EntityId(*id)))
        .collect()
}

fn options(
    boundary_set: Option<&[u128]>,
    excluded: &[u128],
    additions: &[u128],
) -> HatchPickOptions {
    HatchPickOptions {
        boundary_set: boundary_set.map(refs),
        excluded: refs(excluded),
        additions: refs(additions),
    }
}

fn run_options(
    app: &mut Application,
    session: &mut SessionState,
    seeds: &[Point3],
    options: HatchPickOptions,
) -> CadResult<CommandOutcome> {
    execute(
        app,
        session,
        CommandId::Hatch,
        CommandPayload::HatchPoints {
            seeds: seeds.to_vec(),
            options,
        },
    )
}

fn has_diagnostic(outcome: &CommandOutcome, code: &str) -> bool {
    outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == code)
}

fn assert_options_refused(
    app: &mut Application,
    session: &mut SessionState,
    seeds: &[Point3],
    options: HatchPickOptions,
    needle: &str,
) -> CadError {
    let before = revision(app);
    let depth = undo_depth(app);
    let count = entity_count(app);
    let error = run_options(app, session, seeds, options).expect_err("the command must refuse");
    let text = format!("{error:?}");
    assert!(text.contains(needle), "expected {needle:?} in {text}");
    assert_eq!(revision(app), before, "a refusal must not write");
    assert_eq!(
        undo_depth(app),
        depth,
        "a refusal must not open a transaction"
    );
    assert_eq!(entity_count(app), count, "a refusal must not insert");
    error
}

// ---------------------------------------------------------------------------
// Boundary set
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn boundary_set_limits_pick_points_to_the_named_sources() {
    // Outer 0..10 (id 1) with an inner 3..7 (id 2); the seed sits in the annulus.
    let seed = p3(1.0, 1.0, 0.0);

    // Default: whole drawing = outer + island.
    let (mut app, mut session) = point_app(nested_fixture());
    run_options(&mut app, &mut session, &[seed], HatchPickOptions::default())
        .expect("default discovery succeeds");
    assert_eq!(the_hatch(&app).loops().len(), 2);
    assert!((filled_area(the_hatch(&app)) - 84.0).abs() < 1e-6);

    // The set to the outer entity alone drops the island: the island is outside
    // the named boundary set, not silently read from the whole drawing.
    let (mut app, mut session) = point_app(nested_fixture());
    let out = run_options(
        &mut app,
        &mut session,
        &[seed],
        options(Some(&[1]), &[], &[]),
    )
    .expect("the boundary set succeeds");
    let hatch = the_hatch(&app);
    assert_eq!(hatch.loops().len(), 1, "one named candidate");
    assert!((filled_area(hatch) - 100.0).abs() < 1e-6, "outer area only");
    assert!(has_diagnostic(&out, "hatch.points_boundary_set"));
    assert_eq!(entity_count(&app), 3, "outer + island retained, plus hatch");
    assert_eq!(undo_depth(&app), 1, "one undo step");

    // A set that does not contain the seed cannot widen: shared no-boundary
    // refusal, nothing written.
    let (mut app, mut session) = point_app(nested_fixture());
    assert_options_refused(
        &mut app,
        &mut session,
        &[seed],
        options(Some(&[2]), &[], &[]),
        "hatch.boundary_not_found",
    );

    // Both entities in the set behave like the whole-drawing default.
    let (mut app, mut session) = point_app(nested_fixture());
    run_options(
        &mut app,
        &mut session,
        &[seed],
        options(Some(&[1, 2]), &[], &[]),
    )
    .expect("both named candidates succeed");
    let hatch = the_hatch(&app);
    assert_eq!(hatch.loops().len(), 2);
    assert!((filled_area(hatch) - 84.0).abs() < 1e-6);
}

#[test]
pub(crate) fn boundary_set_filters_line_edge_faces_by_source() {
    let mut entities = line_rectangle(1, 0.0, 10.0); // ids 1..=4
    entities.extend(line_rectangle(5, 3.0, 7.0)); // ids 5..=8
    let seed = p3(1.0, 1.0, 0.0);

    // Default walks both rectangles: outer face + island face.
    let (mut app, mut session) = point_app(entities.clone());
    run_options(&mut app, &mut session, &[seed], HatchPickOptions::default())
        .expect("default line discovery succeeds");
    assert_eq!(the_hatch(&app).loops().len(), 2);
    assert!((filled_area(the_hatch(&app)) - 84.0).abs() < 1e-6);

    // Boundary set = the four outer LINE edges only: the face walk never sees
    // the island edges, so the face carries no island.
    let (mut app, mut session) = point_app(entities.clone());
    run_options(
        &mut app,
        &mut session,
        &[seed],
        options(Some(&[1, 2, 3, 4]), &[], &[]),
    )
    .expect("outer edges alone close one face");
    assert_eq!(the_hatch(&app).loops().len(), 1);
    assert!((filled_area(the_hatch(&app)) - 100.0).abs() < 1e-6);

    // Dropping one outer edge from the set leaves no closed face at all.
    let (mut app, mut session) = point_app(entities);
    assert_options_refused(
        &mut app,
        &mut session,
        &[seed],
        options(Some(&[1, 2, 3]), &[], &[]),
        "hatch.boundary_not_found",
    );
}

// ---------------------------------------------------------------------------
// Remove boundaries: exclude sources, re-discover, retain entities
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn removing_an_island_rediscovers_the_boundary_and_grows_the_area() {
    let (mut app, mut session) = point_app(nested_fixture());
    let before = revision(&app);
    let out = run_options(
        &mut app,
        &mut session,
        &[p3(1.0, 1.0, 0.0)],
        options(None, &[2], &[]),
    )
    .expect("removing the island succeeds");
    let hatch = the_hatch(&app);
    assert_eq!(hatch.loops().len(), 1, "the island loop is gone");
    let area = filled_area(hatch);
    assert!(
        (area - 100.0).abs() < 1e-6,
        "area grew from 84 to 100: {area}"
    );
    assert!(has_diagnostic(&out, "hatch.points_removed"));
    // Neither source entity is deleted: outer + island + the new hatch.
    assert_eq!(entity_count(&app), 3, "source entities are retained");
    assert_eq!(undo_depth(&app), 1, "one transaction / one undo step");
    assert_ne!(revision(&app), before);
}

#[test]
pub(crate) fn removing_one_line_edge_drops_the_island_face_by_rediscovery() {
    let mut entities = line_rectangle(1, 0.0, 10.0); // ids 1..=4
    entities.extend(line_rectangle(5, 3.0, 7.0)); // ids 5..=8
    let (mut app, mut session) = point_app(entities);
    run_options(
        &mut app,
        &mut session,
        &[p3(1.0, 1.0, 0.0)],
        options(None, &[5], &[]),
    )
    .expect("excluding one island edge re-discovers the outer face");
    let hatch = the_hatch(&app);
    assert_eq!(hatch.loops().len(), 1, "the broken island closes no face");
    assert!((filled_area(hatch) - 100.0).abs() < 1e-6);
    assert_eq!(entity_count(&app), 9, "eight edges retained plus the hatch");
}

#[test]
pub(crate) fn removing_the_outer_boundary_or_every_closed_boundary_is_refused() {
    // Outer excluded: the island (3..7) does not contain the seed at (1, 1).
    let (mut app, mut session) = point_app(nested_fixture());
    assert_options_refused(
        &mut app,
        &mut session,
        &[p3(1.0, 1.0, 0.0)],
        options(None, &[1], &[]),
        "hatch.boundary_not_found",
    );

    // Every containing boundary excluded: no closed boundary remains.
    let (mut app, mut session) = point_app(single_outer());
    assert_options_refused(
        &mut app,
        &mut session,
        &[p3(1.0, 1.0, 0.0)],
        options(None, &[1], &[]),
        "hatch.boundary_not_found",
    );

    // Excluding one edge of a LINE outer face leaves the face open.
    let (mut app, mut session) = point_app(line_rectangle(1, 0.0, 10.0));
    assert_options_refused(
        &mut app,
        &mut session,
        &[p3(1.0, 1.0, 0.0)],
        options(None, &[1], &[]),
        "hatch.boundary_not_found",
    );
}

// ---------------------------------------------------------------------------
// Add boundaries: merge loops
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn adding_a_new_island_merges_the_loop_and_reduces_the_fill() {
    let fixture = vec![
        (1, LayerId(0), square(1, 0.0, 10.0, 0.0).1),
        (2, LayerId(0), square(2, 4.0, 6.0, 0.0).1),
    ];
    let (mut app, mut session) = point_app(fixture);
    let before = revision(&app);
    // The boundary set keeps discovery on the outer entity; the inner entity is
    // not auto-discovered, and the Add option merges it as a new island loop.
    let out = run_options(
        &mut app,
        &mut session,
        &[p3(1.0, 1.0, 0.0)],
        options(Some(&[1]), &[], &[2]),
    )
    .expect("adding the inner entity succeeds");
    let hatch = the_hatch(&app);
    assert_eq!(hatch.loops().len(), 2, "outer plus the added island");
    let area = filled_area(hatch);
    assert!((area - 96.0).abs() < 1e-6, "100 - 4 island area: {area}");
    assert!(has_diagnostic(&out, "hatch.points_added"));
    assert_eq!(entity_count(&app), 3, "outer + added shape + hatch");
    assert_eq!(undo_depth(&app), 1);
    assert_ne!(revision(&app), before);
}

#[test]
pub(crate) fn adding_a_new_outer_frame_becomes_the_outermost_loop() {
    let fixture = vec![
        (1, LayerId(0), square(1, 0.0, 10.0, 0.0).1),
        (2, LayerId(0), rect_geometry(-5.0, -5.0, 15.0, 15.0, 0.0)),
    ];
    let (mut app, mut session) = point_app(fixture);
    let out = run_options(
        &mut app,
        &mut session,
        &[p3(1.0, 1.0, 0.0)],
        options(None, &[], &[2]),
    )
    .expect("adding an enclosing frame succeeds");
    let hatch = the_hatch(&app);
    assert_eq!(hatch.loops().len(), 2, "old outer plus the added frame");
    let area = filled_area(hatch);
    assert!(
        (area - 300.0).abs() < 1e-6,
        "even-odd fill of 20x20 frame minus 10x10: {area}"
    );
    assert!(has_diagnostic(&out, "hatch.points_added"));
}

#[test]
pub(crate) fn additions_merge_after_the_boundary_set_filtered_discovery() {
    // Fixed combined rule: the boundary set restricts only discovery; an
    // addition does not have to be named in the boundary set.
    let (mut app, mut session) = point_app(nested_fixture());
    let out = run_options(
        &mut app,
        &mut session,
        &[p3(1.0, 1.0, 0.0)],
        options(Some(&[1]), &[], &[2]),
    )
    .expect("discovery sees only id 1, then id 2 is added explicitly");
    let hatch = the_hatch(&app);
    assert_eq!(
        hatch.loops().len(),
        2,
        "outer from discovery + added island"
    );
    assert!((filled_area(hatch) - 84.0).abs() < 1e-6);
    assert!(has_diagnostic(&out, "hatch.points_boundary_set"));
    assert!(has_diagnostic(&out, "hatch.points_added"));
}

// ---------------------------------------------------------------------------
// Conflicts and invalid refs
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn conflicting_additions_are_named_refusals_that_write_nothing() {
    // Adding an entity that is already in the boundary definition.
    let (mut app, mut session) = point_app(single_outer());
    assert_options_refused(
        &mut app,
        &mut session,
        &[p3(1.0, 1.0, 0.0)],
        options(None, &[], &[1]),
        "hatch.add_conflict",
    );

    // Adding an entity that is also excluded.
    let (mut app, mut session) = point_app(nested_fixture());
    assert_options_refused(
        &mut app,
        &mut session,
        &[p3(1.0, 1.0, 0.0)],
        options(None, &[2], &[2]),
        "hatch.add_conflict",
    );

    // Two added entities with the same loop duplicate the boundary definition.
    let duplicate = vec![
        (1, LayerId(0), square(1, 0.0, 10.0, 0.0).1),
        (2, LayerId(0), square(2, 4.0, 6.0, 0.0).1),
        (3, LayerId(0), square(3, 4.0, 6.0, 0.0).1),
    ];
    let (mut app, mut session) = point_app(duplicate);
    assert_options_refused(
        &mut app,
        &mut session,
        &[p3(1.0, 1.0, 0.0)],
        options(None, &[], &[2, 3]),
        "hatch.add_conflict",
    );

    // A crossing addition is refused by the shared creation-path validator.
    let crossing = vec![
        (1, LayerId(0), square(1, 0.0, 10.0, 0.0).1),
        (2, LayerId(0), rect_geometry(5.0, 5.0, 15.0, 15.0, 0.0)),
    ];
    let (mut app, mut session) = point_app(crossing);
    assert_options_refused(
        &mut app,
        &mut session,
        &[p3(1.0, 1.0, 0.0)],
        options(None, &[], &[2]),
        "HATCH boundary rejected",
    );
}

#[test]
pub(crate) fn invalid_boundary_option_refs_are_named_refusals_that_write_nothing() {
    let fixture = vec![
        (1, LayerId(0), square(1, 0.0, 10.0, 0.0).1),
        (2, LayerId(0), open_polyline()),
        (3, LayerId(0), rect_geometry(0.0, 0.0, 2.0, 2.0, 5.0)),
    ];
    let seed = p3(1.0, 1.0, 0.0);

    // Boundary set: empty is refused and never widened.
    let (mut app, mut session) = point_app(fixture.clone());
    assert_options_refused(
        &mut app,
        &mut session,
        &[seed],
        options(Some(&[]), &[], &[]),
        "hatch.set_empty",
    );

    // Boundary set: missing entity, open polyline, off-plane shape, foreign
    // document and block-instance member are all `set_not_candidate`.
    for bad in [
        model_ref(DocumentId(1), EntityId(999)),
        model_ref(DocumentId(1), EntityId(2)),
        model_ref(DocumentId(1), EntityId(3)),
        model_ref(DocumentId(2), EntityId(1)),
        SelectionRef {
            document: DocumentId(1),
            entity: EntityId(1),
            instance: InstancePath(vec![EntityId(1)]),
            sub_element: None,
        },
    ] {
        let (mut app, mut session) = point_app(fixture.clone());
        assert_options_refused(
            &mut app,
            &mut session,
            &[seed],
            HatchPickOptions {
                boundary_set: Some(vec![bad]),
                excluded: Vec::new(),
                additions: Vec::new(),
            },
            "hatch.set_not_candidate",
        );
    }

    // Excluded: missing entity and a non-source kind.
    for bad in [
        model_ref(DocumentId(1), EntityId(999)),
        model_ref(DocumentId(1), EntityId(2)),
    ] {
        let (mut app, mut session) = point_app(fixture.clone());
        assert_options_refused(
            &mut app,
            &mut session,
            &[seed],
            HatchPickOptions {
                boundary_set: None,
                excluded: vec![bad],
                additions: Vec::new(),
            },
            "hatch.remove_not_candidate",
        );
    }

    // Additions take whole closed shapes only: missing, open polyline, off-plane.
    for bad in [
        model_ref(DocumentId(1), EntityId(999)),
        model_ref(DocumentId(1), EntityId(2)),
        model_ref(DocumentId(1), EntityId(3)),
    ] {
        let (mut app, mut session) = point_app(fixture.clone());
        assert_options_refused(
            &mut app,
            &mut session,
            &[seed],
            HatchPickOptions {
                boundary_set: None,
                excluded: Vec::new(),
                additions: vec![bad],
            },
            "hatch.add_not_candidate",
        );
    }
}

// ---------------------------------------------------------------------------
// Interactive capture: DrawTool option state → DrawIntent::HatchPoints
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn hatch_pick_capture_options_serialize_into_the_intent_and_refuse_by_name() {
    use crate::draw_tool::{DrawIntent, DrawTool, DrawToolKind};

    let mut tool = DrawTool::new(DrawToolKind::HatchPick, 0);
    assert_eq!(
        tool.hatch_pick_options()
            .expect("HatchPick owns boundary options")
            .counts(),
        crate::command_id::hatch::HatchPickOptionCounts::default(),
        "fresh capture = whole-drawing discovery, nothing removed or added"
    );
    tool.push_point(p3(1.0, 1.0, 0.0)).unwrap();

    // Boundary Set replaces the set and collapses duplicate refs.
    tool.apply_hatch_pick_option(HatchPickOption::BoundarySet, refs(&[1, 2, 2]))
        .expect("non-empty selection sets the boundary");
    assert_eq!(
        tool.hatch_pick_options().unwrap().counts().boundary_set,
        Some(2),
        "distinct boundary-set entities, not raw ref count"
    );
    tool.apply_hatch_pick_option(HatchPickOption::BoundarySet, refs(&[3]))
        .expect("a second Boundary Set replaces the first");
    assert_eq!(
        tool.hatch_pick_options().unwrap().boundary_set,
        Some(refs(&[3])),
        "replace, not append"
    );

    // Remove / Add append unique refs in selection order.
    tool.apply_hatch_pick_option(HatchPickOption::RemoveBoundaries, refs(&[2]))
        .expect("Remove appends");
    tool.apply_hatch_pick_option(HatchPickOption::RemoveBoundaries, refs(&[2, 3]))
        .expect("Remove dedupes the repeated ref");
    tool.apply_hatch_pick_option(HatchPickOption::AddBoundaries, refs(&[4]))
        .expect("Add appends");
    tool.apply_hatch_pick_option(HatchPickOption::AddBoundaries, refs(&[4]))
        .expect("Add dedupes the repeated ref");
    let counts = tool.hatch_pick_options().unwrap().counts();
    assert_eq!(counts.boundary_set, Some(1));
    assert_eq!(counts.removed, 2);
    assert_eq!(counts.added, 1);

    // The confirmed capture serializes the options exactly onto the intent.
    match tool.intent().expect("one seed + options is a valid intent") {
        DrawIntent::HatchPoints { seeds, options } => {
            assert_eq!(seeds, vec![p3(1.0, 1.0, 0.0)]);
            assert_eq!(options.boundary_set, Some(refs(&[3])));
            assert_eq!(options.excluded, refs(&[2, 3]));
            assert_eq!(options.additions, refs(&[4]));
        }
        other => panic!("expected HatchPoints, got {other:?}"),
    }

    // Undo still drops only the internal point; the options stay.
    tool.undo_last_point().unwrap();
    assert_eq!(
        tool.hatch_pick_options().unwrap().counts(),
        counts,
        "point undo never drops boundary options"
    );

    // An empty selection is a named refusal that changes nothing.
    for (option, code) in [
        (HatchPickOption::BoundarySet, "hatch.set_empty"),
        (HatchPickOption::RemoveBoundaries, "hatch.remove_empty"),
        (HatchPickOption::AddBoundaries, "hatch.add_empty"),
    ] {
        let error = tool
            .apply_hatch_pick_option(option, Vec::new())
            .expect_err("empty selection refuses");
        assert!(format!("{error:?}").contains(code), "{error:?}");
        assert_eq!(
            tool.hatch_pick_options().unwrap().counts(),
            counts,
            "a refusal leaves the capture options untouched"
        );
    }

    // A non-HatchPick tool refuses the option by name and owns no options.
    let mut line = DrawTool::new(DrawToolKind::Line, 0);
    let error = line
        .apply_hatch_pick_option(HatchPickOption::BoundarySet, refs(&[1]))
        .expect_err("LINE is not HatchPick");
    assert!(
        format!("{error:?}").contains("hatch.pick_not_active"),
        "{error:?}"
    );
    assert!(line.hatch_pick_options().is_none());
}
