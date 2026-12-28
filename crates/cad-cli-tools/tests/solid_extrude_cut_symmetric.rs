//! `EXTRUDECUT SYMMETRIC <total>` geometry through the **real** `solidcore`
//! modeler.
//!
//! The command-layer cutter arithmetic is pinned with a fake modeler in
//! `crates/cad-app/tests/extrude_cut_symmetric.rs`; this file closes the
//! real-kernel gap: an 80 × 60 rectangle extruded 40 (base row order 0) with a
//! r = 15 circle profile at z = 10 is cut with `SYMMETRIC 30`. The centred
//! cutter spans z = -5..25 and opens the bottom face, so the removed volume is
//! the box overlap `π·15²·25` (the solidcore seam maps single shells only and
//! refuses a sealed internal cavity). A one-sided blind depth of 30 from the
//! same profile spans z = 10..40 and removes 30 heights, proving the symmetric
//! form uses the total width. The test also covers an oversized total at the
//! mid-plane (cuts through), a `FEATUREEDIT` of the symmetric row to total
//! width 20, one-undo restoration, a snapshot reopen and invalid totals refused
//! before any write.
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
    BrepData, CadError, DatabaseId, EntityId, InstancePath, LayerId, ObjectId, Point3, Revision,
    SelectionRef, SemanticGeometry, SpaceId, TaskStamp,
};
use cad_kernel_adapter::{execute_solid, SolidModeler, SolidOperation, SolidRequest};
use cad_kernel_solidcore::{SolidCoreModeler, SolidCoreTessellator};

/// The 80 × 60 × 40 extruded box the circle cuts into.
const BOX_VOLUME: f64 = 192_000.0;
/// The base profile is an 80 × 60 rectangle in z = 0.
const RECT_WIDTH: f64 = 80.0;
const RECT_HEIGHT: f64 = 60.0;
/// The base extrusion height (the target box spans z in [0, 40]).
const EXTRUDE_DISTANCE: f64 = 40.0;
/// The circle profile's radius (`(40, 30, z)` to `(55, 30, z)`).
const PROFILE_RADIUS: f64 = 15.0;
/// The box's mid-plane profile height (the through-all comparison fixture).
const PROFILE_Z: f64 = 20.0;
/// A profile height whose symmetric total opens the bottom face (no cavity).
const EDGE_PROFILE_Z: f64 = 10.0;
/// The centred cutter's total width.
const SYMMETRIC_TOTAL: f64 = 30.0;
/// The edited centred cutter's total width (opens the bottom face).
const EDITED_WIDTH: f64 = 20.0;
/// Mass integration requests `1e-6` relative accuracy; assert the same.
const VOLUME_RELATIVE_TOLERANCE: f64 = 1e-6;
/// The four LINE rows of the base profile.
const PROFILE_LINE_IDS: [u128; 4] = [1, 2, 3, 4];
const RECTANGLE_EDGES: [([f64; 3], [f64; 3]); 4] = [
    ([0.0, 0.0, 0.0], [RECT_WIDTH, 0.0, 0.0]),
    ([RECT_WIDTH, 0.0, 0.0], [RECT_WIDTH, RECT_HEIGHT, 0.0]),
    ([RECT_WIDTH, RECT_HEIGHT, 0.0], [0.0, RECT_HEIGHT, 0.0]),
    ([0.0, RECT_HEIGHT, 0.0], [0.0, 0.0, 0.0]),
];

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn command(
    document: cad_domain::DocumentId,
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

/// A blank controller whose drawing holds the 80 × 60 closed rectangle at z = 0,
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

/// Run the user `EXTRUDE` over the four rectangle lines at `EXTRUDE_DISTANCE`
/// and return the new base body's id.
fn extrude_base(controller: &mut HostController) -> EntityId {
    let document = controller.document_id;
    let refs: Vec<SelectionRef> = PROFILE_LINE_IDS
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
            ToolValue::Number(EXTRUDE_DISTANCE),
        )
        .expect("a positive extrude distance is legal");
    let outcome = execute(
        controller,
        CommandId::Extended(ExtendedCommandId::Extrude),
        CommandPayload::ProfileRefs(refs.clone()),
    )
    .expect("EXTRUDE");
    assert_eq!(outcome.objects.len(), 1, "one new base body");
    EntityId(outcome.objects[0].0)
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

/// One real 80 × 60 × 40 extruded box (base row order 0) and one real r = 15
/// circle profile in the XY plane at `profile_z`, centred at (40, 30).
fn cut_fixture(profile_z: f64) -> (HostController, EntityId, EntityId) {
    let mut controller = base_controller();
    let body = extrude_base(&mut controller);
    let circle_out = execute(
        &mut controller,
        CommandId::CreateCircle,
        CommandPayload::Points(vec![p(40.0, 30.0, profile_z), p(55.0, 30.0, profile_z)]),
    )
    .expect("CIRCLE");
    let profile = EntityId(circle_out.objects[0].0);
    (controller, body, profile)
}

fn select_entities(controller: &mut HostController, ids: &[EntityId]) {
    let document = controller.document_id;
    controller.session.selection = SelectionSet::from_refs(ids.iter().map(|entity| SelectionRef {
        document,
        entity: *entity,
        instance: InstancePath::default(),
        sub_element: None,
    }));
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

fn try_extrude_cut(
    controller: &mut HostController,
    payload: CommandPayload,
) -> cad_domain::CadResult<cad_app::CommandOutcome> {
    execute(
        controller,
        CommandId::Extended(ExtendedCommandId::ExtrudeCut),
        payload,
    )
}

fn try_feature_edit(
    controller: &mut HostController,
    order: u32,
    value: f64,
) -> cad_domain::CadResult<cad_app::CommandOutcome> {
    execute(
        controller,
        CommandId::FeatureEdit,
        CommandPayload::FeatureEdit(FeatureEditInput {
            order,
            value,
            mode: None,
        }),
    )
}

fn feature_edit(
    controller: &mut HostController,
    order: u32,
    value: f64,
) -> cad_app::CommandOutcome {
    try_feature_edit(controller, order, value).expect("FEATUREEDIT")
}

fn refusal(error: CadError) -> String {
    match error {
        CadError::InvalidInput(text) | CadError::Unsupported(text) => text,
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

fn face_count(brep: &BrepData) -> usize {
    brep.shells.iter().map(|shell| shell.faces.len()).sum()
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

/// Kernel `MassProperties` at density 1: volume and centroid of the stored body.
fn measure(controller: &HostController, id: EntityId) -> (f64, Point3) {
    let brep = stored_brep(controller, id);
    let modeler = SolidCoreModeler::new();
    let outcome = execute_solid(
        &modeler,
        &SolidRequest {
            stamp: TaskStamp::new(controller.document_id, 1),
            operation: SolidOperation::MassProperties {
                brep: &brep,
                density: 1.0,
            },
        },
        &|| false,
    )
    .expect("mass properties")
    .outcome;
    let Some(mass) = outcome.mass() else {
        panic!("no mass answer: {outcome:?}");
    };
    (mass.volume, mass.centroid)
}

/// Run the user `MASSPROP` command on one stored body and return its
/// `massprop.object` row.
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
    outcome
        .diagnostics
        .into_iter()
        .find(|diagnostic| diagnostic.code == "massprop.object")
        .unwrap_or_else(|| panic!("no massprop.object row"))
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

fn display_bounds(controller: &HostController, id: EntityId) -> (Point3, Point3) {
    let entity = controller.application.workspace.documents[&controller.document_id]
        .drawing
        .entity(id)
        .expect("the body row exists");
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        panic!("entity {} is not a body", id.0);
    };
    let vertices = &body.display.mesh.vertices;
    let first = *vertices.first().expect("display mesh vertices");
    let mut min = first;
    let mut max = first;
    for vertex in vertices {
        min.x = min.x.min(vertex.x);
        min.y = min.y.min(vertex.y);
        min.z = min.z.min(vertex.z);
        max.x = max.x.max(vertex.x);
        max.y = max.y.max(vertex.y);
        max.z = max.z.max(vertex.z);
    }
    (min, max)
}

fn assert_near(actual: f64, expected: f64, context: &str) {
    let error = (actual - expected).abs();
    let relative = error / expected.abs();
    assert!(
        relative <= VOLUME_RELATIVE_TOLERANCE,
        "{context}: {actual} vs {expected} (absolute {error:e}, relative {relative:e})"
    );
}

fn assert_box_bounds(controller: &HostController, id: EntityId, context: &str) {
    let (min, max) = display_bounds(controller, id);
    for (label, actual, want) in [
        ("min.x", min.x, 0.0),
        ("min.y", min.y, 0.0),
        ("min.z", min.z, 0.0),
        ("max.x", max.x, 80.0),
        ("max.y", max.y, 60.0),
        ("max.z", max.z, 40.0),
    ] {
        assert!(
            (actual - want).abs() < 1e-6,
            "{context}: {label} {actual} vs {want}"
        );
    }
}

fn cylinder_volume(height: f64) -> f64 {
    PI * PROFILE_RADIUS * PROFILE_RADIUS * height
}

fn assert_symmetric_history(
    controller: &HostController,
    body: EntityId,
    profile: EntityId,
    total: f64,
) {
    assert_eq!(
        controller.session.feature_history.len(),
        2,
        "the base extrude row and the cut row"
    );
    let row = controller
        .session
        .feature_history
        .last()
        .expect("one applied feature row");
    assert_eq!(row.order, 1, "the cut row follows the base extrude");
    assert_eq!(row.operation, FeatureOperation::BooleanSubtract);
    assert_eq!(row.target, body);
    assert_eq!(row.inputs, vec![profile]);
    assert_eq!(row.value, Some(total), "the total width is recorded");
    assert!(row.symmetric, "the symmetric form records symmetric = true");
}

fn select_for_cut(controller: &mut HostController, body: EntityId, profile: EntityId) {
    select_entities(controller, &[body, profile]);
}

/// Build the box + z=10 circle + `SYMMETRIC 30` chain.
fn symmetric_fixture() -> (HostController, EntityId, EntityId) {
    let (mut controller, body, profile) = cut_fixture(EDGE_PROFILE_Z);
    select_for_cut(&mut controller, body, profile);
    extrude_cut(
        &mut controller,
        CommandPayload::ExtrudeCutSymmetric(SYMMETRIC_TOTAL),
    );
    (controller, body, profile)
}

#[test]
fn symmetric_total_width_removes_the_full_centred_cylinder_volume() {
    let (mut controller, body, profile) = cut_fixture(EDGE_PROFILE_Z);
    let (before_volume, _) = measure(&controller, body);
    assert_near(before_volume, BOX_VOLUME, "box baseline volume");
    let before_brep = stored_brep(&controller, body);
    let before_faces = face_count(&before_brep);
    let before_revision = revision_of(&controller);
    let before_undo = undo_depth(&controller);
    select_for_cut(&mut controller, body, profile);

    let outcome = extrude_cut(
        &mut controller,
        CommandPayload::ExtrudeCutSymmetric(SYMMETRIC_TOTAL),
    );
    assert_eq!(outcome.objects, vec![ObjectId(body.0)]);
    assert!(outcome.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "extrudecut.applied"
            && diagnostic.message.contains("symmetrically")
            && diagnostic.message.contains("total width 30")
    }));
    assert_eq!(
        revision_of(&controller),
        Revision(before_revision.0 + 1),
        "exactly one revision bump"
    );
    assert_eq!(
        undo_depth(&controller),
        before_undo + 1,
        "exactly one undo entry"
    );

    let after_brep = stored_brep(&controller, body);
    assert_ne!(after_brep, before_brep, "the exact body changed");
    assert!(after_brep.kernel_record.is_some(), "kernel record kept");
    assert!(
        face_count(&after_brep) > before_faces,
        "the hole adds faces"
    );

    // z=-5..25 intersects the box in z=0..25: 25 heights open at the bottom.
    let removed = cylinder_volume(25.0);
    let expected = BOX_VOLUME - removed;
    let expected_centroid_z = (BOX_VOLUME * 20.0 - removed * 12.5) / expected;
    let (volume, centroid) = measure(&controller, body);
    assert_near(volume, expected, "symmetric total 30 volume");
    assert!(
        (centroid.z - expected_centroid_z).abs() < 1e-3,
        "the symmetric overlap keeps centroid z {} vs {expected_centroid_z}",
        centroid.z
    );
    assert_near(
        massprop_volume(&mut controller, body),
        expected,
        "MASSPROP reports the symmetric-cut volume",
    );
    assert_box_bounds(&controller, body, "symmetric total 30");
    assert_symmetric_history(&controller, body, profile, SYMMETRIC_TOTAL);

    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    assert_eq!(
        stored_brep(&controller, body),
        before_brep,
        "one undo restores the uncut solid exactly"
    );
    let (volume, _) = measure(&controller, body);
    assert_near(volume, BOX_VOLUME, "volume after undo");
}

#[test]
fn symmetric_total_width_differs_from_a_one_sided_blind_depth() {
    let (mut symmetric_controller, symmetric_body, symmetric_profile) = cut_fixture(EDGE_PROFILE_Z);
    select_for_cut(&mut symmetric_controller, symmetric_body, symmetric_profile);
    extrude_cut(
        &mut symmetric_controller,
        CommandPayload::ExtrudeCutSymmetric(SYMMETRIC_TOTAL),
    );
    let (symmetric_volume, symmetric_centroid) = measure(&symmetric_controller, symmetric_body);
    let symmetric_removed = cylinder_volume(25.0);
    let symmetric_expected = BOX_VOLUME - symmetric_removed;
    assert_near(symmetric_volume, symmetric_expected, "symmetric volume");
    let symmetric_centroid_z = (BOX_VOLUME * 20.0 - symmetric_removed * 12.5) / symmetric_expected;
    assert!(
        (symmetric_centroid.z - symmetric_centroid_z).abs() < 1e-3,
        "symmetric centroid z {} vs {symmetric_centroid_z}",
        symmetric_centroid.z
    );

    // The same total as a one-sided blind depth from z=10 toward +Z spans
    // z=10..40 and removes the full 30 heights (open at the top face).
    let (mut blind_controller, blind_body, blind_profile) = cut_fixture(EDGE_PROFILE_Z);
    select_for_cut(&mut blind_controller, blind_body, blind_profile);
    extrude_cut(
        &mut blind_controller,
        CommandPayload::ExtrudeCutDepth(SYMMETRIC_TOTAL),
    );
    let (blind_volume, blind_centroid) = measure(&blind_controller, blind_body);
    let blind_expected = BOX_VOLUME - cylinder_volume(30.0);
    assert_near(blind_volume, blind_expected, "one-sided blind volume");
    let removed = cylinder_volume(30.0);
    let expected_centroid_z = (BOX_VOLUME * 20.0 - removed * 25.0) / blind_expected;
    assert!(
        (blind_centroid.z - expected_centroid_z).abs() < 1e-3,
        "one-sided blind centroid z {} vs {expected_centroid_z}",
        blind_centroid.z
    );
    assert!(
        blind_centroid.z < 20.0,
        "removing only the upper overlap lowers the centroid"
    );
    assert!(
        (symmetric_volume - blind_volume).abs() > 100.0,
        "symmetric 30 and one-sided 30 must remove different volumes: \
         {symmetric_volume} vs {blind_volume}"
    );
    assert_symmetric_history(
        &symmetric_controller,
        symmetric_body,
        symmetric_profile,
        SYMMETRIC_TOTAL,
    );
    let blind_row = blind_controller
        .session
        .feature_history
        .last()
        .expect("blind cut row");
    assert_eq!(blind_row.value, Some(SYMMETRIC_TOTAL));
    assert!(!blind_row.symmetric, "the blind depth stays one-sided");
}

#[test]
fn a_symmetric_total_passing_the_box_thickness_cuts_through() {
    let (mut controller, body, profile) = cut_fixture(PROFILE_Z);
    select_for_cut(&mut controller, body, profile);
    extrude_cut(&mut controller, CommandPayload::ExtrudeCutSymmetric(50.0));

    let expected = BOX_VOLUME - cylinder_volume(40.0);
    let (volume, centroid) = measure(&controller, body);
    assert_near(volume, expected, "symmetric 50 cuts the full 40-thick box");
    assert!(
        (centroid.z - 20.0).abs() < 1e-3,
        "a centred full-height cut keeps the centroid at z=20, got {}",
        centroid.z
    );
    assert_box_bounds(&controller, body, "symmetric total 50");
    assert_symmetric_history(&controller, body, profile, 50.0);
}

#[test]
fn feature_edit_of_a_symmetric_cut_row_sets_a_centered_total_width() {
    let (mut controller, body, profile) = symmetric_fixture();
    let baseline = BOX_VOLUME - cylinder_volume(25.0);
    assert_near(
        massprop_volume(&mut controller, body),
        baseline,
        "symmetric cut before FEATUREEDIT",
    );
    let before_revision = revision_of(&controller);
    let before_undo = undo_depth(&controller);

    let outcome = feature_edit(&mut controller, 1, EDITED_WIDTH);
    assert_eq!(outcome.objects, vec![ObjectId(body.0)]);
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
    assert_symmetric_history(&controller, body, profile, EDITED_WIDTH);
    assert!(
        stored_brep(&controller, body).kernel_record.is_some(),
        "the rebuilt symmetric-cut body keeps its kernel record"
    );

    // z=-10..10 intersects the box in z=0..20: 20 heights open at the bottom.
    let removed = cylinder_volume(EDITED_WIDTH);
    let expected = BOX_VOLUME - removed;
    let expected_centroid_z = (BOX_VOLUME * 20.0 - removed * 10.0) / expected;
    let (volume, centroid) = measure(&controller, body);
    assert_near(volume, expected, "edited symmetric total-width volume");
    assert!(
        (centroid.z - expected_centroid_z).abs() < 1e-3,
        "the edited total width 20 gives centroid z {} vs {expected_centroid_z}",
        centroid.z
    );
    assert_box_bounds(&controller, body, "edited symmetric total 10");
}

#[test]
fn a_reopened_symmetric_cut_keeps_its_total_width_and_volume() {
    let (mut controller, body, profile) = symmetric_fixture();
    let removed = cylinder_volume(25.0);
    let expected = BOX_VOLUME - removed;
    let expected_centroid_z = (BOX_VOLUME * 20.0 - removed * 12.5) / expected;
    assert_near(
        massprop_volume(&mut controller, body),
        expected,
        "symmetric cut before snapshot",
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
    reopened
        .application
        .set_solid_modeler(Some(Arc::new(SolidCoreModeler::new())));
    reopened
        .application
        .set_solid_tessellator(Some(Arc::new(SolidCoreTessellator::new())));

    assert_eq!(reopened.session.feature_history.len(), 2);
    let row = reopened
        .session
        .feature_history
        .last()
        .expect("the cut row");
    assert_eq!(row.order, 1);
    assert_eq!(row.operation, FeatureOperation::BooleanSubtract);
    assert_eq!(row.target, body);
    assert_eq!(row.inputs, vec![profile]);
    assert_eq!(row.value, Some(SYMMETRIC_TOTAL), "the total width survives");
    assert!(row.symmetric, "the symmetric flag survives");
    assert!(
        stored_brep(&reopened, body).kernel_record.is_some(),
        "the kernel record survives reopen"
    );
    let (reopened_volume, centroid) = measure(&reopened, body);
    assert_near(reopened_volume, expected, "reopened symmetric-cut volume");
    assert!(
        (centroid.z - expected_centroid_z).abs() < 1e-3,
        "reopened symmetric cut centroid z {} vs {expected_centroid_z}",
        centroid.z
    );
    assert_box_bounds(&reopened, body, "reopened symmetric cut");
}

#[test]
fn invalid_symmetric_totals_are_refused_before_any_kernel_write() {
    let (mut controller, body, profile) = cut_fixture(PROFILE_Z);
    select_for_cut(&mut controller, body, profile);
    let before_brep = stored_brep(&controller, body);
    let before_revision = revision_of(&controller);
    let before_undo = undo_depth(&controller);
    let before_history = controller.session.feature_history.len();

    for total in [0.0, -1.0, f64::NAN, f64::INFINITY, 1_000_000.1] {
        let error = try_extrude_cut(&mut controller, CommandPayload::ExtrudeCutSymmetric(total))
            .expect_err("an invalid symmetric total is refused");
        let text = refusal(error);
        assert!(
            text.starts_with("extrudecut.depth_invalid:"),
            "total {total}: {text}"
        );
        assert_eq!(
            revision_of(&controller),
            before_revision,
            "no revision for total {total}"
        );
        assert_eq!(
            undo_depth(&controller),
            before_undo,
            "no undo entry for total {total}"
        );
        assert_eq!(
            controller.session.feature_history.len(),
            before_history,
            "no applied feature for total {total}"
        );
        assert_eq!(
            stored_brep(&controller, body),
            before_brep,
            "the body is untouched for total {total}"
        );
    }
}
