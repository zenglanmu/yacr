//! `EXTRUDE` + blind `EXTRUDECUT <depth>` + `FEATUREEDIT` replay through the
//! **real** `solidcore` modeler.
//!
//! `crates/cad-app/tests/extrude_cut_rebuild.rs` pins the command-layer rebuild
//! contract with a fake modeler: editing the base extrusion re-runs the
//! downstream cut at its recorded blind depth or recomputes a through-all
//! reach. This file closes the real-kernel gap:
//!
//! - the base is a real `EXTRUDE` body built from four LINE rows;
//! - the blind cut is a real `EXTRUDECUT` with `CommandPayload::ExtrudeCutDepth`;
//! - `FEATUREEDIT` of the base re-runs the real extrusion and the real blind
//!   cut, so the volume is the closed form of the *rebuilt* base minus the
//!   cylinder of the **unchanged** recorded depth;
//! - a bare through-all cut under the same edit removes the full new height,
//!   so blind and through-all rebuilds visibly diverge;
//! - one undo restores the pre-edit blind-cut body and re-derives the base
//!   distance from the restored geometry;
//! - a snapshot reopen keeps the base/cut rows and still rebuilds blind.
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
/// The first extrusion of the base.
const EXTRUDE_DISTANCE: f64 = 20.0;
/// The blind cut circle: r = 5 centred at (20, 15) in the z = 0 plane.
const PROFILE_RADIUS: f64 = 5.0;
const PROFILE_CENTER_X: f64 = 20.0;
const PROFILE_CENTER_Y: f64 = 15.0;
/// The recorded blind depth.
const BLIND_DEPTH: f64 = 8.0;
/// The edited base height (20 -> 30) and the reopened edit (30 -> 40).
const EDITED_EXTRUDE_DISTANCE: f64 = 30.0;
const REOPENED_EDIT_DISTANCE: f64 = 40.0;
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

fn feature_edit(
    controller: &mut HostController,
    order: u32,
    value: f64,
) -> cad_app::CommandOutcome {
    execute(
        controller,
        CommandId::FeatureEdit,
        CommandPayload::FeatureEdit(FeatureEditInput {
            order,
            value,
            mode: None,
        }),
    )
    .expect("FEATUREEDIT")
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

fn assert_blind_cut_row(
    controller: &HostController,
    body: EntityId,
    profile: EntityId,
    depth: f64,
) {
    let row = controller
        .session
        .feature_history
        .get(1)
        .expect("the blind cut row");
    assert_eq!(row.order, 1);
    assert_eq!(row.operation, FeatureOperation::BooleanSubtract);
    assert_eq!(row.target, body);
    assert_eq!(row.inputs, vec![profile]);
    assert_eq!(row.value, Some(depth), "the blind depth is recorded");
    assert!(!row.symmetric, "a blind cut is one-sided");
}

/// The base `EXTRUDE 20` and the blind `EXTRUDECUT 8` both run for real and
/// record their history rows.
#[test]
fn a_real_extrude_base_and_blind_cut_record_their_depth() {
    let mut controller = base_controller();
    let body = extrude_base(&mut controller, EXTRUDE_DISTANCE);
    assert_eq!(
        controller.session.feature_history.len(),
        1,
        "one applied base row"
    );
    assert_base_row(&controller, body, EXTRUDE_DISTANCE);
    let base_volume = RECT_WIDTH * RECT_HEIGHT * EXTRUDE_DISTANCE;
    assert_near(
        massprop_volume(&mut controller, body),
        base_volume,
        "base EXTRUDE volume",
    );

    let profile = create_circle_profile(&mut controller);
    assert_eq!(
        controller.session.feature_history.len(),
        1,
        "CIRCLE is not an applied feature"
    );
    select_for_cut(&mut controller, body, profile);
    let outcome = extrude_cut(
        &mut controller,
        CommandPayload::ExtrudeCutDepth(BLIND_DEPTH),
    );
    assert_eq!(
        outcome.objects,
        vec![ObjectId(body.0)],
        "the cut replaces the target body"
    );
    assert_eq!(
        controller.session.feature_history.len(),
        2,
        "the cut appends one history row"
    );
    assert_blind_cut_row(&controller, body, profile, BLIND_DEPTH);

    let expected = base_volume - cylinder_volume(BLIND_DEPTH);
    assert_near(
        massprop_volume(&mut controller, body),
        expected,
        "blind EXTRUDECUT volume",
    );
    assert!(
        stored_brep(&controller, body).kernel_record.is_some(),
        "a single-shell blind cut keeps its kernel record"
    );
}

/// `FEATUREEDIT` on the base row re-runs the real base extrusion and replays
/// the real blind cut at its recorded depth, not through-all.
#[test]
fn feature_edit_of_the_base_replays_the_real_blind_cut_at_its_depth() {
    let mut controller = base_controller();
    let body = extrude_base(&mut controller, EXTRUDE_DISTANCE);
    let profile = create_circle_profile(&mut controller);
    select_for_cut(&mut controller, body, profile);
    extrude_cut(
        &mut controller,
        CommandPayload::ExtrudeCutDepth(BLIND_DEPTH),
    );
    assert_near(
        massprop_volume(&mut controller, body),
        RECT_WIDTH * RECT_HEIGHT * EXTRUDE_DISTANCE - cylinder_volume(BLIND_DEPTH),
        "blind cut before FEATUREEDIT",
    );

    let before_revision = revision_of(&controller);
    let before_undo = undo_depth(&controller);
    let outcome = feature_edit(&mut controller, 0, EDITED_EXTRUDE_DISTANCE);
    assert_eq!(
        outcome.objects,
        vec![ObjectId(body.0)],
        "the rebuild replaces the target body"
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
    assert_base_row(&controller, body, EDITED_EXTRUDE_DISTANCE);
    assert_blind_cut_row(&controller, body, profile, BLIND_DEPTH);
    assert!(
        !controller.session.feature_history[1].symmetric,
        "the replayed cut stays one-sided"
    );

    let brep = stored_brep(&controller, body);
    assert!(
        brep.kernel_record.is_some(),
        "the rebuilt blind-cut body keeps its kernel record"
    );
    let expected =
        RECT_WIDTH * RECT_HEIGHT * EDITED_EXTRUDE_DISTANCE - cylinder_volume(BLIND_DEPTH);
    assert_near(
        massprop_volume(&mut controller, body),
        expected,
        "rebuilt blind-cut volume",
    );
}

/// The same base edit must keep a blind cut blind and a through-all cut
/// through-all, so the two rebuilt volumes differ by the uncut depth.
#[test]
fn a_blind_cut_and_a_through_all_cut_differ_after_the_same_base_edit() {
    let mut blind = base_controller();
    let blind_body = extrude_base(&mut blind, EXTRUDE_DISTANCE);
    let blind_profile = create_circle_profile(&mut blind);
    select_for_cut(&mut blind, blind_body, blind_profile);
    extrude_cut(&mut blind, CommandPayload::ExtrudeCutDepth(BLIND_DEPTH));
    feature_edit(&mut blind, 0, EDITED_EXTRUDE_DISTANCE);
    let blind_volume = massprop_volume(&mut blind, blind_body);
    let blind_expected =
        RECT_WIDTH * RECT_HEIGHT * EDITED_EXTRUDE_DISTANCE - cylinder_volume(BLIND_DEPTH);
    assert_near(
        blind_volume,
        blind_expected,
        "rebuilt blind cut closed form",
    );
    assert_base_row(&blind, blind_body, EDITED_EXTRUDE_DISTANCE);
    assert_blind_cut_row(&blind, blind_body, blind_profile, BLIND_DEPTH);

    let mut through = base_controller();
    let through_body = extrude_base(&mut through, EXTRUDE_DISTANCE);
    let through_profile = create_circle_profile(&mut through);
    select_for_cut(&mut through, through_body, through_profile);
    extrude_cut(&mut through, CommandPayload::None);
    let cut_row = through
        .session
        .feature_history
        .get(1)
        .expect("the through-all cut row");
    assert_eq!(cut_row.value, None, "through-all records no request depth");
    assert!(!cut_row.symmetric, "a bare through-all cut is one-sided");
    feature_edit(&mut through, 0, EDITED_EXTRUDE_DISTANCE);
    let through_volume = massprop_volume(&mut through, through_body);
    let through_expected = RECT_WIDTH * RECT_HEIGHT * EDITED_EXTRUDE_DISTANCE
        - cylinder_volume(EDITED_EXTRUDE_DISTANCE);
    assert_near(
        through_volume,
        through_expected,
        "rebuilt through-all cut closed form",
    );
    assert_base_row(&through, through_body, EDITED_EXTRUDE_DISTANCE);
    assert_eq!(
        through.session.feature_history[1].value, None,
        "a through-all row stays through-all"
    );
    assert_ne!(
        blind_volume, through_volume,
        "blind and through-all rebuilds differ"
    );
    assert!(
        (through_expected - blind_expected).abs() > 100.0,
        "the closed forms differ by the uncut depth: {through_expected} vs {blind_expected}"
    );
}

/// One undo restores the pre-edit blind-cut body exactly; the base row's
/// distance is re-derived from the restored geometry and the cut keeps its
/// recorded blind depth.
#[test]
fn undo_after_feature_edit_restores_the_blind_cut_geometry_and_history() {
    let mut controller = base_controller();
    let body = extrude_base(&mut controller, EXTRUDE_DISTANCE);
    let profile = create_circle_profile(&mut controller);
    select_for_cut(&mut controller, body, profile);
    extrude_cut(
        &mut controller,
        CommandPayload::ExtrudeCutDepth(BLIND_DEPTH),
    );
    let before_brep = stored_brep(&controller, body);
    let before_revision = revision_of(&controller);
    let before_undo = undo_depth(&controller);

    feature_edit(&mut controller, 0, EDITED_EXTRUDE_DISTANCE);
    let edited_expected =
        RECT_WIDTH * RECT_HEIGHT * EDITED_EXTRUDE_DISTANCE - cylinder_volume(BLIND_DEPTH);
    assert_near(
        massprop_volume(&mut controller, body),
        edited_expected,
        "volume after FEATUREEDIT",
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
        Some(BLIND_DEPTH),
        "the blind depth stays recorded after undo"
    );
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
    let restored_expected =
        RECT_WIDTH * RECT_HEIGHT * EXTRUDE_DISTANCE - cylinder_volume(BLIND_DEPTH);
    assert_near(
        massprop_volume(&mut controller, body),
        restored_expected,
        "volume after undo",
    );
}

/// A snapshot reopen keeps the edited base row and the blind depth, measures
/// the same volume, and a further real-kernel `FEATUREEDIT` still replays the
/// cut blind at 8.
#[test]
fn a_reopened_extrude_blind_cut_chain_rebuilds_blind() {
    let mut controller = base_controller();
    let body = extrude_base(&mut controller, EXTRUDE_DISTANCE);
    let profile = create_circle_profile(&mut controller);
    select_for_cut(&mut controller, body, profile);
    extrude_cut(
        &mut controller,
        CommandPayload::ExtrudeCutDepth(BLIND_DEPTH),
    );
    feature_edit(&mut controller, 0, EDITED_EXTRUDE_DISTANCE);
    let edited_expected =
        RECT_WIDTH * RECT_HEIGHT * EDITED_EXTRUDE_DISTANCE - cylinder_volume(BLIND_DEPTH);
    assert_near(
        massprop_volume(&mut controller, body),
        edited_expected,
        "blind rebuild before snapshot",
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
    {
        let base_row = reopened
            .session
            .feature_history
            .first()
            .expect("the base row");
        assert_eq!(base_row.order, 0);
        assert_eq!(base_row.operation, FeatureOperation::Extrude);
        assert_eq!(base_row.target, body);
        assert_eq!(base_row.value, Some(EDITED_EXTRUDE_DISTANCE));
        assert!(!base_row.symmetric);
        let cut_row = reopened
            .session
            .feature_history
            .get(1)
            .expect("the cut row");
        assert_eq!(cut_row.order, 1);
        assert_eq!(cut_row.operation, FeatureOperation::BooleanSubtract);
        assert_eq!(cut_row.target, body);
        assert_eq!(cut_row.inputs, vec![profile]);
        assert_eq!(cut_row.value, Some(BLIND_DEPTH));
        assert!(!cut_row.symmetric);
    }
    let reopened_brep = stored_brep(&reopened, body);
    assert!(
        reopened_brep.kernel_record.is_some(),
        "the rebuilt body's kernel record survives reopen"
    );
    assert_near(
        massprop_volume(&mut reopened, body),
        edited_expected,
        "reopened blind-cut volume",
    );

    let outcome = feature_edit(&mut reopened, 0, REOPENED_EDIT_DISTANCE);
    assert_eq!(
        outcome.objects,
        vec![ObjectId(body.0)],
        "the reopened rebuild replaces the target body"
    );
    assert_eq!(
        reopened.session.feature_history[0].value,
        Some(REOPENED_EDIT_DISTANCE)
    );
    assert_eq!(
        reopened.session.feature_history[1].value,
        Some(BLIND_DEPTH),
        "the reopened rebuild keeps the blind depth"
    );
    let reopened_expected =
        RECT_WIDTH * RECT_HEIGHT * REOPENED_EDIT_DISTANCE - cylinder_volume(BLIND_DEPTH);
    assert_near(
        massprop_volume(&mut reopened, body),
        reopened_expected,
        "reopened rebuild volume",
    );
}
