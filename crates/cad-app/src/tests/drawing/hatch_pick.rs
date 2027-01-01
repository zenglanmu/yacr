//! HATCH *Pick points* creation contract tests.
//!
//! Pins three things:
//!
//! * the `HatchPick` capture is **one or more** internal points (`AtLeast(1)`)
//!   on the **same** `CommandId::Hatch` (no selection, Enter applies);
//! * `create_hatch_from_points` reuses the HATCHPOINT discovery pipeline, so a
//!   one-seed payload produces a **field-for-field identical** hatch;
//! * the multi-seed payload already merges loop sets into one hatch, and every
//!   refusal (`hatch.points*` plus the shared `hatch.boundary_*` codes) changes
//!   nothing and opens no transaction.

#![allow(unused_imports, unused_macros)]
use super::*;

use super::hatch::{circle, entity_count, filled_area, square, the_hatch, undo_depth};
use super::hatch_internal_point::{point_app, run_point};

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn run_points(
    app: &mut Application,
    session: &mut SessionState,
    seeds: &[Point3],
) -> CadResult<CommandOutcome> {
    execute(
        app,
        session,
        CommandId::Hatch,
        CommandPayload::HatchPoints {
            seeds: seeds.to_vec(),
            options: crate::command_id::hatch::HatchPickOptions::default(),
        },
    )
}

fn assert_points_refused(
    app: &mut Application,
    session: &mut SessionState,
    seeds: &[Point3],
    needle: &str,
) -> CadError {
    let before = revision(app);
    let depth = undo_depth(app);
    let count = entity_count(app);
    let error = run_points(app, session, seeds).expect_err("the command must refuse");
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

fn hatch_entity(app: &Application) -> &cad_db::DbEntity {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .model_space()
        .iter()
        .find(|entity| matches!(&entity.geometry, SemanticGeometry::Hatch(_)))
        .expect("the drawing holds a hatch entity")
}

fn nested_fixture() -> Vec<(u128, LayerId, SemanticGeometry)> {
    vec![
        (1, LayerId(0), square(0, 0.0, 10.0, 0.0).1),
        (2, LayerId(0), square(1, 3.0, 7.0, 0.0).1),
    ]
}

// ---------------------------------------------------------------------------
// HATCHPOINT parity: same seed and parameters, field-for-field equal hatch
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn one_pick_point_is_field_for_field_the_hatchpoint_hatch() {
    let seed = p3(1.0, 1.0, 0.0);
    let (mut point_app_instance, mut point_session) = point_app(nested_fixture());
    let (mut pick_app, mut pick_session) = point_app(nested_fixture());

    let point_out =
        run_point(&mut point_app_instance, &mut point_session, seed).expect("HATCHPOINT succeeds");
    let pick_out =
        run_points(&mut pick_app, &mut pick_session, &[seed]).expect("HATCH pick points succeeds");

    // The whole HatchGeometry (loops/plane/style/fill/seeds/pattern/display) is
    // the same value: both paths run one discovery and one creation funnel.
    assert_eq!(*the_hatch(&point_app_instance), *the_hatch(&pick_app));
    // The shared summary diagnostic (`drawing.hatch`: loop/edge counts, style and
    // fill) is byte-identical; only the command-specific boundary echo differs.
    let summary = |out: &CommandOutcome| {
        out.diagnostics
            .iter()
            .find(|diagnostic| diagnostic.code == "drawing.hatch")
            .cloned()
    };
    assert_eq!(summary(&point_out), summary(&pick_out));
    assert!(point_out
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "hatch.point_boundary"));
    assert!(pick_out
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "hatch.points_boundary"));
    let area_delta =
        (filled_area(the_hatch(&point_app_instance)) - filled_area(the_hatch(&pick_app))).abs();
    assert!(
        area_delta < 1e-9,
        "the derived fill differs by {area_delta}"
    );
    // The committed entity metadata and the transaction shape agree too.
    let left = hatch_entity(&point_app_instance);
    let right = hatch_entity(&pick_app);
    assert_eq!(left.object.type_key, right.object.type_key);
    assert_eq!(left.layer, right.layer);
    assert_eq!(left.space, right.space);
    assert_eq!(left.draw_order, right.draw_order);
    assert_eq!(revision(&point_app_instance), revision(&pick_app));
    assert_eq!(undo_depth(&point_app_instance), undo_depth(&pick_app));
    assert_eq!(entity_count(&point_app_instance), entity_count(&pick_app));
}

#[test]
pub(crate) fn the_pick_points_payload_stores_the_projected_seed() {
    let (mut app, mut session) = point_app(vec![(1, LayerId(0), square(0, 0.0, 10.0, 0.0).1)]);
    run_points(&mut app, &mut session, &[p3(1.0, 1.0, 0.0)]).expect("HATCH pick points succeeds");
    assert_eq!(the_hatch(&app).seeds(), &[[1.0, 1.0]]);
}

// ---------------------------------------------------------------------------
// Multi-seed payload: one hatch for the union, duplicates collapsed
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn two_internal_points_union_into_one_hatch_and_one_undo_step() {
    let (mut app, mut session) = point_app(vec![
        (1, LayerId(0), square(0, 0.0, 4.0, 0.0).1),
        (2, LayerId(0), square(1, 10.0, 14.0, 0.0).1),
    ]);
    let out = run_points(
        &mut app,
        &mut session,
        &[p3(2.0, 2.0, 0.0), p3(12.0, 12.0, 0.0)],
    )
    .expect("HATCH pick points succeeds");
    assert_eq!(out.objects.len(), 1, "one hatch entity");
    let hatch = the_hatch(&app);
    assert_eq!(hatch.loops().len(), 2, "one outer loop per region");
    assert_eq!(hatch.seeds(), &[[2.0, 2.0], [12.0, 12.0]]);
    let area = filled_area(hatch);
    assert!((area - 32.0).abs() < 1e-6, "16 + 16, got {area}");
    assert_eq!(
        entity_count(&app),
        3,
        "two retained boundaries plus the hatch"
    );
    assert_eq!(undo_depth(&app), 1, "one undo step");
}

#[test]
pub(crate) fn picking_the_same_region_twice_is_one_boundary_not_a_duplicate() {
    let (mut app, mut session) = point_app(nested_fixture());
    run_points(
        &mut app,
        &mut session,
        &[p3(1.0, 1.0, 0.0), p3(2.0, 2.0, 0.0)],
    )
    .expect("the duplicate seed is collapsed into the same loop set");
    let hatch = the_hatch(&app);
    assert_eq!(
        hatch.loops().len(),
        2,
        "outer plus island, no duplicate ring"
    );
    assert_eq!(hatch.seeds().len(), 2, "both picked seeds are retained");
    assert!((filled_area(hatch) - 84.0).abs() < 1e-6, "100 - 16");
}

// ---------------------------------------------------------------------------
// Capture shape: one internal point is the minimum, more accumulate, Enter
// applies; no selection is involved
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn hatchpick_is_the_hatch_command_with_one_or_more_internal_points() {
    let mut tool = DrawTool::new(DrawToolKind::HatchPick, 0);
    assert_eq!(tool.kind().key(), "hatchpick");
    assert_eq!(tool.kind().label(), "HATCHPICK");
    assert_eq!(tool.kind().command(), CommandId::Hatch);
    assert_eq!(
        tool.kind().arity(),
        PointArity::AtLeast(1),
        "the pick-points form is open-ended with a one-point minimum"
    );
    assert!(!tool.kind().requires_selection());
    assert_eq!(tool.kind().picked_step_count(), 0);
    assert_eq!(tool.remaining(), Some(1));
    assert!(!tool.is_ready(), "no seed captured yet");

    tool.push_point(p3(2.0, 3.0, 0.0)).unwrap();
    assert!(tool.is_ready(), "one point, no selection requirement");
    assert_eq!(
        tool.remaining(),
        None,
        "an open-ended capture reports no fixed complement"
    );
    assert_eq!(
        tool.intent().unwrap(),
        DrawIntent::HatchPoints {
            seeds: vec![p3(2.0, 3.0, 0.0)],
            options: crate::command_id::hatch::HatchPickOptions::default(),
        }
    );

    // A second point is accepted and accumulates in pick order: the payload
    // already carries N seeds, and the command merges their loop sets.
    tool.push_point(p3(9.0, 9.0, 0.0)).unwrap();
    assert_eq!(
        tool.intent().unwrap(),
        DrawIntent::HatchPoints {
            seeds: vec![p3(2.0, 3.0, 0.0), p3(9.0, 9.0, 0.0)],
            options: crate::command_id::hatch::HatchPickOptions::default(),
        }
    );

    // Esc (a dropped capture) is the host's cancel path; the tool itself has no
    // state to undo, so the contract here is only the captured run.
    assert_eq!(tool.points().len(), 2);
}

#[test]
pub(crate) fn hatchpick_round_trips_its_machine_key() {
    assert_eq!(
        DrawToolKind::from_key("hatchpick"),
        Some(DrawToolKind::HatchPick)
    );
    assert_eq!(
        DrawToolKind::from_label("HATCHPICK"),
        Some(DrawToolKind::HatchPick)
    );
    assert_eq!(
        DrawToolKind::from_index(DrawToolKind::HatchPick.index() as i32),
        Some(DrawToolKind::HatchPick)
    );
    // Later tools (SLICE, then 3DALIGN) append after HATCHPICK; every earlier
    // index stays put.
    assert_eq!(
        DrawToolKind::Slice,
        DrawToolKind::ALL[DrawToolKind::ALL.len() - 2],
        "SLICE stays one slot before the later 3DALIGN so every index stays stable"
    );
    assert_eq!(
        DrawToolKind::Align3D,
        DrawToolKind::ALL[DrawToolKind::ALL.len() - 1],
        "3DALIGN is appended last so every pre-existing index stays stable"
    );
    assert!(
        DrawToolKind::HatchPick.index() < DrawToolKind::Slice.index(),
        "HATCHPICK keeps its index ahead of the later SLICE tool"
    );
    assert!(
        DrawToolKind::Slice.index() < DrawToolKind::Align3D.index(),
        "3DALIGN follows SLICE in the appended tail"
    );
}

// ---------------------------------------------------------------------------
// Refusals: stable codes, no transaction
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn an_empty_seed_list_is_refused_by_name() {
    let (mut app, mut session) = point_app(vec![(1, LayerId(0), square(0, 0.0, 10.0, 0.0).1)]);
    assert_points_refused(&mut app, &mut session, &[], "hatch.points");
}

#[test]
pub(crate) fn a_non_finite_seed_is_refused_before_any_lookup() {
    let (mut app, mut session) = point_app(vec![(1, LayerId(0), square(0, 0.0, 10.0, 0.0).1)]);
    assert_points_refused(
        &mut app,
        &mut session,
        &[p3(f64::NAN, 0.0, 0.0)],
        "hatch.boundary_invalid",
    );
}

#[test]
pub(crate) fn seeds_on_different_elevations_are_refused_as_mixed_plane() {
    let (mut app, mut session) = point_app(vec![
        (1, LayerId(0), square(0, 0.0, 10.0, 0.0).1),
        (2, LayerId(0), square(1, 20.0, 30.0, 5.0).1),
    ]);
    assert_points_refused(
        &mut app,
        &mut session,
        &[p3(1.0, 1.0, 0.0), p3(25.0, 25.0, 5.0)],
        "hatch.points_mixed_plane",
    );
}

#[test]
pub(crate) fn the_shared_pick_refusals_keep_their_stable_codes() {
    // On a candidate boundary.
    let (mut app, mut session) = point_app(vec![(1, LayerId(0), square(0, 0.0, 10.0, 0.0).1)]);
    assert_points_refused(
        &mut app,
        &mut session,
        &[p3(0.0, 5.0, 0.0)],
        "hatch.boundary_on_edge",
    );

    // No visible closed boundary contains the point (the official "a closed
    // boundary could not be determined" case).
    let (mut app, mut session) = point_app(vec![(1, LayerId(0), square(0, 0.0, 10.0, 0.0).1)]);
    assert_points_refused(
        &mut app,
        &mut session,
        &[p3(20.0, 20.0, 0.0)],
        "hatch.boundary_not_found",
    );

    // Two equal-area containing circles.
    let (mut app, mut session) = point_app(vec![
        (1, LayerId(0), circle(1, 0.0, 0.0, 0.0, 5.0).1),
        (2, LayerId(0), circle(2, 0.5, 0.0, 0.0, 5.0).1),
    ]);
    assert_points_refused(
        &mut app,
        &mut session,
        &[p3(0.25, 0.25, 0.0)],
        "hatch.boundary_ambiguous",
    );
}

#[test]
pub(crate) fn paper_space_is_refused_by_name_without_a_transaction() {
    let (mut app, mut session) = point_app(vec![(1, LayerId(0), square(0, 0.0, 10.0, 0.0).1)]);
    session.active_space = SpaceId::Paper(LayoutId(1));
    assert_points_refused(
        &mut app,
        &mut session,
        &[p3(1.0, 1.0, 0.0)],
        "hatch.points_not_model",
    );
}

#[test]
pub(crate) fn pick_points_is_work_only_and_refused_in_viewer_mode() {
    let (mut app, mut session) = point_app(vec![(1, LayerId(0), square(0, 0.0, 10.0, 0.0).1)]);
    session.switch_mode(AppMode::Viewer).unwrap();
    let before = revision(&app);
    let error =
        run_points(&mut app, &mut session, &[p3(5.0, 5.0, 0.0)]).expect_err("Viewer refuses");
    assert!(matches!(error, CadError::PermissionDenied), "{error:?}");
    assert_eq!(revision(&app), before);
}

// ---------------------------------------------------------------------------
// Capture undo: the official `-HATCH` prompt's `Undo` option removes the last
// picked internal point (and only that), and Enter applies the remaining seeds
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn hatchpick_undo_removes_the_last_internal_point_and_keeps_the_rest() {
    let mut tool = DrawTool::new(DrawToolKind::HatchPick, 0);
    tool.push_point(p3(1.0, 2.0, 0.0)).unwrap();
    tool.push_point(p3(5.0, 6.0, 0.0)).unwrap();
    tool.push_point(p3(9.0, 10.0, 0.0)).unwrap();

    tool.undo_last_point()
        .expect("U removes the last internal point");
    assert_eq!(tool.points(), &[p3(1.0, 2.0, 0.0), p3(5.0, 6.0, 0.0)]);
    assert!(tool.is_ready(), "two seeds are still past the minimum");
    // The preview line names the real count and the official option key (the
    // localized chrome sentence lives in the catalogs).
    let line = tool.preview().status_line();
    assert!(line.contains("2 internal point(s) captured"), "{line}");
    assert!(line.contains("U removes the last point"), "{line}");
    assert!(line.contains("Enter applies"), "{line}");
    assert!(line.contains("Esc cancels"), "{line}");
    assert_eq!(
        tool.intent().unwrap(),
        DrawIntent::HatchPoints {
            seeds: vec![p3(1.0, 2.0, 0.0), p3(5.0, 6.0, 0.0)],
            options: crate::command_id::hatch::HatchPickOptions::default(),
        },
        "the committed payload is exactly the remaining seeds, in pick order"
    );

    tool.undo_last_point().unwrap();
    assert_eq!(tool.points(), &[p3(1.0, 2.0, 0.0)]);
}

#[test]
pub(crate) fn hatchpick_undo_down_to_empty_makes_the_capture_unconfirmable_again() {
    let mut tool = DrawTool::new(DrawToolKind::HatchPick, 0);
    tool.push_point(p3(1.0, 2.0, 0.0)).unwrap();
    tool.undo_last_point()
        .expect("the last seed may be removed");
    assert!(tool.points().is_empty());
    assert_eq!(
        tool.remaining(),
        Some(1),
        "the one-point minimum is pending"
    );
    assert!(
        !tool.is_ready(),
        "Enter cannot apply a capture with no seed"
    );
    let line = tool.preview().status_line();
    assert!(line.contains("pick an internal point"), "{line}");
    assert!(
        !line.contains("U removes"),
        "no point exists to remove: {line}"
    );

    let message = match tool.intent() {
        Err(CadError::InvalidInput(message)) => message,
        other => panic!("expected the named minimum refusal, got {other:?}"),
    };
    assert!(
        message.contains("at least 1 point"),
        "the refusal names the minimum: {message}"
    );

    // Nothing is left to remove: the option refuses by name instead of silently
    // succeeding or popping another kind's state.
    let message = match tool.undo_last_point() {
        Err(CadError::InvalidInput(message)) => message,
        other => panic!("expected the named empty-undo refusal, got {other:?}"),
    };
    assert!(
        message.contains("no internal point to remove"),
        "the refusal names the empty capture: {message}"
    );
}

#[test]
pub(crate) fn hatchpick_undo_does_not_touch_kinds_without_a_capture_undo() {
    // The zero-point HATCH form has no captured step at all.
    let mut hatch = DrawTool::new(DrawToolKind::Hatch, 1);
    assert!(matches!(
        hatch.undo_last_point(),
        Err(CadError::InvalidInput(_))
    ));
    // An exact two-point capture keeps its points: only LINE and HATCHPICK have
    // a documented per-step undo.
    let mut circle = DrawTool::new(DrawToolKind::Circle, 0);
    circle.push_point(p3(0.0, 0.0, 0.0)).unwrap();
    circle.push_point(p3(1.0, 0.0, 0.0)).unwrap();
    assert!(matches!(
        circle.undo_last_point(),
        Err(CadError::InvalidInput(_))
    ));
    assert_eq!(circle.points().len(), 2, "a refused undo changes nothing");
}
