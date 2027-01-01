//! `CONVTOMESH` over a **real** `solidcore` box (Round 62).
//!
//! Evidence boundary: this is a Linux x86-64 contract test. It links the
//! pinned `solidcore` revision through `cad-kernel-solidcore` and drives
//! `cad_app::Application` directly (no GPU, no window, no carrier). It is not a
//! product acceptance: Windows/macOS/Android/Web wiring is **NOT VERIFIED**,
//! and nothing here says anything about rendering, pixels or performance.

#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn convtomesh_converts_a_real_solidcore_box_into_a_mesh_row_and_undoes() {
    let mut controller = modeler_controller();
    let document = controller.document_id;
    let viewport = controller.viewport_id;
    let outcome = controller
        .application
        .execute(
            &mut controller.session,
            command(
                document,
                viewport,
                CommandId::Extended(ExtendedCommandId::Box),
                CommandPayload::Points(vec![p(0.0, 0.0, 0.0), p(2.0, 3.0, 4.0)]),
            ),
        )
        .expect("BOX creates a real solidcore box");
    assert_eq!(outcome.objects.len(), 1);
    let body_id = EntityId(outcome.objects[0].0);
    let (display_vertices, display_triangles) = {
        let drawing = &controller.application.workspace.documents[&document].drawing;
        let entity = drawing.entity(body_id).expect("the real box row exists");
        assert_eq!(entity.object.type_key, "AcDb3dSolid");
        let SemanticGeometry::Body3d(body) = &entity.geometry else {
            panic!("BOX stores a Body3d");
        };
        (
            body.display.mesh.vertices.len(),
            body.display.mesh.triangles.len(),
        )
    };
    assert!(
        display_triangles > 0,
        "the real kernel box carries a display mesh"
    );
    select_bodies(&mut controller, &[body_id]);
    let before = revision_of(&controller);
    let outcome = controller
        .application
        .execute(
            &mut controller.session,
            command(
                document,
                viewport,
                CommandId::Extended(ExtendedCommandId::ConvertToMesh),
                CommandPayload::None,
            ),
        )
        .expect("CONVTOMESH accepts the real box");
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(revision_of(&controller), cad_domain::Revision(before.0 + 1));
    let mesh_id = EntityId(outcome.objects[0].0);
    let drawing = &controller.application.workspace.documents[&document].drawing;
    assert!(
        drawing.entity(body_id).is_none(),
        "the exact box row is replaced, never kept beside the mesh"
    );
    let mesh_entity = drawing.entity(mesh_id).expect("the mesh row exists");
    assert_eq!(mesh_entity.object.type_key, "AcDbSubDMesh");
    let SemanticGeometry::Mesh(mesh) = &mesh_entity.geometry else {
        panic!("CONVTOMESH writes a SemanticGeometry::Mesh row");
    };
    assert_eq!(mesh.vertices.len(), display_vertices);
    assert_eq!(mesh.triangles.len(), display_triangles);
    assert!(
        mesh.face_sources.is_empty(),
        "body display face sources name faces of the deleted B-rep"
    );
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    for vertex in &mesh.vertices {
        for (index, value) in [vertex.x, vertex.y, vertex.z].into_iter().enumerate() {
            min[index] = min[index].min(value);
            max[index] = max[index].max(value);
        }
    }
    for (actual, expected) in min.into_iter().zip([0.0, 0.0, 0.0]) {
        assert!(
            (actual - expected).abs() < 1e-9,
            "mesh min corner {min:?} must match the real box"
        );
    }
    for (actual, expected) in max.into_iter().zip([2.0, 3.0, 4.0]) {
        assert!(
            (actual - expected).abs() < 1e-9,
            "mesh max corner {max:?} must match the real box"
        );
    }
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "convtomesh.applied"),
        "the conversion reports its applied diagnostic"
    );
    assert!(
        controller.session.selection.refs().is_empty(),
        "the replaced body ref is dropped from the selection"
    );
    controller
        .application
        .execute(
            &mut controller.session,
            command(document, viewport, CommandId::Undo, CommandPayload::None),
        )
        .expect("undo");
    let drawing = &controller.application.workspace.documents[&document].drawing;
    assert!(
        drawing.entity(body_id).is_some(),
        "undo restores the exact solid row"
    );
    assert!(
        drawing.entity(mesh_id).is_none(),
        "undo removes the produced mesh row"
    );
}
