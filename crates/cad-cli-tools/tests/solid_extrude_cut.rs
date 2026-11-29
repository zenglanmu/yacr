//! `EXTRUDECUT` through the **real** `solidcore` modeler: a closed circle profile
//! extruded through an exact box and subtracted in one transaction.
//!
//! **Evidence boundary**: Linux x86-64 contract only (real kernel, no GPU, no
//! window, no carrier). It is not visual/pixel/performance evidence.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{Command, CommandId, CommandPayload, ExtendedCommandId, SelectionSet};
use cad_domain::{DocumentId, EntityId, InstancePath, Point3, SelectionRef, SemanticGeometry};
use cad_kernel_adapter::SolidModeler;
use cad_kernel_solidcore::{SolidCoreModeler, SolidCoreTessellator};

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

fn modeler_controller() -> HostController {
    let mut controller =
        HostController::with_blank_document([800.0, 600.0]).expect("blank document");
    let modeler: Arc<dyn SolidModeler> = Arc::new(SolidCoreModeler::new());
    controller.application.set_solid_modeler(Some(modeler));
    controller
        .application
        .set_solid_tessellator(Some(Arc::new(SolidCoreTessellator::new())));
    controller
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

fn stored_brep(controller: &HostController, id: EntityId) -> cad_domain::BrepData {
    let entity = controller.application.workspace.documents[&controller.document_id]
        .drawing
        .entity(id)
        .expect("the body row exists");
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        panic!("entity {} is not a body", id.0);
    };
    body.exact_brep().expect("the body is exact").clone()
}

fn face_count(brep: &cad_domain::BrepData) -> usize {
    brep.shells.iter().map(|shell| shell.faces.len()).sum()
}

fn revision_of(controller: &HostController) -> cad_domain::Revision {
    controller.application.workspace.documents[&controller.document_id]
        .drawing
        .revision()
}

#[test]
fn extrudecut_drills_a_real_circle_through_a_real_box_and_undo_restores_it() {
    let mut controller = modeler_controller();
    let box_out = execute(
        &mut controller,
        CommandId::Extended(ExtendedCommandId::Box),
        CommandPayload::Points(vec![p(0.0, 0.0, 0.0), p(80.0, 60.0, 40.0)]),
    )
    .expect("BOX");
    let body = EntityId(box_out.objects[0].0);
    let circle_out = execute(
        &mut controller,
        CommandId::CreateCircle,
        CommandPayload::Points(vec![p(40.0, 30.0, 0.0), p(55.0, 30.0, 0.0)]),
    )
    .expect("CIRCLE");
    let profile = EntityId(circle_out.objects[0].0);

    let before_brep = stored_brep(&controller, body);
    let before_faces = face_count(&before_brep);
    let before_revision = revision_of(&controller);
    let before_undo = controller.application.history[&controller.document_id].undo_depth();

    let document = controller.document_id;
    controller.session.selection =
        SelectionSet::from_refs([body, profile].into_iter().map(|entity| SelectionRef {
            document,
            entity,
            instance: InstancePath::default(),
            sub_element: None,
        }));
    let outcome = execute(
        &mut controller,
        CommandId::Extended(ExtendedCommandId::ExtrudeCut),
        CommandPayload::None,
    )
    .expect("EXTRUDECUT succeeds on a circle through a box");
    assert_eq!(outcome.objects, vec![cad_domain::ObjectId(body.0)]);
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "extrudecut.applied"),
        "the cut success is reported"
    );
    assert_eq!(
        revision_of(&controller),
        cad_domain::Revision(before_revision.0 + 1),
        "exactly one revision bump"
    );
    assert_eq!(
        controller.application.history[&document].undo_depth(),
        before_undo + 1,
        "exactly one undo entry"
    );
    let after_brep = stored_brep(&controller, body);
    assert!(
        face_count(&after_brep) > before_faces,
        "the hole adds faces: {} -> {}",
        before_faces,
        face_count(&after_brep)
    );
    assert_ne!(after_brep, before_brep, "the exact body changed");

    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    assert_eq!(
        stored_brep(&controller, body),
        before_brep,
        "one undo restores the solid box exactly"
    );
}
