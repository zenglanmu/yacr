//! `MIRRORCOMPONENT <X|Y|Z> [<offset>]` contracts: copy-type mirror of the
//! selected top-level model-space INSERT components across the world plane
//! `axis = offset`, keeping every source.

use super::*;
use cad_db::{BlockDefinition, DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::{
    AttributeAppearance, AttributeFlags, AttributeText, AttributeValue, BlockId, InstancePath,
    SubElementId, WorldAxis,
};

fn attr(tag: &str, value: &str) -> AttributeValue {
    AttributeValue {
        tag: tag.into(),
        value: value.into(),
        flags: AttributeFlags::default(),
        text: AttributeText::default(),
        layer: LayerId(0),
        appearance: AttributeAppearance::default(),
        source_handle: None,
    }
}

fn insert_entity(
    id: u128,
    block: BlockId,
    transform: Transform3,
    attributes: Vec<AttributeValue>,
    space: SpaceId,
) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbBlockReference".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space,
        geometry: SemanticGeometry::Insert {
            block,
            transform,
            attributes,
        },
        draw_order: id as i64,
    }
}

fn mirror_app() -> (Application, SessionState) {
    let (mut app, session) = application_with_document();
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    for (id, name) in [
        (BlockId(10), "Bracket"),
        (BlockId(11), "Housing"),
        (BlockId(12), "Spacer"),
    ] {
        b.insert_block(BlockDefinition {
            id,
            entities: Vec::new(),
            dynamic_visibility: None,
        })
        .unwrap();
        b.set_block_metadata(
            id,
            name,
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
        )
        .unwrap();
    }
    // id 1: a plain placement with one attribute.
    b.insert_entity(insert_entity(
        1,
        BlockId(10),
        Transform3::translation(Point3 {
            x: 4.0,
            y: 2.0,
            z: 3.0,
        }),
        vec![attr("PART", "A")],
        SpaceId::Model,
    ))
    .unwrap();
    // id 2: a rotated, uniformly scaled and translated placement with an attribute.
    let rotated_scaled = Transform3::rotation_axis(
        WorldAxis::Z,
        std::f64::consts::FRAC_PI_2,
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
    )
    .matrix_mul(&Transform3::scale(2.0))
    .matrix_mul(&Transform3::translation(Point3 {
        x: 1.0,
        y: -2.0,
        z: 0.5,
    }));
    b.insert_entity(insert_entity(
        2,
        BlockId(11),
        rotated_scaled,
        vec![attr("PART", "B")],
        SpaceId::Model,
    ))
    .unwrap();
    // id 3: a model-space LINE that is not a component.
    b.insert_entity(DbEntity {
        object: DbObject {
            id: ObjectId(3),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(3),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Line {
            start: point(0.0, 0.0),
            end: point(1.0, 0.0),
        },
        draw_order: 3,
    })
    .unwrap();
    // id 4: a block-space INSERT (not a top-level model-space component).
    b.insert_entity(insert_entity(
        4,
        BlockId(12),
        Transform3::identity(),
        Vec::new(),
        SpaceId::Block(BlockId(10)),
    ))
    .unwrap();
    let drawing = b.finish().unwrap();
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(drawing);
    (app, session)
}

fn ref_of(entity: u128) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity: EntityId(entity),
        instance: InstancePath::default(),
        sub_element: None,
    }
}

fn select(session: &mut SessionState, ids: &[u128]) {
    session.selection = SelectionSet::from_refs(ids.iter().map(|id| ref_of(*id)));
}

fn mirror(
    app: &mut Application,
    session: &mut SessionState,
    plane: WorldAxis,
    offset: Option<f64>,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(
            CommandId::MirrorComponent,
            CommandPayload::MirrorComponent(MirrorComponentInput { plane, offset }),
        ),
    )
}

fn revision(app: &Application) -> Revision {
    app.workspace.documents[&DocumentId(1)].drawing.revision()
}

fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}

fn undo(app: &mut Application, session: &mut SessionState) {
    app.execute(session, command(CommandId::Undo, CommandPayload::None))
        .unwrap();
}

fn insert_parts(app: &Application, id: u128) -> (BlockId, Transform3, Vec<AttributeValue>) {
    let entity = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(id))
        .expect("the component");
    match &entity.geometry {
        SemanticGeometry::Insert {
            block,
            transform,
            attributes,
        } => (*block, *transform, attributes.clone()),
        other => panic!("entity {id} is not an INSERT: {other:?}"),
    }
}

fn model_insert_ids(app: &Application) -> Vec<u128> {
    let mut ids: Vec<u128> = app.workspace.documents[&DocumentId(1)]
        .drawing
        .model_space()
        .into_iter()
        .filter(|entity| matches!(entity.geometry, SemanticGeometry::Insert { .. }))
        .map(|entity| entity.id.0)
        .collect();
    ids.sort_unstable();
    ids
}

#[test]
fn mirror_component_copies_one_insert_across_the_world_x_plane() {
    let (mut app, mut session) = mirror_app();
    select(&mut session, &[1]);
    let source_before = insert_parts(&app, 1);
    let before_rev = revision(&app);

    let outcome = mirror(&mut app, &mut session, WorldAxis::X, None).expect("the mirror commits");

    assert_eq!(outcome.objects.len(), 1, "one mirrored copy");
    let copy_id = outcome.objects[0].0;
    assert_ne!(copy_id, 1, "the copy gets a fresh id");
    assert_eq!(
        revision(&app).0,
        before_rev.0 + 1,
        "one revision bump for the whole command"
    );
    assert_eq!(undo_depth(&app), 1, "one undo step");
    let changes = outcome.changes.expect("a change set");
    assert_eq!(changes.changes.len(), 1, "one inserted row");

    // The source row is retained verbatim.
    assert_eq!(
        insert_parts(&app, 1),
        source_before,
        "the source is untouched"
    );
    // The copy keeps the block definition and the attribute values.
    let (copy_block, placed, copy_attributes) = insert_parts(&app, copy_id);
    assert_eq!(copy_block, source_before.0);
    assert_eq!(copy_attributes, source_before.2);
    // Reflection across x = 0 maps the source placement (4, 2, 3) to
    // (-4, 2, 3); a source-local point (1, 2, 3) is world (5, 4, 6) after the
    // source placement and lands at (-5, 4, 6) in the mirrored copy.
    assert_eq!(placed.matrix[0][3], -4.0);
    assert_eq!(placed.matrix[1][3], 2.0);
    assert_eq!(placed.matrix[2][3], 3.0);
    assert_eq!(placed.matrix[0][0], -1.0);
    assert_eq!(placed.matrix[1][1], 1.0);
    assert_eq!(placed.matrix[2][2], 1.0);
    assert_eq!(
        placed.apply_point(Point3 {
            x: 1.0,
            y: 2.0,
            z: 3.0,
        }),
        Point3 {
            x: -5.0,
            y: 4.0,
            z: 6.0,
        }
    );
    assert_eq!(
        placed.determinant(),
        -1.0,
        "a reflection is orientation-reversing"
    );

    let diagnostic = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "mirrorcomponent.applied")
        .expect("the applied diagnostic");
    assert_eq!(
        diagnostic.message,
        "MIRRORCOMPONENT X: mirrored 1 component(s) across the world plane X = 0 (copies kept)"
    );
}

#[test]
fn mirror_component_offset_reflects_across_axis_equals_k() {
    let (mut app, mut session) = mirror_app();
    select(&mut session, &[1]);

    // Inputs are source-local: the source placement puts the local origin at
    // world (4, 2, 3). Across x = 5 that world point mirrors to (6, 2, 3), and
    // the world point (5, 7, -1) (local (1, 5, -4)) on the mirror plane stays
    // fixed.
    let outcome = mirror(&mut app, &mut session, WorldAxis::X, Some(5.0)).expect("X = 5 mirror");
    let copy_id = outcome.objects[0].0;
    let (_, placed, _) = insert_parts(&app, copy_id);
    assert_eq!(
        placed.apply_point(Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        }),
        Point3 {
            x: 6.0,
            y: 2.0,
            z: 3.0,
        }
    );
    assert_eq!(
        placed.apply_point(Point3 {
            x: 1.0,
            y: 5.0,
            z: -4.0,
        }),
        Point3 {
            x: 5.0,
            y: 7.0,
            z: -1.0,
        },
        "the points of the mirror plane are fixed"
    );

    // Negative offset x = -3: world (4, 2, 3) -> (-10, 2, 3).
    let outcome = mirror(&mut app, &mut session, WorldAxis::X, Some(-3.0)).expect("X = -3 mirror");
    let copy_id = outcome.objects[0].0;
    let (_, placed, _) = insert_parts(&app, copy_id);
    assert_eq!(
        placed.apply_point(Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        }),
        Point3 {
            x: -10.0,
            y: 2.0,
            z: 3.0,
        }
    );

    // y = 0: world (4, 2, 3) -> (4, -2, 3).
    let outcome = mirror(&mut app, &mut session, WorldAxis::Y, None).expect("Y = 0 mirror");
    let copy_id = outcome.objects[0].0;
    let (_, placed, _) = insert_parts(&app, copy_id);
    assert_eq!(
        placed.apply_point(Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        }),
        Point3 {
            x: 4.0,
            y: -2.0,
            z: 3.0,
        }
    );

    // z = 2: world (4, 2, 3) -> (4, 2, 1).
    let outcome = mirror(&mut app, &mut session, WorldAxis::Z, Some(2.0)).expect("Z = 2 mirror");
    let copy_id = outcome.objects[0].0;
    let (_, placed, _) = insert_parts(&app, copy_id);
    assert_eq!(
        placed.apply_point(Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        }),
        Point3 {
            x: 4.0,
            y: 2.0,
            z: 1.0,
        }
    );
    let diagnostic = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "mirrorcomponent.applied")
        .expect("the applied diagnostic");
    assert!(
        diagnostic.message.contains("world plane Z = 2"),
        "{}",
        diagnostic.message
    );
}

#[test]
fn mirror_component_copies_every_distinct_selected_component_in_one_step() {
    let (mut app, mut session) = mirror_app();
    // Repeated refs are deduplicated: two distinct sources, two copies.
    select(&mut session, &[1, 2, 1]);
    let source_one = insert_parts(&app, 1);
    let source_two = insert_parts(&app, 2);
    let before_rev = revision(&app);

    let outcome = mirror(&mut app, &mut session, WorldAxis::X, None).expect("the multi mirror");
    assert_eq!(outcome.objects.len(), 2, "one copy per distinct source");
    let copy_one = outcome.objects[0].0;
    let copy_two = outcome.objects[1].0;
    assert_ne!(copy_one, copy_two, "every copy gets its own fresh id");
    assert!(![1, 2].contains(&copy_one));
    assert!(![1, 2].contains(&copy_two));
    assert_eq!(
        model_insert_ids(&app),
        {
            let mut expected = vec![1, 2, copy_one, copy_two];
            expected.sort_unstable();
            expected
        },
        "the two sources stay and the two copies are appended"
    );
    assert_eq!(insert_parts(&app, 1), source_one, "source 1 is untouched");
    assert_eq!(insert_parts(&app, 2), source_two, "source 2 is untouched");

    // Copy 1 keeps block/attributes and is the plain X reflection.
    let (block_one, placed_one, attributes_one) = insert_parts(&app, copy_one);
    assert_eq!(block_one, source_one.0);
    assert_eq!(attributes_one, source_one.2);
    assert_eq!(
        placed_one.matrix,
        Transform3::reflection_axis(WorldAxis::X)
            .matrix_mul(&source_one.1)
            .matrix
    );

    // Copy 2 keeps the rotation and uniform scale of its source, reflected:
    // M * old, so a source-local point keeps y/z and negates x across the plane.
    let (block_two, placed_two, attributes_two) = insert_parts(&app, copy_two);
    assert_eq!(block_two, source_two.0);
    assert_eq!(attributes_two, source_two.2);
    assert_eq!(
        placed_two.matrix,
        Transform3::reflection_axis(WorldAxis::X)
            .matrix_mul(&source_two.1)
            .matrix
    );
    let local = Point3 {
        x: 1.0,
        y: 0.0,
        z: 0.0,
    };
    let old_world = source_two.1.apply_point(local);
    let new_world = placed_two.apply_point(local);
    assert_eq!(new_world.x, -old_world.x);
    assert_eq!(new_world.y, old_world.y);
    assert_eq!(new_world.z, old_world.z);
    assert!(
        placed_two.determinant() < 0.0,
        "the reflected placement is orientation-reversing"
    );
    assert_eq!(
        revision(&app).0,
        before_rev.0 + 1,
        "one revision for both copies"
    );
    assert_eq!(undo_depth(&app), 1, "one undo step for both copies");

    // One undo removes both copies and restores the source placement.
    undo(&mut app, &mut session);
    assert_eq!(model_insert_ids(&app), vec![1, 2]);
    assert_eq!(insert_parts(&app, 1), source_one);
    assert_eq!(insert_parts(&app, 2), source_two);
    assert_eq!(undo_depth(&app), 0);
}

fn assert_refused(
    app: &mut Application,
    session: &mut SessionState,
    plane: WorldAxis,
    offset: Option<f64>,
    code: &str,
) {
    let before = revision(app);
    let depth = undo_depth(app);
    let text = mirror(app, session, plane, offset)
        .expect_err("must be refused")
        .to_string();
    assert!(text.contains(code), "expected {code}, got {text}");
    assert_eq!(
        revision(app),
        before,
        "a refusal must not bump the revision"
    );
    assert_eq!(undo_depth(app), depth, "a refusal must not record undo");
}

#[test]
fn mirror_component_refuses_bad_selections_arguments_and_viewer_writes() {
    let (mut app, mut session) = mirror_app();

    // An empty selection is its own refusal.
    session.selection = SelectionSet::default();
    assert_refused(
        &mut app,
        &mut session,
        WorldAxis::X,
        None,
        "mirrorcomponent.selection",
    );

    // A real model-space entity that is not an INSERT.
    select(&mut session, &[3]);
    assert_refused(
        &mut app,
        &mut session,
        WorldAxis::X,
        None,
        "mirrorcomponent.not_component",
    );

    // A block-space INSERT is not a top-level model-space component.
    select(&mut session, &[4]);
    assert_refused(
        &mut app,
        &mut session,
        WorldAxis::X,
        None,
        "mirrorcomponent.not_component",
    );

    // A component reference carrying a sub-element is not addressable.
    let mut with_sub = ref_of(1);
    with_sub.sub_element = Some(SubElementId {
        source_key: "face:0".into(),
        topology_revision: Revision(0),
    });
    session.selection = SelectionSet::from_refs([with_sub]);
    assert_refused(
        &mut app,
        &mut session,
        WorldAxis::X,
        None,
        "mirrorcomponent.not_addressable",
    );

    // A nested block-instance path is not addressable.
    let mut with_instance = ref_of(1);
    with_instance.instance = InstancePath(vec![EntityId(1)]);
    session.selection = SelectionSet::from_refs([with_instance]);
    assert_refused(
        &mut app,
        &mut session,
        WorldAxis::X,
        None,
        "mirrorcomponent.not_addressable",
    );

    // A reference from another document is foreign.
    let mut foreign = ref_of(1);
    foreign.document = DocumentId(2);
    session.selection = SelectionSet::from_refs([foreign]);
    assert_refused(
        &mut app,
        &mut session,
        WorldAxis::X,
        None,
        "mirrorcomponent.foreign_document",
    );

    // A deleted/missing row is named.
    select(&mut session, &[999]);
    assert_refused(
        &mut app,
        &mut session,
        WorldAxis::X,
        None,
        "mirrorcomponent.missing",
    );

    // The offset must be finite.
    select(&mut session, &[1]);
    assert_refused(
        &mut app,
        &mut session,
        WorldAxis::X,
        Some(f64::NAN),
        "mirrorcomponent.offset",
    );
    assert_refused(
        &mut app,
        &mut session,
        WorldAxis::X,
        Some(f64::INFINITY),
        "mirrorcomponent.offset",
    );
    assert_refused(
        &mut app,
        &mut session,
        WorldAxis::X,
        Some(f64::MAX),
        "mirrorcomponent.offset",
    );

    // A bare command without the typed payload is refused by name.
    let before = revision(&app);
    let depth = undo_depth(&app);
    let text = app
        .execute(
            &mut session,
            command(CommandId::MirrorComponent, CommandPayload::None),
        )
        .expect_err("a bare command needs the payload")
        .to_string();
    assert!(text.contains("mirrorcomponent.argument"), "{text}");
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), depth);

    // Viewer mode refuses the whole command with zero writes and zero undo.
    select(&mut session, &[1]);
    session.switch_mode(AppMode::Viewer).unwrap();
    let before = revision(&app);
    let depth = undo_depth(&app);
    let inserts_before = model_insert_ids(&app);
    let error = mirror(&mut app, &mut session, WorldAxis::X, None).unwrap_err();
    assert!(matches!(error, CadError::PermissionDenied), "{error}");
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), depth);
    assert_eq!(model_insert_ids(&app), inserts_before);
    assert_eq!(
        undo_depth(&app),
        0,
        "no undo entry after the Viewer refusal"
    );
}
