//! `MATE ANGLE` through the public host controller: the second INSERT component
//! rotates to the requested angle, and the mate row survives a snapshot install.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{AssemblyMateSpec, Command, CommandId, CommandPayload, PersistenceState};
use cad_db::{BlockDefinition, DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::assembly::MateKind;
use cad_domain::{
    BlockId, DatabaseId, EntityId, InstancePath, LayerId, ObjectId, Point3, Revision, SelectionRef,
    SemanticGeometry, SpaceId, Transform3,
};

fn insert(id: u128, at: Point3) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbBlockReference".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Insert {
            block: BlockId(7),
            transform: Transform3::translation(at),
            attributes: Vec::new(),
        },
        draw_order: id as i64,
    }
}

fn x_axis(controller: &HostController, id: u128) -> Point3 {
    let entity = controller
        .drawing()
        .expect("drawing")
        .entity(EntityId(id))
        .cloned()
        .expect("component");
    let SemanticGeometry::Insert { transform, .. } = entity.geometry else {
        panic!("not an INSERT");
    };
    Point3 {
        x: transform.matrix[0][0],
        y: transform.matrix[1][0],
        z: transform.matrix[2][0],
    }
}

#[test]
fn an_angle_mate_rotates_the_second_component_and_survives_reopen() {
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
    builder
        .insert_block(BlockDefinition {
            id: BlockId(7),
            entities: Vec::new(),
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .insert_entity(insert(
            20,
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
        ))
        .unwrap();
    builder
        .insert_entity(insert(
            21,
            Point3 {
                x: 5.0,
                y: 2.0,
                z: 0.0,
            },
        ))
        .unwrap();
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(builder.finish().unwrap());
    let refs: Vec<SelectionRef> = [20u128, 21]
        .into_iter()
        .map(|id| SelectionRef {
            document,
            entity: EntityId(id),
            instance: InstancePath::default(),
            sub_element: None,
        })
        .collect();
    controller.session.selection.replace(refs);
    controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: CommandId::Mate,
                document,
                viewport: controller.viewport_id,
                payload: CommandPayload::Mate(AssemblyMateSpec {
                    kind: MateKind::Angle,
                    value: Some(90.0),
                }),
            },
        )
        .expect("angle mate");
    let axis = x_axis(&controller, 21);
    assert!(
        axis.x.abs() < 1e-9 && (axis.y - 1.0).abs() < 1e-9,
        "{axis:?}"
    );

    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "angle");
    assert_eq!(rows[0]["value"], serde_json::json!(90.0));

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("angle".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    assert_eq!(reopened.session.assembly_mates[0].value, Some(90.0));
    let axis = x_axis(&reopened, 21);
    assert!(
        axis.x.abs() < 1e-9 && (axis.y - 1.0).abs() < 1e-9,
        "{axis:?}"
    );
}
