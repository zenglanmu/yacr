//! `FEATUREEDIT` on an applied blind-cut row through the **real** `solidcore`
//! modeler: edit the cut depth itself (8 → 12), refuse invalid cut values, undo,
//! snapshot reopen, and edit a symmetric (mid-plane) cut row.
//!
//! `crates/cad-cli-tools/tests/solid_blind_cut_rebuild.rs` edits the base
//! extrusion and checks the downstream cut keeps its recorded depth. This file
//! closes the complementary gap: editing the `BooleanSubtract` row changes the
//! real cut geometry, the closed-form volume and the history value.
//!
//! - base: real `EXTRUDE` of a 40 × 30 rectangle 20 thick (volume 24000);
//! - cut: real `EXTRUDECUT 8` of a r = 5 circle at (20, 15, 0);
//! - `FEATUREEDIT` row 1 to 12 → volume `24000 − π·5²·12 = 24000 − 300π`;
//! - invalid edited cut values (0, -1, NaN, +∞, 1_000_000.1) are refused by
//!   `FEATUREEDIT` itself (`feature.edit_value`) before any write;
//! - one undo restores the pre-edit B-rep exactly and the edited cut row keeps
//!   its session-side requested value (undo does not roll back non-extrude
//!   history rows; only the base row is re-derived from the restored body);
//! - a snapshot reopen restores both rows and a further real-kernel edit;
//! - a symmetric through-all cut row (mid-plane, `symmetric = true`) edited to
//!   total width 10 is centered about the profile plane: the cutter spans
//!   z ∈ [-5, +5] against the box z ∈ [0, 20], removing π·5²·5 = 125π.
//!
//! The 1_000_000 upper-bound acceptance is pinned at the command layer with a
//! fake modeler in `crates/cad-app/tests/extrude_cut_rebuild.rs`; a real-kernel
//! 1e6-deep cutter is not exercised here (a 1e6 extrusion/boolean is far past
//! the fixture scale).
//!
//! **Evidence boundary**: Linux x86-64 contract only (real `solidcore`, no GPU,
//! no window, no carrier). It is not visual/pixel/performance evidence and says
//! nothing about non-Linux modeler wiring.

use std::f64::consts::PI;
use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    Command, CommandId, CommandPayload, ExtendedCommandId, FeatureEditInput, PersistenceState,
    SelectionSet, ToolParameter, ToolValue,
};
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, FeatureOperation, Layer};
use cad_domain::{
    BrepData, DatabaseId, DocumentId, EntityId, InstancePath, LayerId, ObjectId, Point3, Revision,
    SelectionRef, SemanticGeometry, SpaceId,
};
use cad_kernel_adapter::SolidModeler;
use cad_kernel_solidcore::{SolidCoreModeler, SolidCoreTessellator};

/// The base profile is a 40 × 30 rectangle in z = 0.
const RECT_WIDTH: f64 = 40.0;
const RECT_HEIGHT: f64 = 30.0;
/// The base extrusion height (the target box spans z in [0, 20]).
const EXTRUDE_DISTANCE: f64 = 20.0;
/// The cut circle: r = 5 centred at (20, 15) in the z = 0 plane.
const PROFILE_RADIUS: f64 = 5.0;
const PROFILE_CENTER_X: f64 = 20.0;
const PROFILE_CENTER_Y: f64 = 15.0;
/// The recorded blind depth, the edited cut depth, and the reopened edit.
const BLIND_DEPTH: f64 = 8.0;
const EDITED_CUT_DEPTH: f64 = 12.0;
const REOPENED_CUT_DEPTH: f64 = 5.0;
/// The symmetric through-all total computed for the 20-thick box, and the
/// edited mid-plane width.
const SYMMETRIC_THROUGH_TOTAL: f64 = 50.0;
const SYMMETRIC_EDITED_WIDTH: f64 = 10.0;
/// The invalid edited cut values (1_000_000.1 is just above the bound).
const INVALID_CUT_DEPTHS: [f64; 5] = [0.0, -1.0, f64::NAN, f64::INFINITY, 1_000_000.1];
/// Mass integration requests `1e-6` relative accuracy; assert the same.
const VOLUME_RELATIVE_TOLERANCE: f64 = 1e-6;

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

fn execute(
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
fn base_controller() -> HostController {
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

/// Create the r = 5 circle profile at z = 0 and return its entity id.
fn create_circle_profile(controller: &mut HostController) -> EntityId {
    let outcome = execute(
        controller,
        CommandId::CreateCircle,
        CommandPayload::Points(vec![
            p(PROFILE_CENTER_X, PROFILE_CENTER_Y, 0.0),
            p(PROFILE_CENTER_X + PROFILE_RADIUS, PROFILE_CENTER_Y, 0.0),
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

fn try_feature_edit(
    controller: &mut HostController,
    order: u32,
    value: f64,
) -> cad_domain::CadResult<cad_app::CommandOutcome> {
    execute(
        controller,
        CommandId::FeatureEdit,
        CommandPayload::FeatureEdit(FeatureEditInput { order, value }),
    )
}

fn feature_edit(
    controller: &mut HostController,
    order: u32,
    value: f64,
) -> cad_app::CommandOutcome {
    try_feature_edit(controller, order, value).expect("FEATUREEDIT")
}

fn refusal(error: cad_domain::CadError) -> String {
    match error {
        cad_domain::CadError::InvalidInput(text) | cad_domain::CadError::Unsupported(text) => text,
        other => panic!("expected a named refusal, got {other:?}"),
    }
}

fn stored_brep(controller: &HostController, id: EntityId) -> BrepData {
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

fn massprop_volume(controller: &mut HostController, body: EntityId) -> f64 {
    parse_volume(&massprop_row(controller, body).message)
}

fn assert_near(actual: f64, expected: f64, context: &str) {
    let error = (actual - expected).abs();
    let relative = error / expected.abs();
    assert!(
        relative <= VOLUME_RELATIVE_TOLERANCE,
        "{context}: {actual} vs {expected} (absolute {error:e}, relative {relative:e})"
    );
}

fn revision_of(controller: &HostController) -> Revision {
    controller.application.workspace.documents[&controller.document_id]
        .drawing
        .revision()
}

fn undo_depth(controller: &HostController) -> usize {
    let document = controller.document_id;
    controller
        .application
        .history
        .get(&document)
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}

fn cylinder_volume(height: f64) -> f64 {
    PI * PROFILE_RADIUS * PROFILE_RADIUS * height
}

fn base_volume() -> f64 {
    RECT_WIDTH * RECT_HEIGHT * EXTRUDE_DISTANCE
}

fn assert_base_row(controller: &HostController, body: EntityId, distance: f64) {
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
}

fn assert_cut_row(
    controller: &HostController,
    body: EntityId,
    profile: EntityId,
    depth: Option<f64>,
    symmetric: bool,
) {
    let row = controller
        .session
        .feature_history
        .get(1)
        .expect("the cut row");
    assert_eq!(row.order, 1);
    assert_eq!(row.operation, FeatureOperation::BooleanSubtract);
    assert_eq!(row.target, body);
    assert_eq!(row.inputs, vec![profile]);
    assert_eq!(row.value, depth, "the cut row records the requested value");
    assert_eq!(
        row.symmetric, symmetric,
        "the cut row keeps its mid-plane flag"
    );
}

/// Build the base `EXTRUDE 20` + blind `EXTRUDECUT 8` chain with the real
/// kernel and return the controller, the body and the circle profile.
fn base_with_blind_cut() -> (HostController, EntityId, EntityId) {
    let mut controller = base_controller();
    let body = extrude_base(&mut controller, EXTRUDE_DISTANCE);
    let profile = create_circle_profile(&mut controller);
    select_for_cut(&mut controller, body, profile);
    extrude_cut(
        &mut controller,
        CommandPayload::ExtrudeCutDepth(BLIND_DEPTH),
    );
    assert_blind_chain_volume(&mut controller, body);
    (controller, body, profile)
}

fn assert_blind_chain_volume(controller: &mut HostController, body: EntityId) {
    assert_near(
        massprop_volume(controller, body),
        base_volume() - cylinder_volume(BLIND_DEPTH),
        "blind cut before FEATUREEDIT",
    );
}

/// Edit the cut row's depth from 8 to 12 and check the real geometry, volume,
/// history rows, one-revision/one-undo bookkeeping, single shell and kernel
/// record.
#[test]
fn feature_edit_of_the_cut_row_changes_the_real_blind_depth() {
    let (mut controller, body, profile) = base_with_blind_cut();
    let before_revision = revision_of(&controller);
    let before_undo = undo_depth(&controller);

    let outcome = feature_edit(&mut controller, 1, EDITED_CUT_DEPTH);
    assert_eq!(
        outcome.objects,
        vec![ObjectId(body.0)],
        "the rebuilt cut replaces the target body"
    );
    assert_eq!(
        revision_of(&controller),
        Revision(before_revision.0 + 1),
        "one FEATUREEDIT revision"
    );
    assert_eq!(
        undo_depth(&controller),
        before_undo + 1,
        "one FEATUREEDIT undo step"
    );

    assert_eq!(
        controller.session.feature_history.len(),
        2,
        "the rebuild keeps the base and cut rows"
    );
    assert_base_row(&controller, body, EXTRUDE_DISTANCE);
    assert_cut_row(&controller, body, profile, Some(EDITED_CUT_DEPTH), false);

    let brep = stored_brep(&controller, body);
    assert_eq!(
        brep.shells.len(),
        1,
        "a blind cut stays one shell after FEATUREEDIT"
    );
    assert!(
        brep.kernel_record.is_some(),
        "the rebuilt blind-cut body keeps its kernel record"
    );

    let expected = base_volume() - cylinder_volume(EDITED_CUT_DEPTH);
    assert_near(
        massprop_volume(&mut controller, body),
        expected,
        "edited blind-cut volume",
    );
    let through_all = base_volume() - cylinder_volume(EXTRUDE_DISTANCE);
    assert!(
        (expected - through_all).abs() > 100.0,
        "the blind depth 12 and a through-all cut (20) differ: {expected} vs {through_all}"
    );
}

/// Invalid edited cut values are refused by `FEATUREEDIT`'s own validation
/// (`feature.edit_value`, before any kernel work), not by the downstream
/// rebuild (`extrudecut.depth_invalid`), and leave body/history/revision/undo
/// untouched.
#[test]
fn editing_the_cut_row_refuses_invalid_depths_without_writing() {
    for bad in INVALID_CUT_DEPTHS {
        let (mut controller, body, profile) = base_with_blind_cut();
        let before_brep = stored_brep(&controller, body);
        let before_revision = revision_of(&controller);
        let before_undo = undo_depth(&controller);
        let before_history = controller.session.feature_history.clone();

        let error = try_feature_edit(&mut controller, 1, bad)
            .expect_err("an invalid edited cut depth is refused");
        let text = refusal(error);
        assert!(
            text.starts_with("feature.edit_value:"),
            "{bad}: the FEATUREEDIT cut-value rule must refuse before the rebuild: {text}"
        );
        assert!(
            !text.starts_with("extrudecut.depth_invalid:"),
            "{bad}: the refusal must not come from the downstream rebuild: {text}"
        );

        assert_eq!(
            revision_of(&controller),
            before_revision,
            "{bad} must not write a revision"
        );
        assert_eq!(
            undo_depth(&controller),
            before_undo,
            "{bad} must not push undo"
        );
        assert_eq!(
            stored_brep(&controller, body),
            before_brep,
            "{bad} must not change the body"
        );
        assert_eq!(
            controller.session.feature_history, before_history,
            "{bad} must not change the history"
        );
        assert_eq!(
            controller.session.feature_history[1].inputs,
            vec![profile],
            "{bad} keeps the cut row inputs"
        );
    }
}

/// One undo restores the pre-edit blind-cut B-rep exactly and the volume
/// 24000 − 200π. The base row is re-derived from the restored body; the cut row
/// is non-extrude, so undo leaves its session-side value at the last requested
/// edit (12) instead of rolling it back to 8. The geometry is still the 8-deep
/// cut; the requested value is not a volume input until the next rebuild.
#[test]
fn undo_after_editing_the_cut_row_restores_the_geometry_and_keeps_the_row_value() {
    let (mut controller, body, profile) = base_with_blind_cut();
    let before_brep = stored_brep(&controller, body);
    let before_revision = revision_of(&controller);
    let before_undo = undo_depth(&controller);

    feature_edit(&mut controller, 1, EDITED_CUT_DEPTH);
    assert_near(
        massprop_volume(&mut controller, body),
        base_volume() - cylinder_volume(EDITED_CUT_DEPTH),
        "volume after editing the cut row",
    );

    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    assert_eq!(
        stored_brep(&controller, body),
        before_brep,
        "one undo restores the pre-edit blind-cut B-rep exactly"
    );
    assert_eq!(
        controller.session.feature_history[0].value,
        Some(EXTRUDE_DISTANCE),
        "undo re-derives the base distance from the restored body"
    );
    assert_eq!(
        controller.session.feature_history[1].value,
        Some(EDITED_CUT_DEPTH),
        "undo does not roll back a non-extrude row's session-side requested value"
    );
    assert_cut_row(&controller, body, profile, Some(EDITED_CUT_DEPTH), false);
    assert_eq!(
        revision_of(&controller),
        Revision(before_revision.0 + 2),
        "FEATUREEDIT and UNDO each bump the revision once"
    );
    assert_eq!(
        undo_depth(&controller),
        before_undo,
        "undo pops the FEATUREEDIT step"
    );
    assert_near(
        massprop_volume(&mut controller, body),
        base_volume() - cylinder_volume(BLIND_DEPTH),
        "volume after undo",
    );
}

/// A snapshot reopen keeps the edited cut row (12), measures the same volume,
/// and a further real-kernel edit of the cut row to 5 rebuilds at the new depth.
#[test]
fn a_reopened_edited_cut_chain_keeps_the_depth_and_rebuilds_again() {
    let (mut controller, body, profile) = base_with_blind_cut();
    feature_edit(&mut controller, 1, EDITED_CUT_DEPTH);
    let edited_expected = base_volume() - cylinder_volume(EDITED_CUT_DEPTH);
    assert_near(
        massprop_volume(&mut controller, body),
        edited_expected,
        "edited cut before snapshot",
    );

    let snapshot = controller.snapshot_document().expect("snapshot");
    assert!(
        snapshot.has_kernel_record(),
        "the archive needs the minor-57 kernel-record tier"
    );
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank document");
    reopened
        .install_snapshot(&snapshot, PersistenceState::untitled(), Some("part".into()))
        .expect("install snapshot");
    let modeler: Arc<dyn SolidModeler> = Arc::new(SolidCoreModeler::new());
    reopened.application.set_solid_modeler(Some(modeler));
    reopened
        .application
        .set_solid_tessellator(Some(Arc::new(SolidCoreTessellator::new())));

    assert_eq!(
        reopened.session.feature_history.len(),
        2,
        "both applied rows survive the snapshot"
    );
    assert_base_row(&reopened, body, EXTRUDE_DISTANCE);
    assert_cut_row(
        &reopened,
        body,
        profile,
        Some(EDITED_CUT_DEPTH),
        false,
    );
    assert!(
        stored_brep(&reopened, body).kernel_record.is_some(),
        "the edited body's kernel record survives reopen"
    );
    assert_near(
        massprop_volume(&mut reopened, body),
        edited_expected,
        "reopened edited-cut volume",
    );

    let outcome = feature_edit(&mut reopened, 1, REOPENED_CUT_DEPTH);
    assert_eq!(
        outcome.objects,
        vec![ObjectId(body.0)],
        "the reopened edit replaces the target body"
    );
    assert_base_row(&reopened, body, EXTRUDE_DISTANCE);
    assert_cut_row(
        &reopened,
        body,
        profile,
        Some(REOPENED_CUT_DEPTH),
        false,
    );
    assert!(
        stored_brep(&reopened, body).kernel_record.is_some(),
        "the reopened rebuild keeps its kernel record"
    );
    let reopened_expected = base_volume() - cylinder_volume(REOPENED_CUT_DEPTH);
    assert_near(
        massprop_volume(&mut reopened, body),
        reopened_expected,
        "reopened rebuild volume at the new cut depth",
    );
}

/// `EXTRUDECUT`'s mid-plane form is the bare through-all cut with the
/// `ExtrudeSymmetric` tool flag. For the 20-thick box it records the computed
/// total 50 (`Some(50)`, `symmetric = true`). Editing that cut row to width 10
/// places a centered cutter spanning z ∈ [-5, +5] against the box z ∈ [0, 20],
/// so only 5 of the box's height is removed: 24000 − 125π.
#[test]
fn editing_a_symmetric_cut_row_sets_a_centered_mid_plane_width() {
    let mut controller = base_controller();
    let body = extrude_base(&mut controller, EXTRUDE_DISTANCE);
    let profile = create_circle_profile(&mut controller);
    select_for_cut(&mut controller, body, profile);
    controller
        .session
        .set_tool_parameter(ToolParameter::ExtrudeSymmetric, ToolValue::Number(1.0))
        .expect("the symmetric flag is a legal stored value");
    extrude_cut(&mut controller, CommandPayload::None);
    assert_cut_row(
        &controller,
        body,
        profile,
        Some(SYMMETRIC_THROUGH_TOTAL),
        true,
    );
    assert_near(
        massprop_volume(&mut controller, body),
        base_volume() - cylinder_volume(EXTRUDE_DISTANCE),
        "symmetric through-all cut volume",
    );
    controller
        .session
        .set_tool_parameter(ToolParameter::ExtrudeSymmetric, ToolValue::Number(0.0))
        .expect("the flag can be reset");

    let before_revision = revision_of(&controller);
    let before_undo = undo_depth(&controller);
    feature_edit(&mut controller, 1, SYMMETRIC_EDITED_WIDTH);
    assert_eq!(
        revision_of(&controller),
        Revision(before_revision.0 + 1),
        "one FEATUREEDIT revision"
    );
    assert_eq!(
        undo_depth(&controller),
        before_undo + 1,
        "one FEATUREEDIT undo step"
    );
    assert_base_row(&controller, body, EXTRUDE_DISTANCE);
    assert_cut_row(
        &controller,
        body,
        profile,
        Some(SYMMETRIC_EDITED_WIDTH),
        true,
    );
    let removed_height = SYMMETRIC_EDITED_WIDTH * 0.5;
    assert_near(
        massprop_volume(&mut controller, body),
        base_volume() - cylinder_volume(removed_height),
        "symmetric mid-plane edited width volume",
    );
    let one_sided = base_volume() - cylinder_volume(SYMMETRIC_EDITED_WIDTH);
    assert!(
        (base_volume() - cylinder_volume(removed_height) - one_sided).abs() > 100.0,
        "the centered width halves the removed height versus a one-sided depth: \
         {} vs {one_sided}",
        base_volume() - cylinder_volume(removed_height)
    );
}
