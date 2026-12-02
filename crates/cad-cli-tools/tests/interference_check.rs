//! `INTERFERENCECHECK` through the public host controller: disjoint AABBs are a
//! no-interference proof; overlapping AABBs are only a candidate.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{Command, CommandId, CommandPayload};
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::{
    DatabaseId, EntityId, InstancePath, LayerId, Mesh, ObjectId, Point3, Revision, SelectionRef,
    SemanticGeometry, SpaceId,
};

fn cube(id: u128, min: f64, max: f64) -> DbEntity {
    let mut mesh = Mesh::default();
    for z in [min, max] {
        for y in [min, max] {
            for x in [min, max] {
                mesh.vertices.push(Point3 { x, y, z });
            }
        }
    }
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbSubDMesh".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Mesh(mesh),
        draw_order: id as i64,
    }
}

fn check(controller: &mut HostController, ids: [u128; 2]) -> cad_app::CommandOutcome {
    controller.session.selection.replace(
        ids.iter()
            .map(|id| SelectionRef {
                document: controller.document_id,
                entity: EntityId(*id),
                instance: InstancePath::default(),
                sub_element: None,
            })
            .collect::<Vec<_>>(),
    );
    controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: CommandId::InterferenceCheck,
                document: controller.document_id,
                viewport: controller.viewport_id,
                payload: CommandPayload::None,
            },
        )
        .expect("INTERFERENCECHECK")
}

#[test]
fn disjoint_boxes_prove_no_interference_and_overlap_is_only_a_candidate() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder.insert_entity(cube(10, 0.0, 1.0)).unwrap();
    builder.insert_entity(cube(20, 2.0, 3.0)).unwrap();
    builder.insert_entity(cube(30, 0.5, 1.5)).unwrap();
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(builder.finish().unwrap());
    let disjoint = check(&mut controller, [10, 20]);
    assert!(disjoint.changes.is_none());
    assert!(disjoint
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "interference.none"));
    let overlap = check(&mut controller, [10, 30]);
    let candidate = overlap
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "interference.candidate")
        .expect("candidate");
    assert!(
        candidate
            .message
            .contains("exact boolean interference is NOT IMPLEMENTED"),
        "{}",
        candidate.message
    );
}
