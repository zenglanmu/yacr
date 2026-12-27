//! Real-kernel (`solidcore`) `FEATURESUPPRESS`/`FEATUREUNSUPPRESS` geometry:
//! suppression rebuilds the target body from its base `EXTRUDE` through the
//! rows strictly before the first suppressed row, hides the target body, and
//! unsuppressing replays the remaining prefix or the full chain.
//!
//! Fixtures (all real `SolidCoreModeler`/`SolidCoreTessellator` through
//! `common::solid_feature_ops_helpers`):
//! - base + blind cut: `EXTRUDE 20` of a 40 × 30 rectangle (24000) + `EXTRUDECUT
//!   8` of a r = 5 circle at (20, 15, 0) → 24000 − 200π ≈ 23371.681;
//! - base + shell + cut: `SHELLBOX` default +Z opening, wall 2 → 7152; r = 5
//!   blind cut 8 inside the cavity footprint removes only the 2-thick bottom
//!   slab → 7152 − 50π ≈ 6994.920;
//! - base + two disjoint blind cuts: r = 5 depth 8 at (20, 15) and r = 4 depth 5
//!   at (10, 10) → 24000 − 280π ≈ 23120.354.
//!
//! Pinned semantics:
//! - suppressing a downstream row hides the target (`Explicit(0.0)` opacity)
//!   and rebuilds the prefix before the first suppressed row: suppressing the
//!   cut of base+cut leaves 24000; suppressing the cut of base+shell+cut leaves
//!   7152; suppressing the shell leaves the base 24000 (the downstream cut is
//!   skipped too);
//! - unsuppressing a non-base row rebuilds the remaining prefix (24000 − 200π
//!   while the second cut row is still suppressed) or the full chain once no
//!   suppressed row remains; the target opacity stays `Explicit(0.0)` while any
//!   suppressed row remains and returns to `ByLayer` when none does;
//! - suppressing the **base** row stays display-only (the stored B-rep is not
//!   rebuilt and its volume stays 24000 − 200π); releasing it leaves no
//!   suppressed row, and because the chain has a downstream row the full chain
//!   is replayed (only a base-only target restores the display alone);
//! - undo/redo restore the body entity and display state in one step;
//!   `reconcile_suppression` then syncs every row of the target to the target's
//!   opacity (so after a redo of a suppression both rows read suppressed);
//! - a suppressed chain roundtrips through a snapshot reopen; suppressing a
//!   non-base row without a modeler refuses with `solid-modeler` and writes
//!   nothing, while the base row keeps the display-only fallback.
//!
//! **Evidence boundary**: Linux x86-64 contract only (real `solidcore`, no GPU,
//! no window, no carrier). Not visual/pixel/performance evidence.

mod common;

use std::f64::consts::PI;

use cad_app::host::HostController;
use cad_app::{
    live_feature_history, CommandId, CommandPayload, ExtendedCommandId, SelectionSet,
    ToolParameter, ToolValue,
};
use cad_db::FeatureOperation;
use cad_domain::{EntityId, InstancePath, ObjectId, Point3, SelectionRef};
use common::solid_feature_ops_helpers as helper;

/// The four LINE rows of the base 40 × 30 rectangle.
const BASE_LINE_IDS: [u128; 4] = [1, 2, 3, 4];
/// The default `SHELLBOX` wall is 10 % of the 20-thick base extent → 2.
const SHELL_WALL: f64 = 2.0;
/// The blind cut on the shelled box: r = 5 at (20, 15) in the z = 0 plane.
const CUT_RADIUS: f64 = 5.0;
const CUT_CENTER_X: f64 = 20.0;
const CUT_CENTER_Y: f64 = 15.0;
const CUT_DEPTH: f64 = 8.0;

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn profile_refs(controller: &HostController, line_ids: &[u128]) -> Vec<SelectionRef> {
    let document = controller.document_id;
    line_ids
        .iter()
        .map(|id| SelectionRef {
            document,
            entity: EntityId(*id),
            instance: InstancePath::default(),
            sub_element: None,
        })
        .collect()
}

fn select_entities(controller: &mut HostController, ids: &[EntityId]) {
    let document = controller.document_id;
    let refs: Vec<SelectionRef> = ids
        .iter()
        .map(|entity| SelectionRef {
            document,
            entity: *entity,
            instance: InstancePath::default(),
            sub_element: None,
        })
        .collect();
    controller.session.selection = SelectionSet::from_refs(refs);
}

/// Run `EXTRUDE` over the four rectangle lines at `distance` and return the new
/// base body's id.
fn extrude_base(controller: &mut HostController, distance: f64) -> EntityId {
    let refs = profile_refs(controller, &BASE_LINE_IDS);
    controller.session.selection.replace(refs.clone());
    controller
        .session
        .set_tool_parameter(ToolParameter::ExtrudeDistance, ToolValue::Number(distance))
        .expect("a positive extrude distance is legal");
    let outcome = helper::execute(
        controller,
        CommandId::Extended(ExtendedCommandId::Extrude),
        CommandPayload::ProfileRefs(refs),
    )
    .expect("EXTRUDE");
    assert_eq!(outcome.objects.len(), 1, "one new base body");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "extrude.applied"),
        "the extrusion reports success: {:?}",
        outcome.diagnostics
    );
    EntityId(outcome.objects[0].0)
}

fn create_circle_profile(
    controller: &mut HostController,
    center_x: f64,
    center_y: f64,
    radius: f64,
) -> EntityId {
    let outcome = helper::execute(
        controller,
        CommandId::CreateCircle,
        CommandPayload::Points(vec![
            p(center_x, center_y, 0.0),
            p(center_x + radius, center_y, 0.0),
        ]),
    )
    .expect("CIRCLE");
    assert_eq!(outcome.objects.len(), 1, "one circle profile");
    EntityId(outcome.objects[0].0)
}

fn shell_selected(controller: &mut HostController) {
    let outcome = helper::execute(
        controller,
        CommandId::Extended(ExtendedCommandId::Shell),
        CommandPayload::None,
    )
    .expect("SHELLBOX");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "shell.applied"),
        "the shell applies: {:?}",
        outcome.diagnostics
    );
}

/// The base box hollowed out with a wall 2 and the default +Z opening: the
/// cavity extends one wall past the top, so the removed part is
/// (40 − 4) × (30 − 4) × (20 − 2) = 16848 → 7152.
fn shell_volume() -> f64 {
    let base = helper::base_volume();
    let cavity = (helper::RECT_WIDTH - 2.0 * SHELL_WALL)
        * (helper::RECT_HEIGHT - 2.0 * SHELL_WALL)
        * (helper::EXTRUDE_DISTANCE - SHELL_WALL);
    base - cavity
}

/// The shelled box after the blind bottom cut: the circle lies inside the
/// cavity footprint, so only the bottom slab (height = 2) is removed.
fn shell_cut_volume() -> f64 {
    assert!(
        SHELL_WALL < CUT_DEPTH,
        "the fixture assumes a bottom slab thinner than the cut"
    );
    shell_volume() - PI * CUT_RADIUS * CUT_RADIUS * SHELL_WALL
}

fn assert_shell_row(controller: &HostController, body: EntityId, order: u32) {
    let row = controller
        .session
        .feature_history
        .iter()
        .find(|row| row.order == order)
        .unwrap_or_else(|| panic!("no shell row at order {order}"));
    assert_eq!(row.operation, FeatureOperation::Shell);
    assert_eq!(row.target, body);
    assert!(row.inputs.is_empty(), "a shell row records no inputs");
    assert_eq!(row.value, Some(SHELL_WALL), "the shell row keeps the wall");
    assert!(!row.symmetric, "a shell row is not symmetric");
    assert!(!row.suppressed, "the shell row is not suppressed");
}

/// Build the real `EXTRUDE 20` + `SHELLBOX` (wall 2) + blind cut chain and
/// return the controller, the body and the circle profile.
fn base_with_shell_and_cut() -> (HostController, EntityId, EntityId) {
    let mut controller = helper::base_controller();
    let body = extrude_base(&mut controller, helper::EXTRUDE_DISTANCE);
    helper::assert_volume(
        &mut controller,
        body,
        helper::base_volume(),
        "extruded base before SHELLBOX",
    );
    select_entities(&mut controller, &[body]);
    shell_selected(&mut controller);
    helper::assert_volume(&mut controller, body, shell_volume(), "shelled box");
    assert_eq!(controller.session.feature_history.len(), 2);
    assert_shell_row(&controller, body, 1);

    let profile = create_circle_profile(&mut controller, CUT_CENTER_X, CUT_CENTER_Y, CUT_RADIUS);
    select_entities(&mut controller, &[body, profile]);
    let outcome = helper::execute(
        &mut controller,
        CommandId::Extended(ExtendedCommandId::ExtrudeCut),
        CommandPayload::ExtrudeCutDepth(CUT_DEPTH),
    )
    .expect("EXTRUDECUT");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "extrudecut.applied"),
        "the cut applies: {:?}",
        outcome.diagnostics
    );
    helper::assert_volume(
        &mut controller,
        body,
        shell_cut_volume(),
        "shelled box with a bottom cut",
    );
    assert_eq!(controller.session.feature_history.len(), 3);
    helper::assert_base_row(&controller, body, helper::EXTRUDE_DISTANCE);
    assert_shell_row(&controller, body, 1);
    helper::assert_cut_row(&controller, body, profile, CUT_DEPTH, 2);
    (controller, body, profile)
}

#[test]
fn suppressing_the_cut_row_rebuilds_the_base_only_and_unsuppressing_restores_the_cut() {
    let (mut controller, body, profile) = helper::base_with_blind_cut();
    let before_brep = helper::stored_brep(&controller, body);
    let before_revision = helper::revision_of(&controller);
    let before_undo = helper::undo_depth(&controller);

    let outcome = helper::feature_suppress(&mut controller, 1);
    assert_eq!(outcome.objects, vec![ObjectId(body.0)]);
    helper::assert_history_step(
        &controller,
        before_revision,
        before_undo,
        1,
        "FEATURESUPPRESS",
    );
    assert_eq!(
        controller.session.feature_history.len(),
        2,
        "the suppressed row stays in the history"
    );
    helper::assert_base_row(&controller, body, helper::EXTRUDE_DISTANCE);
    helper::assert_cut_row(&controller, body, profile, helper::FIRST_DEPTH, 1);
    assert!(
        controller.session.feature_history[1].suppressed,
        "the cut row is marked suppressed"
    );
    assert!(
        !controller.session.feature_history[0].suppressed,
        "the base row stays active"
    );
    assert!(
        helper::body_is_hidden(&controller, body),
        "suppression hides the target body"
    );
    assert_ne!(
        helper::stored_brep(&controller, body),
        before_brep,
        "suppression rebuilds the body through the prefix before the cut"
    );
    helper::assert_volume(
        &mut controller,
        body,
        helper::base_volume(),
        "the suppressed cut leaves the base extrusion",
    );
    {
        let drawing = &controller.application.workspace.documents[&controller.document_id].drawing;
        let live = live_feature_history(&controller.session, drawing);
        assert_eq!(
            live.len(),
            2,
            "the live history keeps the base and the suppressed cut"
        );
        assert!(live[1].suppressed);
    }

    let before_unsuppress = helper::revision_of(&controller);
    let undo_before_unsuppress = helper::undo_depth(&controller);
    let outcome = helper::feature_unsuppress(&mut controller, 1);
    assert_eq!(outcome.objects, vec![ObjectId(body.0)]);
    helper::assert_history_step(
        &controller,
        before_unsuppress,
        undo_before_unsuppress,
        1,
        "FEATUREUNSUPPRESS",
    );
    assert!(!controller.session.feature_history[1].suppressed);
    helper::assert_cut_row(&controller, body, profile, helper::FIRST_DEPTH, 1);
    assert!(helper::body_is_by_layer(&controller, body));
    helper::assert_volume(
        &mut controller,
        body,
        helper::blind_cut_volume(),
        "unsuppressing rebuilds the full chain and restores the blind cut",
    );
}

#[test]
fn suppressing_rows_of_a_shell_chain_rebuilds_the_prefix_before_the_first_suppressed_row() {
    let (mut controller, body, profile) = base_with_shell_and_cut();

    // Suppress the downstream cut (order 2): prefix = base + shell → 7152.
    let outcome = helper::feature_suppress(&mut controller, 2);
    assert_eq!(outcome.objects, vec![ObjectId(body.0)]);
    assert!(helper::body_is_hidden(&controller, body));
    assert!(controller.session.feature_history[2].suppressed);
    assert!(!controller.session.feature_history[1].suppressed);
    assert!(!controller.session.feature_history[0].suppressed);
    helper::assert_volume(
        &mut controller,
        body,
        shell_volume(),
        "the suppressed cut leaves the shelled box",
    );

    // Unsuppress the cut: the full chain returns.
    helper::feature_unsuppress(&mut controller, 2);
    assert!(!controller.session.feature_history[2].suppressed);
    assert!(helper::body_is_by_layer(&controller, body));
    helper::assert_volume(
        &mut controller,
        body,
        shell_cut_volume(),
        "unsuppressing the cut restores the bottom hole",
    );

    // Suppress the shell (order 1): prefix = base only → 24000; the
    // downstream cut is skipped even though its own flag stays active.
    helper::feature_suppress(&mut controller, 1);
    assert!(controller.session.feature_history[1].suppressed);
    assert!(!controller.session.feature_history[2].suppressed);
    assert!(helper::body_is_hidden(&controller, body));
    helper::assert_volume(
        &mut controller,
        body,
        helper::base_volume(),
        "suppressing the shell leaves the base extrusion",
    );

    // Unsuppress the shell: the full chain returns.
    helper::feature_unsuppress(&mut controller, 1);
    assert!(helper::body_is_by_layer(&controller, body));
    helper::assert_volume(
        &mut controller,
        body,
        shell_cut_volume(),
        "unsuppressing the shell replays the shell and the cut",
    );

    assert_eq!(controller.session.feature_history.len(), 3);
    helper::assert_base_row(&controller, body, helper::EXTRUDE_DISTANCE);
    assert_shell_row(&controller, body, 1);
    helper::assert_cut_row(&controller, body, profile, CUT_DEPTH, 2);
}

#[test]
fn undo_and_redo_restore_the_geometry_display_and_flags() {
    let (mut controller, body, _profile) = helper::base_with_blind_cut();
    helper::feature_suppress(&mut controller, 1);
    helper::assert_volume(
        &mut controller,
        body,
        helper::base_volume(),
        "the suppressed cut leaves the base extrusion",
    );
    assert!(helper::body_is_hidden(&controller, body));

    let before_undo_revision = helper::revision_of(&controller);
    let before_undo_depth = helper::undo_depth(&controller);
    helper::execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    helper::assert_volume(
        &mut controller,
        body,
        helper::blind_cut_volume(),
        "undo restores the blind-cut body",
    );
    assert!(helper::body_is_by_layer(&controller, body));
    assert!(!controller.session.feature_history[0].suppressed);
    assert!(!controller.session.feature_history[1].suppressed);
    assert_eq!(
        helper::revision_of(&controller).0,
        before_undo_revision.0 + 1,
        "undo bumps the revision once"
    );
    assert_eq!(
        helper::undo_depth(&controller),
        before_undo_depth - 1,
        "undo pops the suppression step"
    );

    helper::execute(&mut controller, CommandId::Redo, CommandPayload::None).expect("REDO");
    helper::assert_volume(
        &mut controller,
        body,
        helper::base_volume(),
        "redo restores the rebuilt base body",
    );
    assert!(helper::body_is_hidden(&controller, body));
    // `reconcile_suppression` syncs every row of the target to the target's
    // opacity, so after redoing a suppression the base row also reads
    // `suppressed` (the whole target is hidden). Pre-existing whole-target sync.
    assert!(controller.session.feature_history[0].suppressed);
    assert!(controller.session.feature_history[1].suppressed);
    assert_eq!(
        helper::revision_of(&controller).0,
        before_undo_revision.0 + 2,
        "redo bumps the revision once"
    );
    assert_eq!(
        helper::undo_depth(&controller),
        before_undo_depth,
        "redo pushes the suppression step back"
    );
}

#[test]
fn a_suppressed_shell_chain_roundtrips_through_a_snapshot_reopen() {
    let (mut controller, body, _profile) = base_with_shell_and_cut();
    helper::feature_suppress(&mut controller, 2);
    helper::assert_volume(
        &mut controller,
        body,
        shell_volume(),
        "suppressed cut on the shell chain",
    );

    let snapshot = controller.snapshot_document().expect("snapshot");
    assert!(
        snapshot.has_kernel_record(),
        "the archive needs the minor-57 kernel-record tier"
    );
    let mut reopened = helper::reopen_snapshot(&snapshot);

    assert_eq!(
        reopened.session.feature_history.len(),
        3,
        "all three applied rows survive the snapshot"
    );
    helper::assert_base_row(&reopened, body, helper::EXTRUDE_DISTANCE);
    assert_shell_row(&reopened, body, 1);
    assert!(
        reopened.session.feature_history[2].suppressed,
        "the suppressed flag survives the snapshot"
    );
    assert!(
        helper::body_is_hidden(&reopened, body),
        "the suppressed target body stays hidden after reopen"
    );
    helper::assert_volume(
        &mut reopened,
        body,
        shell_volume(),
        "the reopened suppressed body is the rebuilt shelled box",
    );

    let before_revision = helper::revision_of(&reopened);
    let before_undo = helper::undo_depth(&reopened);
    let outcome = helper::feature_unsuppress(&mut reopened, 2);
    assert_eq!(outcome.objects, vec![ObjectId(body.0)]);
    helper::assert_history_step(
        &reopened,
        before_revision,
        before_undo,
        1,
        "FEATUREUNSUPPRESS after reopen",
    );
    assert!(!reopened.session.feature_history[2].suppressed);
    assert!(helper::body_is_by_layer(&reopened, body));
    helper::assert_volume(
        &mut reopened,
        body,
        shell_cut_volume(),
        "unsuppressing after reopen replays the full chain",
    );
}

#[test]
fn suppressing_two_cut_rows_rebuilds_the_prefix_before_each_first_suppressed_row() {
    let (mut controller, body, first, second) = helper::base_with_two_blind_cuts();

    helper::feature_suppress(&mut controller, 1);
    helper::assert_volume(
        &mut controller,
        body,
        helper::base_volume(),
        "the first suppressed cut skips the second one as well",
    );
    assert!(helper::body_is_hidden(&controller, body));
    assert!(controller.session.feature_history[1].suppressed);
    assert!(!controller.session.feature_history[2].suppressed);

    helper::feature_suppress(&mut controller, 2);
    helper::assert_volume(
        &mut controller,
        body,
        helper::base_volume(),
        "suppressing the second row keeps the first suppressed prefix",
    );
    assert!(controller.session.feature_history[1].suppressed);
    assert!(controller.session.feature_history[2].suppressed);
    assert!(helper::body_is_hidden(&controller, body));

    helper::feature_unsuppress(&mut controller, 1);
    helper::assert_volume(
        &mut controller,
        body,
        helper::blind_cut_volume(),
        "releasing the first cut leaves the second suppressed",
    );
    assert!(!controller.session.feature_history[1].suppressed);
    assert!(controller.session.feature_history[2].suppressed);
    assert!(
        helper::body_is_hidden(&controller, body),
        "a remaining suppressed row still hides the target"
    );

    helper::feature_unsuppress(&mut controller, 2);
    helper::assert_volume(
        &mut controller,
        body,
        helper::two_cut_volume(),
        "releasing the last suppressed row restores the full chain",
    );
    assert!(helper::body_is_by_layer(&controller, body));
    assert!(!controller.session.feature_history[1].suppressed);
    assert!(!controller.session.feature_history[2].suppressed);
    assert_eq!(controller.session.feature_history.len(), 3);
    helper::assert_base_row(&controller, body, helper::EXTRUDE_DISTANCE);
    helper::assert_cut_row(&controller, body, first, helper::FIRST_DEPTH, 1);
    helper::assert_cut_row(&controller, body, second, helper::SECOND_DEPTH, 2);
}

#[test]
fn suppressing_the_base_row_stays_display_only_and_releasing_it_replays_the_chain() {
    let (mut controller, body, profile) = helper::base_with_blind_cut();
    let before_brep = helper::stored_brep(&controller, body);
    let before_revision = helper::revision_of(&controller);
    let before_undo = helper::undo_depth(&controller);

    let outcome = helper::feature_suppress(&mut controller, 0);
    assert_eq!(outcome.objects, vec![ObjectId(body.0)]);
    helper::assert_history_step(
        &controller,
        before_revision,
        before_undo,
        1,
        "FEATURESUPPRESS base",
    );
    assert!(controller.session.feature_history[0].suppressed);
    assert!(!controller.session.feature_history[1].suppressed);
    assert!(helper::body_is_hidden(&controller, body));
    assert_eq!(
        helper::stored_brep(&controller, body),
        before_brep,
        "suppressing the base row does not rebuild the body"
    );
    helper::assert_volume(
        &mut controller,
        body,
        helper::blind_cut_volume(),
        "the base suppression keeps the blind-cut geometry",
    );

    let before_revision = helper::revision_of(&controller);
    let before_undo = helper::undo_depth(&controller);
    helper::feature_unsuppress(&mut controller, 0);
    helper::assert_history_step(
        &controller,
        before_revision,
        before_undo,
        1,
        "FEATUREUNSUPPRESS base",
    );
    assert!(!controller.session.feature_history[0].suppressed);
    assert!(helper::body_is_by_layer(&controller, body));
    helper::assert_volume(
        &mut controller,
        body,
        helper::blind_cut_volume(),
        "releasing the base row rebuilds the full chain",
    );
    helper::assert_cut_row(&controller, body, profile, helper::FIRST_DEPTH, 1);
}

#[test]
fn suppressing_a_downstream_row_without_a_modeler_refuses_without_writing() {
    let (mut controller, body, profile) = helper::base_with_blind_cut();
    let before_brep = helper::stored_brep(&controller, body);
    let before_revision = helper::revision_of(&controller);
    let before_undo = helper::undo_depth(&controller);
    let before_history = controller.session.feature_history.clone();
    controller.application.set_solid_modeler(None);

    let error = helper::execute(
        &mut controller,
        CommandId::FeatureSuppress,
        CommandPayload::FeatureToggle {
            order: 1,
            suppressed: true,
        },
    )
    .expect_err("a downstream rebuild needs the modeler");
    let text = helper::refusal(error);
    assert!(text.contains("solid-modeler"), "{text}");
    assert_eq!(
        helper::revision_of(&controller),
        before_revision,
        "the refused suppression writes no revision"
    );
    assert_eq!(
        helper::undo_depth(&controller),
        before_undo,
        "the refused suppression pushes no undo step"
    );
    assert_eq!(
        controller.session.feature_history, before_history,
        "the refused suppression leaves the rows untouched"
    );
    assert_eq!(
        helper::stored_brep(&controller, body),
        before_brep,
        "the refused suppression leaves the body untouched"
    );
    assert!(
        helper::body_is_by_layer(&controller, body),
        "the refused suppression leaves the display state untouched"
    );

    // The base row still takes the display-only fallback without the modeler.
    let outcome = helper::feature_suppress(&mut controller, 0);
    assert_eq!(outcome.objects, vec![ObjectId(body.0)]);
    assert!(controller.session.feature_history[0].suppressed);
    assert!(!controller.session.feature_history[1].suppressed);
    assert!(helper::body_is_hidden(&controller, body));
    assert_eq!(
        helper::stored_brep(&controller, body),
        before_brep,
        "base suppression is display-only"
    );
    helper::assert_volume(
        &mut controller,
        body,
        helper::blind_cut_volume(),
        "the geometry is unchanged under base suppression",
    );
    helper::assert_cut_row(&controller, body, profile, helper::FIRST_DEPTH, 1);
}
