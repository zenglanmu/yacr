//! `EXPLODEASSEMBLY` through the host controller: two INSERT components move
//! radially in one transaction and one undo restores them.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{Command, CommandId, CommandPayload};
use cad_db::{BlockDefinition, DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::{
    BlockId, DatabaseId, EntityId, InstancePath, LayerId, ObjectId, Point3, Revision, SelectionRef,
    SemanticGeometry, SpaceId, Transform3,
};

fn insert(id: u128, p: Point3) -> DbEntity {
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
            transform: Transform3::translation(p),
            attributes: Vec::new(),
        },
        draw_order: id as i64,
    }
}

#[test]
fn explode_moves_two_components_and_undo_restores_them() {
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
                x: 10.0,
                y: 0.0,
                z: 0.0,
            },
        ))
        .unwrap();
    builder
        .insert_entity(insert(
            21,
            Point3 {
                x: 0.0,
                y: 10.0,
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
        .session
        .set_tool_parameter(
            cad_app::ToolParameter::ExplodeDistance,
            cad_app::ToolValue::Number(5.0),
        )
        .expect("distance");
    let execute = |controller: &mut HostController, id: CommandId| {
        controller.application.execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id,
                document,
                viewport: controller.viewport_id,
                payload: CommandPayload::None,
            },
        )
    };
    execute(
        &mut controller,
        CommandId::Extended(cad_app::ExtendedCommandId::ExplodeAssembly),
    )
    .expect("explode");
    fn insertion(controller: &HostController, id: u128) -> Point3 {
        let entity = controller
            .drawing()
            .unwrap()
            .entity(EntityId(id))
            .cloned()
            .unwrap();
        let SemanticGeometry::Insert { transform, .. } = entity.geometry else {
            panic!()
        };
        Point3 {
            x: transform.matrix[0][3],
            y: transform.matrix[1][3],
            z: transform.matrix[2][3],
        }
    }
    let d = 5.0 / 2.0_f64.sqrt();
    let a = insertion(&controller, 20);
    let b = insertion(&controller, 21);
    assert!(
        (a.x - (10.0 + d)).abs() < 1e-9 && (a.y + d).abs() < 1e-9,
        "{a:?}"
    );
    assert!(
        (b.x + d).abs() < 1e-9 && (b.y - (10.0 + d)).abs() < 1e-9,
        "{b:?}"
    );
    execute(&mut controller, CommandId::Undo).expect("undo");
    assert!((insertion(&controller, 20).x - 10.0).abs() < 1e-12);
    assert!((insertion(&controller, 21).y - 10.0).abs() < 1e-12);
}
