//! `EXPLODEASSEMBLY` command contracts.

use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{BlockDefinition, DrawingDatabaseBuilder, Layer, LayerAttributes};
use cad_domain::{BlockId, Point3, Transform3};

fn insert_entity(id: u128, insertion: Point3) -> DbEntity {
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
            transform: Transform3::translation(insertion),
            attributes: Vec::new(),
        },
        draw_order: id as i64,
    }
}

fn fixture() -> (Application, SessionState) {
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
        .insert_entity(insert_entity(
            20,
            Point3 {
                x: 10.0,
                y: 0.0,
                z: 0.0,
            },
        ))
        .unwrap();
    builder
        .insert_entity(insert_entity(
            21,
            Point3 {
                x: 0.0,
                y: 10.0,
                z: 0.0,
            },
        ))
        .unwrap();
    let (app, session, _) = app_from_builder(builder);
    (app, session)
}

fn insertion(app: &Application, id: u128) -> Point3 {
    let entity = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(id))
        .expect("component");
    let SemanticGeometry::Insert { transform, .. } = &entity.geometry else {
        panic!("not an INSERT");
    };
    Point3 {
        x: transform.matrix[0][3],
        y: transform.matrix[1][3],
        z: transform.matrix[2][3],
    }
}

#[test]
fn explode_moves_selected_components_radially_in_one_undo() {
    let (mut app, mut session) = fixture();
    session.selection.replace([ref_of(20), ref_of(21)]);
    session
        .set_tool_parameter(ToolParameter::ExplodeDistance, ToolValue::Number(5.0))
        .expect("distance");
    let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::ExplodeAssembly),
        CommandPayload::None,
    )
    .expect("explode");
    assert_eq!(outcome.objects.len(), 2);
    let diagonal = 5.0 / 2.0_f64.sqrt();
    let a = insertion(&app, 20);
    let b = insertion(&app, 21);
    assert!((a.x - (10.0 + diagonal)).abs() < 1e-9, "{a:?}");
    assert!((a.y - (-diagonal)).abs() < 1e-9, "{a:?}");
    assert!((b.x - (-diagonal)).abs() < 1e-9, "{b:?}");
    assert!((b.y - (10.0 + diagonal)).abs() < 1e-9, "{b:?}");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision().0,
        before_revision.0 + 1
    );
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 1);
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert!((insertion(&app, 20).x - 10.0).abs() < 1e-12);
    assert!((insertion(&app, 21).y - 10.0).abs() < 1e-12);
}

#[test]
fn a_non_component_selection_is_refused_by_name() {
    let (mut app, mut session) = fixture();
    let line = DbEntity {
        object: DbObject {
            id: ObjectId(30),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(30),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Line {
            start: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            end: Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
        },
        draw_order: 1,
    };
    let mut drawing = app.workspace.documents[&DocumentId(1)]
        .drawing
        .as_ref()
        .clone();
    drawing
        .apply_drawing_changes(
            "line",
            crate::app_drawing::next_transaction_id(),
            vec![(EntityId(30), Some(line))],
        )
        .expect("line");
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(drawing);
    session.selection.replace([ref_of(30)]);
    session
        .set_tool_parameter(ToolParameter::ExplodeDistance, ToolValue::Number(5.0))
        .expect("distance");
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::ExplodeAssembly),
        CommandPayload::None,
    )
    .expect_err("a LINE is not a component");
    let text = match error {
        CadError::InvalidInput(text) => text,
        other => panic!("expected a named refusal, got {other:?}"),
    };
    assert!(text.starts_with("explode.not_component:"), "{text}");
}
