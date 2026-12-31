//! `INTERFERE` / `SLICE` through the **real** `solidcore` modeler.
//!
//! Linux x86-64 contract only: the exact intersection/split volumes are checked
//! against known closed-form box values. This is the kernel contract, not a
//! product acceptance; no GPU, window or non-Linux carrier is involved.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    Command, CommandId, CommandPayload, ExtendedCommandId, SelectionSet, ToolParameter, ToolValue,
};
use cad_domain::{
    DocumentId, EntityId, InstancePath, Point3, SelectionRef, SemanticGeometry, ViewportId,
};
use cad_kernel_adapter::SolidModeler;
use cad_kernel_solidcore::{SolidCoreModeler, SolidCoreTessellator};

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn modeler_controller() -> HostController {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let modeler: Arc<dyn SolidModeler> = Arc::new(SolidCoreModeler::new());
    controller.application.set_solid_modeler(Some(modeler));
    controller
        .application
        .set_solid_tessellator(Some(Arc::new(SolidCoreTessellator::new())));
    controller
}

fn command(
    document: DocumentId,
    viewport: ViewportId,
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

fn run(
    controller: &mut HostController,
    id: CommandId,
    payload: CommandPayload,
) -> cad_domain::CadResult<cad_app::CommandOutcome> {
    controller.application.execute(
        &mut controller.session,
        command(controller.document_id, controller.viewport_id, id, payload),
    )
}

fn create_box(controller: &mut HostController, min: Point3, max: Point3) -> EntityId {
    let outcome = run(
        controller,
        CommandId::Extended(ExtendedCommandId::Box),
        CommandPayload::Points(vec![min, max]),
    )
    .expect("BOX creates a real body");
    assert_eq!(outcome.objects.len(), 1);
    EntityId(outcome.objects[0].0)
}

fn select(controller: &mut HostController, ids: &[EntityId]) {
    controller.session.selection = SelectionSet::from_refs(ids.iter().map(|id| SelectionRef {
        document: controller.document_id,
        entity: *id,
        instance: InstancePath::default(),
        sub_element: None,
    }));
}

fn solid_ids(controller: &HostController) -> Vec<EntityId> {
    controller.application.workspace.documents[&controller.document_id]
        .drawing
        .entities()
        .filter(|entity| entity.object.type_key == "AcDb3dSolid")
        .map(|entity| entity.id)
        .collect()
}

fn massprop_volume(controller: &mut HostController, id: EntityId) -> f64 {
    select(controller, &[id]);
    let outcome = run(controller, CommandId::MassProp, CommandPayload::None)
        .expect("MASSPROP measures the real body");
    let row = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "massprop.object")
        .unwrap_or_else(|| panic!("no massprop.object row for {}", id.0));
    let start = row
        .message
        .find("volume=")
        .unwrap_or_else(|| panic!("no volume in: {}", row.message))
        + "volume=".len();
    let rest = &row.message[start..];
    let end = rest
        .find(' ')
        .unwrap_or_else(|| panic!("unterminated volume in: {}", row.message));
    rest[..end]
        .parse()
        .unwrap_or_else(|error| panic!("volume {:?}: {error}", &rest[..end]))
}

fn revision(controller: &HostController) -> cad_domain::Revision {
    controller.application.workspace.documents[&controller.document_id]
        .drawing
        .revision()
}

#[test]
fn interfere_reports_the_real_intersection_and_creates_it_when_requested() {
    let mut controller = modeler_controller();
    let a = create_box(&mut controller, p(0.0, 0.0, 0.0), p(2.0, 2.0, 2.0));
    let b = create_box(&mut controller, p(1.0, 1.0, 1.0), p(3.0, 3.0, 3.0));
    let before_revision = revision(&controller);
    select(&mut controller, &[a, b]);

    // Default (No): report only, no write and no undo entry.
    let report = run(
        &mut controller,
        CommandId::Extended(ExtendedCommandId::Interfere),
        CommandPayload::None,
    )
    .expect("INTERFERE report");
    assert!(report.changes.is_none());
    assert_eq!(revision(&controller), before_revision);
    assert_eq!(solid_ids(&controller).len(), 2, "report creates nothing");
    let volume = report
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "interference.volume")
        .expect("exact volume row");
    assert!(
        volume.message.contains("volume=1.000000"),
        "{}",
        volume.message
    );
    assert!(
        volume.message.contains("surface_area=6.000000"),
        "{}",
        volume.message
    );
    assert!(
        volume
            .message
            .contains("centroid=(1.500000, 1.500000, 1.500000)"),
        "{}",
        volume.message
    );

    // Yes: one real intersection solid on the first entity's layer.
    controller
        .session
        .set_tool_parameter(ToolParameter::InterfereCreate, ToolValue::Flag(true))
        .expect("Work-mode create flag");
    select(&mut controller, &[a, b]);
    let created = run(
        &mut controller,
        CommandId::Extended(ExtendedCommandId::Interfere),
        CommandPayload::None,
    )
    .expect("INTERFERE create");
    assert_eq!(
        created.objects.len(),
        1,
        "one solid for the one overlapping pair"
    );
    let new_id = EntityId(created.objects[0].0);
    assert_ne!(new_id, a);
    assert_ne!(new_id, b);
    assert_eq!(solid_ids(&controller).len(), 3);
    let first_layer = controller.application.workspace.documents[&controller.document_id]
        .drawing
        .entity(a)
        .expect("first source exists")
        .layer;
    let new_row = controller.application.workspace.documents[&controller.document_id]
        .drawing
        .entity(new_id)
        .expect("created row exists");
    assert_eq!(new_row.object.type_key, "AcDb3dSolid");
    assert_eq!(
        new_row.layer, first_layer,
        "inherits the first entity layer"
    );
    assert!(matches!(new_row.geometry, SemanticGeometry::Body3d(_)));
    assert!((massprop_volume(&mut controller, new_id) - 1.0).abs() < 1e-6);

    run(&mut controller, CommandId::Undo, CommandPayload::None).expect("undo");
    assert_eq!(
        solid_ids(&controller).len(),
        2,
        "one undo removes the created solid"
    );
    assert!(
        controller.application.workspace.documents[&controller.document_id]
            .drawing
            .entity(new_id)
            .is_none()
    );
    run(&mut controller, CommandId::Redo, CommandPayload::None).expect("redo");
    assert_eq!(
        solid_ids(&controller).len(),
        3,
        "redo restores the created solid"
    );
}

#[test]
fn interfere_disjoint_real_boxes_report_no_interference() {
    let mut controller = modeler_controller();
    let a = create_box(&mut controller, p(0.0, 0.0, 0.0), p(2.0, 2.0, 2.0));
    let b = create_box(&mut controller, p(3.0, 0.0, 0.0), p(5.0, 2.0, 2.0));
    controller
        .session
        .set_tool_parameter(ToolParameter::InterfereCreate, ToolValue::Flag(true))
        .expect("Work-mode create flag");
    select(&mut controller, &[a, b]);
    let outcome = run(
        &mut controller,
        CommandId::Extended(ExtendedCommandId::Interfere),
        CommandPayload::None,
    )
    .expect("INTERFERE");
    assert!(
        outcome.changes.is_none(),
        "non-overlapping pairs create nothing"
    );
    assert_eq!(solid_ids(&controller).len(), 2);
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "interference.none"));
    assert!(!outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "interference.volume"));
}

#[test]
fn slice_real_box_by_its_mid_plane_yields_two_exact_halves_with_one_undo() {
    let mut controller = modeler_controller();
    let source = create_box(&mut controller, p(0.0, 0.0, 0.0), p(2.0, 2.0, 2.0));
    let source_layer = controller.application.workspace.documents[&controller.document_id]
        .drawing
        .entity(source)
        .expect("box row")
        .layer;
    let before_revision = revision(&controller);
    select(&mut controller, &[source]);
    let outcome = run(
        &mut controller,
        CommandId::Extended(ExtendedCommandId::Slice),
        CommandPayload::Points(vec![p(0.0, 0.0, 1.0), p(1.0, 0.0, 1.0), p(0.0, 1.0, 1.0)]),
    )
    .expect("SLICE");
    assert_eq!(outcome.objects.len(), 2, "two exact halves");
    assert!(outcome.changes.is_some());
    assert_eq!(
        revision(&controller).0,
        before_revision.0 + 1,
        "one revision"
    );
    let ids: Vec<EntityId> = solid_ids(&controller);
    assert_eq!(ids.len(), 2, "the source is replaced by both halves");
    assert!(!ids.contains(&source));
    let mut total = 0.0;
    for id in &outcome.objects {
        let id = EntityId(id.0);
        let row = controller.application.workspace.documents[&controller.document_id]
            .drawing
            .entity(id)
            .expect("half exists");
        assert_eq!(row.object.type_key, "AcDb3dSolid");
        assert_eq!(row.layer, source_layer, "the source layer is preserved");
        let volume = massprop_volume(&mut controller, id);
        assert!(
            (volume - 4.0).abs() < 1e-6,
            "each half has volume 4, got {volume}"
        );
        total += volume;
    }
    assert!(
        (total - 8.0).abs() < 1e-6,
        "halves sum to the source volume 8"
    );

    run(&mut controller, CommandId::Undo, CommandPayload::None).expect("undo");
    assert_eq!(
        solid_ids(&controller).len(),
        1,
        "one undo restores only the source"
    );
    assert!(
        controller.application.workspace.documents[&controller.document_id]
            .drawing
            .entity(source)
            .is_some()
    );
    run(&mut controller, CommandId::Redo, CommandPayload::None).expect("redo");
    assert_eq!(
        solid_ids(&controller).len(),
        2,
        "redo returns to the two halves"
    );
}

#[test]
fn slice_real_plane_outside_or_tangent_refuses_and_writes_nothing() {
    let mut controller = modeler_controller();
    let source = create_box(&mut controller, p(0.0, 0.0, 0.0), p(2.0, 2.0, 2.0));
    let before_revision = revision(&controller);
    let undo_before = controller.application.can_undo(&controller.document_id);
    for z in [3.0, 2.0] {
        select(&mut controller, &[source]);
        let error = run(
            &mut controller,
            CommandId::Extended(ExtendedCommandId::Slice),
            CommandPayload::Points(vec![p(0.0, 0.0, z), p(1.0, 0.0, z), p(0.0, 1.0, z)]),
        )
        .expect_err("a plane outside or tangent to the box does not split it");
        assert!(
            error.to_string().contains("slice.plane_no_intersection"),
            "z={z}: {error}"
        );
        assert_eq!(
            revision(&controller),
            before_revision,
            "refusal writes nothing"
        );
        assert_eq!(solid_ids(&controller), vec![source]);
        assert_eq!(
            controller.application.can_undo(&controller.document_id),
            undo_before,
            "the refusal adds no undo entry"
        );
    }
}
