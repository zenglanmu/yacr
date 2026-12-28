//! `SHELLBOX` on a selected **non-default** opening face and the applied-history
//! rebuild chain through the real `solidcore` modeler.
//!
//! `solid_feature_edit_shell.rs` pins the default `+Z` opening chain. This file
//! closes the complementary gap: the user picks the `+X` face, the shell row
//! records `opening: "+X"`, and `FEATUREEDIT`, suppression, rollback/rollforward
//! and a snapshot reopen replay the `+X` opening instead of falling back to
//! `+Z`.
//!
//! Fixture geometry and the derived volumes:
//!
//! - base: real `EXTRUDE` of a 40 × 30 rectangle 20 thick → volume 24000;
//! - `SHELLBOX` with the `+X` face selected, wall 10 % of the smallest extent
//!   (0.1 × 20 = 2). The cavity box spans x ∈ [2, 42] (through the +X face),
//!   y ∈ [2, 28], z ∈ [2, 18]; intersected with the base the removed region is
//!   38 × 26 × 16 = 15808 → volume **8192** (the default `+Z` opening would be
//!   7152);
//! - `FEATUREEDIT` order 1 wall 2 → 3: removed region 37 × 24 × 14 = 12432 →
//!   volume **11568** (default `+Z` would be 10128);
//! - snapshot reopen keeps wall 2 and the `+X` label; a further real-kernel
//!   `FEATUREEDIT` wall 3 → 4 gives 36 × 22 × 12 = 9504 → volume **14496**;
//! - suppression of the shell row rebuilds the base only (24000); releasing it
//!   replays the `+X` shell (8192);
//! - `ROLLBACK 0` rebuilds the base only (24000); `ROLLFORWARD` replays the
//!   `+X` shell (8192).
//!
//! **Evidence boundary**: Linux x86-64 contract only (real `solidcore`, no GPU,
//! no window, no carrier). It is not visual/pixel/performance evidence and says
//! nothing about non-Linux modeler wiring.

#![allow(unused_imports, unused_macros)]

mod common;

use cad_app::host::HostController;
use cad_app::{
    CommandId, CommandPayload, ExtendedCommandId, SelectionSet, ToolParameter, ToolValue,
};
use cad_db::FeatureOperation;
use cad_domain::{EntityId, InstancePath, ObjectId, Point3, SelectionRef, SemanticGeometry};

use common::solid_feature_ops_helpers as helper;

/// The four LINE rows of the base profile in `helper::base_controller`.
const BASE_LINE_IDS: [u128; 4] = [1, 2, 3, 4];
/// The base rectangle is 40 × 30, extruded 20 thick.
const EDITED_WALL: f64 = 3.0;
const REOPENED_WALL: f64 = 4.0;
const DEFAULT_WALL: f64 = 2.0;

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

/// Run `EXTRUDE` over the base rectangle and return the new base body's id.
fn extrude_base(controller: &mut HostController) -> EntityId {
    let document = controller.document_id;
    let refs: Vec<SelectionRef> = BASE_LINE_IDS
        .iter()
        .map(|id| SelectionRef {
            document,
            entity: EntityId(*id),
            instance: InstancePath::default(),
            sub_element: None,
        })
        .collect();
    controller.session.selection.replace(refs.clone());
    controller
        .session
        .set_tool_parameter(
            ToolParameter::ExtrudeDistance,
            ToolValue::Number(helper::EXTRUDE_DISTANCE),
        )
        .expect("a positive extrude distance is legal");
    let outcome = helper::execute(
        controller,
        CommandId::Extended(ExtendedCommandId::Extrude),
        CommandPayload::ProfileRefs(refs),
    )
    .expect("EXTRUDE");
    assert_eq!(outcome.objects.len(), 1, "one new base body");
    EntityId(outcome.objects[0].0)
}

/// Pick the display face whose triangle centroid is farthest toward `axis`/sign.
fn face_source(
    controller: &HostController,
    id: EntityId,
    axis: usize,
    positive: bool,
) -> cad_domain::SubElementId {
    let entity = controller.application.workspace.documents[&controller.document_id]
        .drawing
        .entity(id)
        .expect("the body row exists");
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        panic!("the target is not a body");
    };
    let mesh = &body.display.mesh;
    let mut best: Option<(f64, cad_domain::SubElementId)> = None;
    for (index, triangle) in mesh.triangles.iter().enumerate() {
        let source = mesh
            .face_sources
            .get(index)
            .and_then(|source| source.clone());
        let Some(source) = source else { continue };
        let points = [
            mesh.vertices[triangle[0] as usize],
            mesh.vertices[triangle[1] as usize],
            mesh.vertices[triangle[2] as usize],
        ];
        let centroid = match axis {
            0 => (points[0].x + points[1].x + points[2].x) / 3.0,
            1 => (points[0].y + points[1].y + points[2].y) / 3.0,
            _ => (points[0].z + points[1].z + points[2].z) / 3.0,
        };
        let score = if positive { centroid } else { -centroid };
        if best.as_ref().is_none_or(|(current, _)| score > *current) {
            best = Some((score, source));
        }
    }
    best.expect("a tessellated box has face sources").1
}

fn select_face(controller: &mut HostController, id: EntityId, axis: usize, positive: bool) {
    let face = face_source(controller, id, axis, positive);
    let document = controller.document_id;
    controller.session.selection = SelectionSet::from_refs([SelectionRef {
        document,
        entity: id,
        instance: InstancePath::default(),
        sub_element: Some(face),
    }]);
}

fn shell_selected(controller: &mut HostController) -> cad_app::CommandOutcome {
    helper::execute(
        controller,
        CommandId::Extended(ExtendedCommandId::Shell),
        CommandPayload::None,
    )
    .expect("SHELLBOX")
}

fn feature_edit(
    controller: &mut HostController,
    order: u32,
    value: f64,
) -> cad_app::CommandOutcome {
    helper::execute(
        controller,
        CommandId::FeatureEdit,
        CommandPayload::FeatureEdit(cad_app::FeatureEditInput {
            order,
            value,
            mode: None,
        }),
    )
    .expect("FEATUREEDIT")
}

/// Volume of the base box hollowed with `wall` through the `+X` face: cavity
/// x ∈ [wall, 40], y ∈ [wall, 30 − wall], z ∈ [wall, 20 − wall].
fn shell_x_volume(wall: f64) -> f64 {
    let cavity = (helper::RECT_WIDTH - wall)
        * (helper::RECT_HEIGHT - 2.0 * wall)
        * (helper::EXTRUDE_DISTANCE - 2.0 * wall);
    helper::base_volume() - cavity
}

/// Volume of the base box hollowed with `wall` through the default `+Z` face:
/// cavity x ∈ [wall, 40 − wall], y ∈ [wall, 30 − wall], z ∈ [wall, 20].
fn shell_z_volume(wall: f64) -> f64 {
    let cavity = (helper::RECT_WIDTH - 2.0 * wall)
        * (helper::RECT_HEIGHT - 2.0 * wall)
        * (helper::EXTRUDE_DISTANCE - wall);
    helper::base_volume() - cavity
}

fn assert_shell_row(
    controller: &HostController,
    body: EntityId,
    order: u32,
    wall: f64,
    opening: Option<&str>,
) {
    let row = controller
        .session
        .feature_history
        .iter()
        .find(|row| row.order == order)
        .unwrap_or_else(|| panic!("no shell row at order {order}"));
    assert_eq!(row.operation, FeatureOperation::Shell);
    assert_eq!(row.target, body);
    assert!(row.inputs.is_empty());
    assert_eq!(row.value, Some(wall), "the shell row keeps the wall");
    assert!(!row.symmetric, "a shell row is not symmetric");
    assert!(!row.suppressed, "the shell row is not suppressed");
    assert_eq!(
        row.opening.as_deref(),
        opening,
        "the shell row keeps its opening face label"
    );
}

/// Build the real `EXTRUDE 20` + `+X`-opening `SHELLBOX` (wall 2) chain and
/// return the controller and the body.
fn base_with_plus_x_shell() -> (HostController, EntityId) {
    let mut controller = helper::base_controller();
    let body = extrude_base(&mut controller);
    helper::assert_volume(
        &mut controller,
        body,
        helper::base_volume(),
        "extruded base before SHELLBOX",
    );
    select_face(&mut controller, body, 0, true);
    let outcome = shell_selected(&mut controller);
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "shell.applied"
                && diagnostic.message.contains("+X")
                && diagnostic.message.contains("with a 2 wall")),
        "the shell success names the +X opening and wall: {:?}",
        outcome.diagnostics
    );
    assert_eq!(controller.session.feature_history.len(), 2);
    helper::assert_base_row(&controller, body, helper::EXTRUDE_DISTANCE);
    assert_shell_row(&controller, body, 1, DEFAULT_WALL, Some("+X"));
    helper::assert_volume(
        &mut controller,
        body,
        shell_x_volume(DEFAULT_WALL),
        "shelled box with the +X opening",
    );
    (controller, body)
}

#[test]
fn shellbox_on_a_selected_plus_x_face_records_and_uses_that_opening() {
    let (controller, body) = base_with_plus_x_shell();
    assert!(
        (shell_x_volume(DEFAULT_WALL) - shell_z_volume(DEFAULT_WALL)).abs() > 100.0,
        "the +X opening (8192) differs from the default +Z opening (7152)"
    );
    let brep = helper::stored_brep(&controller, body);
    assert_eq!(brep.shells.len(), 1, "one exact shell");
    assert!(
        brep.kernel_record.is_some(),
        "the body keeps its kernel record"
    );
}

#[test]
fn feature_edit_replays_the_plus_x_opening_and_keeps_the_label() {
    let (mut controller, body) = base_with_plus_x_shell();
    let before_revision = helper::revision_of(&controller);
    let before_undo = helper::undo_depth(&controller);
    let outcome = feature_edit(&mut controller, 1, EDITED_WALL);
    assert_eq!(outcome.objects, vec![ObjectId(body.0)]);
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "feature.edited"),
        "the edit reports feature.edited: {:?}",
        outcome.diagnostics
    );
    helper::assert_history_step(
        &controller,
        before_revision,
        before_undo,
        1,
        "FEATUREEDIT shell +X opening",
    );
    assert_eq!(controller.session.feature_history.len(), 2);
    helper::assert_base_row(&controller, body, helper::EXTRUDE_DISTANCE);
    assert_shell_row(&controller, body, 1, EDITED_WALL, Some("+X"));
    helper::assert_volume(
        &mut controller,
        body,
        shell_x_volume(EDITED_WALL),
        "edited +X-opening shell volume",
    );
    let closed = helper::base_volume() - 34.0 * 24.0 * 14.0;
    assert!(
        (shell_x_volume(EDITED_WALL) - closed).abs() > 100.0,
        "the +X cavity opens through x = 40 (11568), not a closed cavity (12576)"
    );
    assert!(
        (shell_x_volume(EDITED_WALL) - shell_z_volume(EDITED_WALL)).abs() > 100.0,
        "the rebuilt geometry is the +X opening (11568), not the default +Z (10128)"
    );
}

#[test]
fn a_reopened_plus_x_shell_chain_keeps_the_opening_and_rebuilds_again() {
    let (controller, body) = base_with_plus_x_shell();
    let snapshot = controller.snapshot_document().expect("snapshot");
    assert!(
        snapshot.has_feature_history_shell_opening(),
        "the archive needs the minor-98 shell-opening tier"
    );
    let mut reopened = helper::reopen_snapshot(&snapshot);
    assert_eq!(
        reopened.session.feature_history.len(),
        2,
        "both applied rows survive the snapshot"
    );
    helper::assert_base_row(&reopened, body, helper::EXTRUDE_DISTANCE);
    assert_shell_row(&reopened, body, 1, DEFAULT_WALL, Some("+X"));
    helper::assert_volume(
        &mut reopened,
        body,
        shell_x_volume(DEFAULT_WALL),
        "reopened +X-opening shell volume",
    );

    let outcome = feature_edit(&mut reopened, 1, REOPENED_WALL);
    assert_eq!(
        outcome.objects,
        vec![ObjectId(body.0)],
        "the reopened edit replaces the target body"
    );
    helper::assert_base_row(&reopened, body, helper::EXTRUDE_DISTANCE);
    assert_shell_row(&reopened, body, 1, REOPENED_WALL, Some("+X"));
    helper::assert_volume(
        &mut reopened,
        body,
        shell_x_volume(REOPENED_WALL),
        "reopened rebuild volume at the new shell wall",
    );
}

#[test]
fn suppress_unsuppress_rollback_and_rollforward_replay_the_plus_x_opening() {
    let (mut controller, body) = base_with_plus_x_shell();

    helper::feature_suppress(&mut controller, 1);
    assert!(controller.session.feature_history[1].suppressed);
    assert_shell_row_unchecked_opening(&controller, body, 1, DEFAULT_WALL, Some("+X"));
    helper::assert_volume(
        &mut controller,
        body,
        helper::base_volume(),
        "suppressing the +X shell leaves the base extrusion",
    );

    helper::feature_unsuppress(&mut controller, 1);
    assert_shell_row(&controller, body, 1, DEFAULT_WALL, Some("+X"));
    helper::assert_volume(
        &mut controller,
        body,
        shell_x_volume(DEFAULT_WALL),
        "unsuppressing replays the +X shell",
    );

    helper::rollback(&mut controller, 0);
    assert_shell_row_unchecked_opening(&controller, body, 1, DEFAULT_WALL, Some("+X"));
    helper::assert_volume(
        &mut controller,
        body,
        helper::base_volume(),
        "rolling back past the shell leaves the base extrusion",
    );

    helper::rollforward(&mut controller);
    assert_shell_row(&controller, body, 1, DEFAULT_WALL, Some("+X"));
    helper::assert_volume(
        &mut controller,
        body,
        shell_x_volume(DEFAULT_WALL),
        "rolling forward replays the +X shell",
    );
}

/// Assert the shell row keeps its opening without requiring it to be unsuppressed.
fn assert_shell_row_unchecked_opening(
    controller: &HostController,
    body: EntityId,
    order: u32,
    wall: f64,
    opening: Option<&str>,
) {
    let row = controller
        .session
        .feature_history
        .iter()
        .find(|row| row.order == order)
        .unwrap_or_else(|| panic!("no shell row at order {order}"));
    assert_eq!(row.operation, FeatureOperation::Shell);
    assert_eq!(row.target, body);
    assert_eq!(row.value, Some(wall));
    assert_eq!(row.opening.as_deref(), opening);
}

#[test]
fn a_default_top_shell_records_no_opening_and_keeps_the_old_chain() {
    let mut controller = helper::base_controller();
    let body = extrude_base(&mut controller);
    select_entities(&mut controller, &[body]);
    let outcome = shell_selected(&mut controller);
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "shell.applied"
                && diagnostic.message.contains("+Z")),
        "the whole-body selection uses the default +Z opening: {:?}",
        outcome.diagnostics
    );
    assert_eq!(controller.session.feature_history.len(), 2);
    assert_shell_row(&controller, body, 1, DEFAULT_WALL, None);
    helper::assert_volume(
        &mut controller,
        body,
        shell_z_volume(DEFAULT_WALL),
        "default +Z-opening shell volume",
    );
    feature_edit(&mut controller, 1, EDITED_WALL);
    assert_shell_row(&controller, body, 1, EDITED_WALL, None);
    helper::assert_volume(
        &mut controller,
        body,
        shell_z_volume(EDITED_WALL),
        "edited default +Z-opening shell volume",
    );
}
