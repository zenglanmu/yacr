//! Shared real-kernel fixture and assertion helpers for the feature-history
//! operation tests (`solid_feature_ops.rs`).
//!
//! This module lives under `tests/common/` so Cargo does not compile it as a
//! test binary; the test file opts in with `mod common;`. The fixture is copied
//! from `solid_feature_edit_cut.rs` (r177) and `solid_blind_cut_rebuild.rs`
//! (r171): a 40 × 30 rectangle extruded 20 thick, then r = 5 / r = 4 circles cut
//! blind into it with the real `solidcore` modeler.
#![allow(dead_code)]

use std::f64::consts::PI;
use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    Command, CommandId, CommandPayload, ExtendedCommandId, FeatureOrderInput, FeatureReorderInput,
    PersistenceState, SelectionSet, ToolParameter, ToolValue,
};
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, FeatureOperation, Layer};
use cad_domain::{
    BrepData, DatabaseId, DocumentId, EntityId, EntityTransparency, InstancePath, LayerId,
    ObjectId, Point3, Revision, SelectionRef, SemanticGeometry, SpaceId,
};
use cad_kernel_adapter::SolidModeler;
use cad_kernel_solidcore::{SolidCoreModeler, SolidCoreTessellator};

/// The base profile is a 40 × 30 rectangle in z = 0.
pub(crate) const RECT_WIDTH: f64 = 40.0;
pub(crate) const RECT_HEIGHT: f64 = 30.0;
/// The base extrusion height (the target box spans z in [0, 20]).
pub(crate) const EXTRUDE_DISTANCE: f64 = 20.0;
/// First blind cut: r = 5 at (20, 15) in the z = 0 plane, depth 8.
pub(crate) const FIRST_RADIUS: f64 = 5.0;
pub(crate) const FIRST_CENTER_X: f64 = 20.0;
pub(crate) const FIRST_CENTER_Y: f64 = 15.0;
pub(crate) const FIRST_DEPTH: f64 = 8.0;
/// Second blind cut: r = 4 at (10, 10) in the z = 0 plane, depth 5. The two
/// circles are disjoint: distance between centres √125 > 5 + 4.
pub(crate) const SECOND_RADIUS: f64 = 4.0;
pub(crate) const SECOND_CENTER_X: f64 = 10.0;
pub(crate) const SECOND_CENTER_Y: f64 = 10.0;
pub(crate) const SECOND_DEPTH: f64 = 5.0;
/// Mass integration requests `1e-6` relative accuracy; assert the same.
pub(crate) const VOLUME_RELATIVE_TOLERANCE: f64 = 1e-6;

/// The four LINE rows of the base profile.
const PROFILE_LINE_IDS: [u128; 4] = [1, 2, 3, 4];
const RECTANGLE_EDGES: [([f64; 3], [f64; 3]); 4] = [
    ([0.0, 0.0, 0.0], [40.0, 0.0, 0.0]),
    ([40.0, 0.0, 0.0], [40.0, 30.0, 0.0]),
    ([40.0, 30.0, 0.0], [0.0, 30.0, 0.0]),
    ([0.0, 30.0, 0.0], [0.0, 0.0, 0.0]),
];

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn command(
    document: DocumentId,
    viewport: cad_domain::ViewportId,
    id: CommandId,
    payload: CommandPayload,
) -> Command {
    Command {
        schema_version: 1,
        id,
        document,
        viewport,
        payload,
    }
}

pub(crate) fn execute(
    controller: &mut HostController,
    id: CommandId,
    payload: CommandPayload,
) -> cad_domain::CadResult<cad_app::CommandOutcome> {
    let document = controller.document_id;
    let viewport = controller.viewport_id;
    controller.application.execute(
        &mut controller.session,
        command(document, viewport, id, payload),
    )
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

fn profile_refs(controller: &HostController) -> Vec<SelectionRef> {
    let document = controller.document_id;
    PROFILE_LINE_IDS
        .iter()
        .map(|id| SelectionRef {
            document,
            entity: EntityId(*id),
            instance: InstancePath::default(),
            sub_element: None,
        })
        .collect()
}

fn line_entity(id: u128, a: [f64; 3], b: [f64; 3]) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Line {
            start: Point3 {
                x: a[0],
                y: a[1],
                z: a[2],
            },
            end: Point3 {
                x: b[0],
                y: b[1],
                z: b[2],
            },
        },
        draw_order: id as i64,
    }
}

/// A blank controller whose drawing holds the 40 × 30 closed rectangle at z = 0,
/// with the real `solidcore` modeler and tessellator injected.
pub(crate) fn base_controller() -> HostController {
    let mut controller =
        HostController::with_blank_document([800.0, 600.0]).expect("blank document");
    let document = controller.document_id;
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .expect("layer 0");
    for (index, (a, b)) in RECTANGLE_EDGES.iter().enumerate() {
        builder
            .insert_entity(line_entity(PROFILE_LINE_IDS[index], *a, *b))
            .expect("rectangle line");
    }
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(builder.finish().expect("drawing"));
    let modeler: Arc<dyn SolidModeler> = Arc::new(SolidCoreModeler::new());
    controller.application.set_solid_modeler(Some(modeler));
    controller
        .application
        .set_solid_tessellator(Some(Arc::new(SolidCoreTessellator::new())));
    controller
}

/// Run the user command `EXTRUDE` over the four rectangle lines at `distance`
/// and return the new base body's id.
fn extrude_base(controller: &mut HostController, distance: f64) -> EntityId {
    let refs = profile_refs(controller);
    controller.session.selection.replace(refs.clone());
    controller
        .session
        .set_tool_parameter(ToolParameter::ExtrudeDistance, ToolValue::Number(distance))
        .expect("a positive extrude distance is legal");
    let outcome = execute(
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

/// Create a circle profile at z = 0 with the given centre and radius and return
/// its entity id.
fn create_circle_profile(
    controller: &mut HostController,
    center_x: f64,
    center_y: f64,
    radius: f64,
) -> EntityId {
    let outcome = execute(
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

fn select_for_cut(controller: &mut HostController, body: EntityId, profile: EntityId) {
    select_entities(controller, &[body, profile]);
}

fn extrude_cut(
    controller: &mut HostController,
    payload: CommandPayload,
) -> cad_app::CommandOutcome {
    let outcome = execute(
        controller,
        CommandId::Extended(ExtendedCommandId::ExtrudeCut),
        payload,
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
    outcome
}

fn expect_feature_op(
    result: cad_domain::CadResult<cad_app::CommandOutcome>,
    code: &str,
) -> cad_app::CommandOutcome {
    let outcome = result.unwrap_or_else(|error| panic!("{code}: unexpected refusal {error:?}"));
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == code),
        "{code} expected in {:?}",
        outcome.diagnostics
    );
    outcome
}

pub(crate) fn feature_suppress(
    controller: &mut HostController,
    order: u32,
) -> cad_app::CommandOutcome {
    expect_feature_op(
        execute(
            controller,
            CommandId::FeatureSuppress,
            CommandPayload::FeatureToggle {
                order,
                suppressed: true,
            },
        ),
        "feature.suppressed",
    )
}

pub(crate) fn feature_unsuppress(
    controller: &mut HostController,
    order: u32,
) -> cad_app::CommandOutcome {
    expect_feature_op(
        execute(
            controller,
            CommandId::FeatureUnsuppress,
            CommandPayload::FeatureToggle {
                order,
                suppressed: false,
            },
        ),
        "feature.unsuppressed",
    )
}

pub(crate) fn feature_delete(
    controller: &mut HostController,
    order: u32,
) -> cad_app::CommandOutcome {
    expect_feature_op(
        execute(
            controller,
            CommandId::FeatureDelete,
            CommandPayload::FeatureDelete(FeatureOrderInput { order }),
        ),
        "feature.deleted",
    )
}

pub(crate) fn feature_reorder(
    controller: &mut HostController,
    order: u32,
    new_order: u32,
) -> cad_app::CommandOutcome {
    expect_feature_op(
        execute(
            controller,
            CommandId::FeatureReorder,
            CommandPayload::FeatureReorder(FeatureReorderInput { order, new_order }),
        ),
        "feature.reordered",
    )
}

pub(crate) fn rollback(controller: &mut HostController, order: u32) -> cad_app::CommandOutcome {
    expect_feature_op(
        execute(
            controller,
            CommandId::Rollback,
            CommandPayload::Rollback(order),
        ),
        "feature.rolled_back",
    )
}

pub(crate) fn rollforward(controller: &mut HostController) -> cad_app::CommandOutcome {
    expect_feature_op(
        execute(controller, CommandId::RollForward, CommandPayload::None),
        "feature.rolled_forward",
    )
}

pub(crate) fn refusal(error: cad_domain::CadError) -> String {
    match error {
        cad_domain::CadError::InvalidInput(text) | cad_domain::CadError::Unsupported(text) => text,
        other => panic!("expected a named refusal, got {other:?}"),
    }
}

pub(crate) fn stored_brep(controller: &HostController, id: EntityId) -> BrepData {
    let entity = controller.application.workspace.documents[&controller.document_id]
        .drawing
        .entity(id)
        .expect("the body row exists");
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        panic!("entity {} is not a body", id.0);
    };
    body.exact_brep().expect("the body is exact").clone()
}

/// Run `MASSPROP` on one stored body and return its `massprop.object` row.
fn massprop_row(controller: &mut HostController, body: EntityId) -> cad_domain::Diagnostic {
    select_entities(controller, &[body]);
    let outcome = execute(controller, CommandId::MassProp, CommandPayload::None)
        .unwrap_or_else(|error| panic!("MASSPROP must not refuse the body: {error:?}"));
    assert!(
        !outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code.starts_with("massprop.body_")),
        "MASSPROP must not report a body refusal: {:?}",
        outcome.diagnostics
    );
    let row = outcome
        .diagnostics
        .into_iter()
        .find(|diagnostic| diagnostic.code == "massprop.object")
        .unwrap_or_else(|| panic!("no massprop.object row"));
    assert_eq!(
        row.object.map(|object| object.0),
        Some(body.0),
        "the report belongs to the selected body"
    );
    row
}

fn parse_volume(text: &str) -> f64 {
    let start = text
        .find("volume=")
        .unwrap_or_else(|| panic!("no volume in the massprop row: {text}"))
        + "volume=".len();
    let rest = &text[start..];
    let end = rest
        .find(' ')
        .unwrap_or_else(|| panic!("the volume is not terminated: {text}"));
    rest[..end]
        .parse()
        .unwrap_or_else(|error| panic!("volume {:?} is not a number: {error}", &rest[..end]))
}

pub(crate) fn massprop_volume(controller: &mut HostController, body: EntityId) -> f64 {
    parse_volume(&massprop_row(controller, body).message)
}

pub(crate) fn assert_near(actual: f64, expected: f64, context: &str) {
    let error = (actual - expected).abs();
    let relative = error / expected.abs();
    assert!(
        relative <= VOLUME_RELATIVE_TOLERANCE,
        "{context}: {actual} vs {expected} (absolute {error:e}, relative {relative:e})"
    );
}

/// Measure the body with `MASSPROP` and compare its volume to `expected`.
pub(crate) fn assert_volume(
    controller: &mut HostController,
    body: EntityId,
    expected: f64,
    context: &str,
) {
    assert_near(massprop_volume(controller, body), expected, context);
}

pub(crate) fn revision_of(controller: &HostController) -> Revision {
    controller.application.workspace.documents[&controller.document_id]
        .drawing
        .revision()
}

pub(crate) fn undo_depth(controller: &HostController) -> usize {
    let document = controller.document_id;
    controller
        .application
        .history
        .get(&document)
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}

/// Assert one command bumped the revision by `delta` and pushed `delta` undo
/// steps from the captured `before_revision` / `before_undo`.
pub(crate) fn assert_history_step(
    controller: &HostController,
    before_revision: Revision,
    before_undo: usize,
    delta: u32,
    context: &str,
) {
    assert_eq!(
        revision_of(controller),
        Revision(before_revision.0 + u64::from(delta)),
        "{context}: revision bookkeeping"
    );
    assert_eq!(
        undo_depth(controller),
        before_undo + delta as usize,
        "{context}: undo bookkeeping"
    );
}

pub(crate) fn base_volume() -> f64 {
    RECT_WIDTH * RECT_HEIGHT * EXTRUDE_DISTANCE
}

fn disc_volume(radius: f64, depth: f64) -> f64 {
    PI * radius * radius * depth
}

pub(crate) fn blind_cut_volume() -> f64 {
    base_volume() - disc_volume(FIRST_RADIUS, FIRST_DEPTH)
}

pub(crate) fn two_cut_volume() -> f64 {
    blind_cut_volume() - disc_volume(SECOND_RADIUS, SECOND_DEPTH)
}

pub(crate) fn assert_base_row(controller: &HostController, body: EntityId, distance: f64) {
    let row = controller
        .session
        .feature_history
        .first()
        .expect("one applied base row");
    assert_eq!(row.order, 0, "the base extrude is the first history row");
    assert_eq!(row.operation, FeatureOperation::Extrude);
    assert_eq!(row.target, body);
    assert_eq!(
        row.inputs,
        PROFILE_LINE_IDS
            .iter()
            .map(|id| EntityId(*id))
            .collect::<Vec<_>>(),
        "the base row remembers the four profile lines"
    );
    assert_eq!(
        row.value,
        Some(distance),
        "the base row keeps the extrusion distance"
    );
    assert!(!row.symmetric, "a one-sided extrusion is not symmetric");
    assert!(!row.suppressed, "the base row is not suppressed");
}

pub(crate) fn assert_cut_row(
    controller: &HostController,
    body: EntityId,
    profile: EntityId,
    depth: f64,
    order: u32,
) {
    let row = controller
        .session
        .feature_history
        .iter()
        .find(|row| row.order == order)
        .unwrap_or_else(|| panic!("no cut row at order {order}"));
    assert_eq!(row.operation, FeatureOperation::BooleanSubtract);
    assert_eq!(row.target, body);
    assert_eq!(row.inputs, vec![profile]);
    assert_eq!(row.value, Some(depth), "the cut row records its depth");
    assert!(!row.symmetric, "a blind cut is not symmetric");
}

pub(crate) fn body_is_hidden(controller: &HostController, body: EntityId) -> bool {
    let state = controller.application.workspace.documents[&controller.document_id]
        .drawing
        .entity_display_state(body);
    matches!(
        state.attributes.transparency,
        EntityTransparency::Explicit(opacity) if opacity <= 0.001
    )
}

pub(crate) fn body_is_by_layer(controller: &HostController, body: EntityId) -> bool {
    let state = controller.application.workspace.documents[&controller.document_id]
        .drawing
        .entity_display_state(body);
    matches!(state.attributes.transparency, EntityTransparency::ByLayer)
}

/// Build the base `EXTRUDE 20` + blind `EXTRUDECUT 8` chain with the real
/// kernel and return the controller, the body and the first circle profile.
pub(crate) fn base_with_blind_cut() -> (HostController, EntityId, EntityId) {
    let mut controller = base_controller();
    let body = extrude_base(&mut controller, EXTRUDE_DISTANCE);
    let profile = create_circle_profile(
        &mut controller,
        FIRST_CENTER_X,
        FIRST_CENTER_Y,
        FIRST_RADIUS,
    );
    select_for_cut(&mut controller, body, profile);
    extrude_cut(
        &mut controller,
        CommandPayload::ExtrudeCutDepth(FIRST_DEPTH),
    );
    assert_volume(&mut controller, body, blind_cut_volume(), "blind cut chain");
    assert_eq!(
        controller.session.feature_history.len(),
        2,
        "the base and the blind cut are the two history rows"
    );
    assert_base_row(&controller, body, EXTRUDE_DISTANCE);
    assert_cut_row(&controller, body, profile, FIRST_DEPTH, 1);
    assert!(
        !controller.session.feature_history[1].suppressed,
        "the fresh cut row is not suppressed"
    );
    (controller, body, profile)
}

/// Build the base + two disjoint blind cuts chain and return the controller,
/// the body and both circle profiles. The second cut is the r = 4 circle at
/// (10, 10) with depth 5, recorded as order 2.
pub(crate) fn base_with_two_blind_cuts() -> (HostController, EntityId, EntityId, EntityId) {
    let (mut controller, body, first) = base_with_blind_cut();
    let second = create_circle_profile(
        &mut controller,
        SECOND_CENTER_X,
        SECOND_CENTER_Y,
        SECOND_RADIUS,
    );
    select_for_cut(&mut controller, body, second);
    extrude_cut(
        &mut controller,
        CommandPayload::ExtrudeCutDepth(SECOND_DEPTH),
    );
    assert_volume(
        &mut controller,
        body,
        two_cut_volume(),
        "two disjoint blind cuts",
    );
    assert_eq!(
        controller.session.feature_history.len(),
        3,
        "base + first cut + second cut"
    );
    assert_base_row(&controller, body, EXTRUDE_DISTANCE);
    assert_cut_row(&controller, body, first, FIRST_DEPTH, 1);
    assert_cut_row(&controller, body, second, SECOND_DEPTH, 2);
    (controller, body, first, second)
}

/// Reopen the snapshot in a fresh controller and inject the real modeler and
/// tessellator, matching the r171/r177 reopen helper.
pub(crate) fn reopen_snapshot(snapshot: &cad_db::DocumentSnapshot) -> HostController {
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank document");
    reopened
        .install_snapshot(snapshot, PersistenceState::untitled(), Some("part".into()))
        .expect("install snapshot");
    let modeler: Arc<dyn SolidModeler> = Arc::new(SolidCoreModeler::new());
    reopened.application.set_solid_modeler(Some(modeler));
    reopened
        .application
        .set_solid_tessellator(Some(Arc::new(SolidCoreTessellator::new())));
    reopened
}
