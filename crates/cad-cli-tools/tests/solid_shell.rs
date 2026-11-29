//! `SHELLBOX` through the **real** `solidcore` modeler.
//!
//! **Evidence boundary**: Linux x86-64 contract only (real kernel, no GPU, no
//! window, no carrier). It proves the exact box primitive + subtract composition
//! and the in-place rewrite; it is not visual/pixel/performance evidence.
//!
//! `solidcore` reports `shell: false` (no generic offset-shell), so this command
//! is deliberately a box-only first slice: the cavity box and the boolean are
//! both exact kernel operations. A cylinder is refused by name.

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

fn select_bodies(controller: &mut HostController, ids: &[EntityId]) {
    let document = controller.document_id;
    controller.session.selection = SelectionSet::from_refs(ids.iter().map(|id| SelectionRef {
        document,
        entity: *id,
        instance: InstancePath::default(),
        sub_element: None,
    }));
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
fn shellbox_hollows_a_real_box_and_undo_restores_it() {
    let mut controller = modeler_controller();
    let document = controller.document_id;
    let viewport = controller.viewport_id;
    let created = controller
        .application
        .execute(
            &mut controller.session,
            command(
                document,
                viewport,
                CommandId::Extended(ExtendedCommandId::Box),
                CommandPayload::Points(vec![p(0.0, 0.0, 0.0), p(80.0, 60.0, 40.0)]),
            ),
        )
        .expect("BOX");
    let body = EntityId(created.objects[0].0);
    select_bodies(&mut controller, &[body]);

    let before_brep = stored_brep(&controller, body);
    let before_faces = face_count(&before_brep);
    let before_revision = revision_of(&controller);
    let before_undo = controller.application.history[&document].undo_depth();

    let outcome = controller
        .application
        .execute(
            &mut controller.session,
            command(
                document,
                viewport,
                CommandId::Extended(ExtendedCommandId::Shell),
                CommandPayload::None,
            ),
        )
        .expect("SHELLBOX succeeds on an axis-aligned box");
    assert_eq!(outcome.objects, vec![cad_domain::ObjectId(body.0)]);
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "shell.applied"),
        "the shell success is reported"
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
        "the cavity adds inner faces: {} -> {}",
        before_faces,
        face_count(&after_brep)
    );
    assert_ne!(after_brep, before_brep, "the stored exact body changed");

    controller
        .application
        .execute(
            &mut controller.session,
            command(document, viewport, CommandId::Undo, CommandPayload::None),
        )
        .expect("UNDO");
    assert_eq!(
        stored_brep(&controller, body),
        before_brep,
        "one undo restores the solid box exactly"
    );
}

#[test]
fn shellbox_refuses_a_cylinder_by_name_without_writing() {
    let mut controller = modeler_controller();
    let document = controller.document_id;
    let viewport = controller.viewport_id;
    let created = controller
        .application
        .execute(
            &mut controller.session,
            command(
                document,
                viewport,
                CommandId::Extended(ExtendedCommandId::Cylinder),
                CommandPayload::Points(vec![
                    p(0.0, 0.0, 0.0),
                    p(20.0, 0.0, 0.0),
                    p(0.0, 0.0, 40.0),
                ]),
            ),
        )
        .expect("CYLINDER");
    let body = EntityId(created.objects[0].0);
    select_bodies(&mut controller, &[body]);
    let before_revision = revision_of(&controller);
    let error = controller
        .application
        .execute(
            &mut controller.session,
            command(
                document,
                viewport,
                CommandId::Extended(ExtendedCommandId::Shell),
                CommandPayload::None,
            ),
        )
        .unwrap_err();
    assert!(
        matches!(&error, cad_domain::CadError::InvalidInput(text) if text.starts_with("shell.requires_axis_aligned_box")),
        "{error:?}"
    );
    assert_eq!(
        revision_of(&controller),
        before_revision,
        "a refusal writes nothing"
    );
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
        .expect("body");
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        panic!("body");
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

#[test]
fn shellbox_removes_a_selected_side_face_with_the_real_kernel() {
    let mut controller = modeler_controller();
    let document = controller.document_id;
    let viewport = controller.viewport_id;
    let created = controller
        .application
        .execute(
            &mut controller.session,
            command(
                document,
                viewport,
                CommandId::Extended(ExtendedCommandId::Box),
                CommandPayload::Points(vec![p(0.0, 0.0, 0.0), p(80.0, 60.0, 40.0)]),
            ),
        )
        .expect("BOX");
    let body = EntityId(created.objects[0].0);
    let face = face_source(&controller, body, 0, true);
    controller.session.selection = SelectionSet::from_refs([SelectionRef {
        document,
        entity: body,
        instance: InstancePath::default(),
        sub_element: Some(face),
    }]);
    let before = stored_brep(&controller, body);
    let before_faces = face_count(&before);
    let outcome = controller
        .application
        .execute(
            &mut controller.session,
            command(
                document,
                viewport,
                CommandId::Extended(ExtendedCommandId::Shell),
                CommandPayload::None,
            ),
        )
        .expect("SHELLBOX on a selected +X face");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "shell.applied"
                && diagnostic.message.contains("+X")),
        "the success names the removed side face"
    );
    let after = stored_brep(&controller, body);
    assert!(
        face_count(&after) > before_faces,
        "the side-opening shell adds inner faces: {} -> {}",
        before_faces,
        face_count(&after)
    );
    assert_ne!(after, before);
}
