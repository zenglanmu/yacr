//! `EXPLODEASSEMBLY` command contracts.

use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{BlockDefinition, DrawingDatabaseBuilder, Layer, LayerAttributes};
use cad_domain::{BlockId, Point3, Transform3, WorldAxis};

fn insert_entity(id: u128, insertion: Point3) -> DbEntity {
    insert_entity_with_transform(id, Transform3::translation(insertion))
}

fn insert_entity_with_transform(id: u128, transform: Transform3) -> DbEntity {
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
            transform,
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

fn transform_of(app: &Application, id: u128) -> Transform3 {
    let entity = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(id))
        .expect("component");
    let SemanticGeometry::Insert { transform, .. } = &entity.geometry else {
        panic!("not an INSERT");
    };
    *transform
}

fn insertion(app: &Application, id: u128) -> Point3 {
    let transform = transform_of(app, id);
    Point3 {
        x: transform.matrix[0][3],
        y: transform.matrix[1][3],
        z: transform.matrix[2][3],
    }
}

fn fixture_with_transforms(transforms: Vec<(u128, Transform3)>) -> (Application, SessionState) {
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
    for (id, transform) in transforms {
        builder
            .insert_entity(insert_entity_with_transform(id, transform))
            .unwrap();
    }
    let (app, session, _) = app_from_builder(builder);
    (app, session)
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
    assert_eq!(
        app.history
            .get(&DocumentId(1))
            .map(|history| history.undo_depth())
            .unwrap_or(0),
        1
    );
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

#[test]
fn a_direction_payload_translates_components_by_the_world_vector() {
    let rotation = Transform3::rotation_axis(
        WorldAxis::Z,
        std::f64::consts::FRAC_PI_2,
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
    );
    let first = Transform3::translation(Point3 {
        x: 3.0,
        y: 4.0,
        z: 5.0,
    })
    .matrix_mul(&rotation)
    .matrix_mul(&Transform3::scale(2.0));
    let second = Transform3::translation(Point3 {
        x: -7.0,
        y: 2.0,
        z: 1.0,
    })
    .matrix_mul(&Transform3::rotation_axis(
        WorldAxis::X,
        0.5,
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
    ));
    let (mut app, mut session) = fixture_with_transforms(vec![(20, first), (21, second)]);
    // The repeated ref is deduplicated; both distinct components move once.
    session
        .selection
        .replace([ref_of(20), ref_of(21), ref_of(20)]);
    // The direction form ignores explodeDistance: 0 is refused by the radial
    // form as explode.distance_invalid but must not affect this form.
    session
        .set_tool_parameter(ToolParameter::ExplodeDistance, ToolValue::Number(0.0))
        .expect("distance");
    let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let delta = Point3 {
        x: 2.5,
        y: -1.5,
        z: 4.0,
    };
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::ExplodeAssembly),
        CommandPayload::Explode(crate::ExplodeInput {
            dx: 2.5,
            dy: -1.5,
            dz: 4.0,
        }),
    )
    .expect("explode direction");
    assert_eq!(outcome.objects, vec![ObjectId(20), ObjectId(21)]);
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "explode.applied");
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("direction (2.5, -1.5, 4)"),
        "{}",
        outcome.diagnostics[0].message
    );
    // Left multiplication: T(delta) · old, so the old rotation and scale stay
    // intact and the insertion advances by the world-space delta.
    let expected_first = Transform3::translation(delta).matrix_mul(&first);
    let expected_second = Transform3::translation(delta).matrix_mul(&second);
    assert_eq!(transform_of(&app, 20).matrix, expected_first.matrix);
    assert_eq!(transform_of(&app, 21).matrix, expected_second.matrix);
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision().0,
        before_revision.0 + 1
    );
    assert_eq!(
        app.history
            .get(&DocumentId(1))
            .map(|history| history.undo_depth())
            .unwrap_or(0),
        1
    );
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(transform_of(&app, 20).matrix, first.matrix);
    assert_eq!(transform_of(&app, 21).matrix, second.matrix);
}

#[test]
fn a_direction_payload_moves_a_single_component_by_the_full_vector() {
    let (mut app, mut session) = fixture();
    session.selection.replace([ref_of(20)]);
    let before = transform_of(&app, 20);
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::ExplodeAssembly),
        CommandPayload::Explode(crate::ExplodeInput {
            dx: -4.0,
            dy: 0.5,
            dz: 2.0,
        }),
    )
    .expect("explode direction");
    let after = transform_of(&app, 20);
    assert_eq!(
        after.matrix,
        Transform3::translation(Point3 {
            x: -4.0,
            y: 0.5,
            z: 2.0,
        })
        .matrix_mul(&before)
        .matrix,
        "a single component follows the explicit direction, not a radial axis"
    );
    assert_eq!(
        transform_of(&app, 21).matrix,
        Transform3::translation(Point3 {
            x: 0.0,
            y: 10.0,
            z: 0.0,
        })
        .matrix
    );
}

#[test]
fn a_direction_payload_without_a_valid_vector_is_refused_by_name() {
    for input in [
        crate::ExplodeInput {
            dx: 0.0,
            dy: 0.0,
            dz: 0.0,
        },
        crate::ExplodeInput {
            dx: f64::NAN,
            dy: 1.0,
            dz: 2.0,
        },
        crate::ExplodeInput {
            dx: 1.0,
            dy: f64::INFINITY,
            dz: 2.0,
        },
        crate::ExplodeInput {
            dx: 1.0,
            dy: 2.0,
            dz: f64::NEG_INFINITY,
        },
    ] {
        let (mut app, mut session) = fixture();
        session.selection.replace([ref_of(20), ref_of(21)]);
        let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
        let error = execute(
            &mut app,
            &mut session,
            CommandId::Extended(ExtendedCommandId::ExplodeAssembly),
            CommandPayload::Explode(input),
        )
        .expect_err("an invalid direction must be refused");
        let text = match error {
            CadError::InvalidInput(text) => text,
            other => panic!("expected a named refusal, got {other:?}"),
        };
        assert!(
            text.starts_with("explode.direction_invalid:"),
            "{input:?}: {text}"
        );
        assert!(
            text.contains("the explode direction must be finite and non-zero"),
            "{input:?}: {text}"
        );
        assert_eq!(
            app.workspace.documents[&DocumentId(1)].drawing.revision().0,
            before_revision.0,
            "a refused direction writes nothing"
        );
        assert_eq!(
            app.history
                .get(&DocumentId(1))
                .map(|history| history.undo_depth())
                .unwrap_or(0),
            0
        );
    }
}

#[test]
fn an_unsupported_payload_is_refused_by_name() {
    let (mut app, mut session) = fixture();
    session.selection.replace([ref_of(20)]);
    let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::ExplodeAssembly),
        CommandPayload::Points(Vec::new()),
    )
    .expect_err("only None and Explode are accepted");
    let text = match error {
        CadError::InvalidInput(text) => text,
        other => panic!("expected a named refusal, got {other:?}"),
    };
    assert!(text.starts_with("explode.invalid_payload:"), "{text}");
    assert!(
        text.contains("EXPLODEASSEMBLY takes no payload or a direction (dx dy dz)"),
        "{text}"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision().0,
        before_revision.0
    );
    assert_eq!(
        app.history
            .get(&DocumentId(1))
            .map(|history| history.undo_depth())
            .unwrap_or(0),
        0
    );
}

#[test]
fn a_direction_payload_keeps_the_existing_selection_refusals() {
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
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::ExplodeAssembly),
        CommandPayload::Explode(crate::ExplodeInput {
            dx: 1.0,
            dy: 0.0,
            dz: 0.0,
        }),
    )
    .expect_err("a LINE is not a component");
    let text = match error {
        CadError::InvalidInput(text) => text,
        other => panic!("expected a named refusal, got {other:?}"),
    };
    assert!(text.starts_with("explode.not_component:"), "{text}");
}
