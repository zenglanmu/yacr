//! `REPLACECOMPONENT <name>` contracts: retarget whole component INSERTs to one
//! block definition in one transaction and one undo step, preserving each
//! reference's transform and attribute values.

use super::*;
use cad_db::{BlockDefinition, DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::{
    AttributeAppearance, AttributeFlags, AttributeText, AttributeValue, BlockId, SubElementId,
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

fn assembly_app() -> (Application, SessionState) {
    assembly_app_with(Vec::new())
}

/// The base assembly fixture plus extra model-space rows (inserted after the
/// block-space row so entity ids stay predictable).
fn assembly_app_with(extra: Vec<DbEntity>) -> (Application, SessionState) {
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
    b.insert_entity(insert_entity(
        1,
        BlockId(10),
        Transform3::translation(point(1.0, 2.0)),
        vec![attr("PART", "A")],
        SpaceId::Model,
    ))
    .unwrap();
    b.insert_entity(insert_entity(
        2,
        BlockId(10),
        Transform3::scale(2.0),
        vec![attr("PART", "B")],
        SpaceId::Model,
    ))
    .unwrap();
    // A plain LINE: a real model-space entity that is not a component.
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
    // An INSERT that is not in model space: a nested block-membership reference.
    b.insert_entity(insert_entity(
        4,
        BlockId(12),
        Transform3::identity(),
        Vec::new(),
        SpaceId::Block(BlockId(10)),
    ))
    .unwrap();
    for entity in extra {
        b.insert_entity(entity).unwrap();
    }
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

fn replace(
    app: &mut Application,
    session: &mut SessionState,
    name: &str,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(
            CommandId::ReplaceComponent,
            CommandPayload::ReplaceComponent(ReplaceComponentInput { name: name.into() }),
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

fn assert_refused(app: &mut Application, session: &mut SessionState, name: &str, code: &str) {
    let before = revision(app);
    let depth = undo_depth(app);
    let text = replace(app, session, name)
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
fn replacing_selected_components_retargets_every_distinct_ref_in_one_step() {
    let (mut app, mut session) = assembly_app();
    // Repeated refs are deduplicated: two distinct components, not four.
    select(&mut session, &[1, 2, 1, 2]);
    let before_rev = revision(&app);
    let (_, transform_one, attrs_one) = insert_parts(&app, 1);
    let (_, transform_two, attrs_two) = insert_parts(&app, 2);

    let outcome = replace(&mut app, &mut session, "Housing").expect("the replacement commits");

    assert_eq!(revision(&app).0, before_rev.0 + 1, "one revision bump");
    assert_eq!(undo_depth(&app), 1, "one undo step");
    let changes = outcome.changes.expect("a change set");
    assert_eq!(changes.changes.len(), 2, "both components update");
    assert_eq!(outcome.objects.len(), 2);

    for id in [1, 2] {
        assert_eq!(insert_parts(&app, id).0, BlockId(11), "entity {id}");
    }
    // Transform and attribute values survive the retarget exactly.
    let (_, one_after, attrs_one_after) = insert_parts(&app, 1);
    let (_, two_after, attrs_two_after) = insert_parts(&app, 2);
    assert_eq!(one_after, transform_one);
    assert_eq!(two_after, transform_two);
    assert_eq!(attrs_one_after, attrs_one);
    assert_eq!(attrs_two_after, attrs_two);

    let diagnostic = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "assembly.replace.applied")
        .expect("the applied diagnostic");
    assert!(
        diagnostic.message.contains("Housing"),
        "{}",
        diagnostic.message
    );
    assert!(diagnostic.message.contains('2'), "{}", diagnostic.message);
}

#[test]
fn replace_component_refuses_bad_names_and_non_components_by_name() {
    let (mut app, mut session) = assembly_app();
    select(&mut session, &[1]);
    assert_refused(
        &mut app,
        &mut session,
        "Nope",
        "assembly.replace.unknown_block",
    );

    // An empty selection is its own refusal.
    session.selection = SelectionSet::default();
    assert_refused(
        &mut app,
        &mut session,
        "Housing",
        "assembly.replace.selection",
    );

    // A real model-space entity that is not an INSERT.
    select(&mut session, &[3]);
    assert_refused(
        &mut app,
        &mut session,
        "Housing",
        "assembly.replace.not_component",
    );

    // An INSERT outside model space.
    select(&mut session, &[4]);
    assert_refused(
        &mut app,
        &mut session,
        "Housing",
        "assembly.replace.not_component",
    );

    // A component reference carrying a sub-element.
    let mut with_sub = ref_of(1);
    with_sub.sub_element = Some(SubElementId {
        source_key: "face:0".into(),
        topology_revision: Revision(0),
    });
    session.selection = SelectionSet::from_refs([with_sub]);
    assert_refused(
        &mut app,
        &mut session,
        "Housing",
        "assembly.replace.not_component",
    );

    // Empty and over-long names are refused before the block lookup.
    select(&mut session, &[1]);
    assert_refused(&mut app, &mut session, "   ", "assembly.replace.name");
    assert_refused(
        &mut app,
        &mut session,
        &"x".repeat(129),
        "assembly.replace.name",
    );
}

#[test]
fn a_selection_already_on_the_target_block_is_an_unchanged_no_op() {
    let (mut app, mut session) = assembly_app();
    select(&mut session, &[1, 2]);
    replace(&mut app, &mut session, "Housing").expect("the first replacement commits");
    let after_rev = revision(&app);
    let after_depth = undo_depth(&app);

    let outcome = replace(&mut app, &mut session, "Housing").expect("the no-op returns Ok");
    assert!(outcome.changes.is_none(), "no change set");
    assert_eq!(revision(&app), after_rev, "no revision bump");
    assert_eq!(undo_depth(&app), after_depth, "no undo entry");
    let diagnostic = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "assembly.replace.unchanged")
        .expect("the unchanged diagnostic");
    assert_eq!(
        diagnostic.message,
        "REPLACECOMPONENT: all selected components already use Housing"
    );
}

#[test]
fn undo_restores_both_original_block_ids() {
    let (mut app, mut session) = assembly_app();
    select(&mut session, &[1, 2]);
    replace(&mut app, &mut session, "Housing").expect("the replacement commits");
    assert_eq!(insert_parts(&app, 1).0, BlockId(11));
    assert_eq!(insert_parts(&app, 2).0, BlockId(11));

    undo(&mut app, &mut session);

    assert_eq!(insert_parts(&app, 1).0, BlockId(10));
    assert_eq!(insert_parts(&app, 2).0, BlockId(10));
    assert_eq!(undo_depth(&app), 0);
}

fn component_pattern(
    app: &mut Application,
    session: &mut SessionState,
    count: usize,
    offset: Point3,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(
            CommandId::ComponentPattern,
            CommandPayload::ComponentPattern(ComponentPatternInput {
                count,
                mode: ComponentPatternMode::Linear { offset },
            }),
        ),
    )
}

fn assert_pattern_refused(
    app: &mut Application,
    session: &mut SessionState,
    count: usize,
    offset: Point3,
    code: &str,
) {
    let before = revision(app);
    let depth = undo_depth(app);
    let text = component_pattern(app, session, count, offset)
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
fn component_pattern_linear_copies_are_fresh_ids_with_the_source_placement_composed() {
    let (mut app, mut session) = assembly_app();
    select(&mut session, &[1]);
    let source_before = insert_parts(&app, 1);
    let before_rev = revision(&app);
    let outcome = component_pattern(
        &mut app,
        &mut session,
        3,
        Point3 {
            x: 10.0,
            y: 0.0,
            z: 0.0,
        },
    )
    .expect("the linear pattern commits");

    assert_eq!(outcome.objects.len(), 2, "count 3 means two copies");
    assert_eq!(revision(&app).0, before_rev.0 + 1, "one revision bump");
    assert_eq!(undo_depth(&app), 1, "one undo step");
    assert_eq!(
        insert_parts(&app, 1),
        source_before,
        "the source is untouched"
    );
    assert_eq!(outcome.changes.expect("a change set").changes.len(), 2);

    let (block, transform) = {
        let entity = app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity(EntityId(outcome.objects[0].0))
            .expect("the first copy");
        let SemanticGeometry::Insert {
            block, transform, ..
        } = &entity.geometry
        else {
            panic!("a component pattern copy must be an INSERT");
        };
        (*block, *transform)
    };
    let expected_first = source_before.1.matrix_mul(&Transform3::translation(Point3 {
        x: 10.0,
        y: 0.0,
        z: 0.0,
    }));
    let expected_second = source_before.1.matrix_mul(&Transform3::translation(Point3 {
        x: 20.0,
        y: 0.0,
        z: 0.0,
    }));
    assert_eq!(block, BlockId(10));
    assert_eq!(transform, expected_first);
    let (block_second, transform_second, attrs_second) = insert_parts(&app, outcome.objects[1].0);
    assert_eq!(block_second, BlockId(10));
    assert_eq!(transform_second, expected_second);
    assert_eq!(attrs_second, source_before.2);
    let (_, _, attrs_first) = insert_parts(&app, outcome.objects[0].0);
    assert_eq!(attrs_first, source_before.2, "the attributes are copied");

    // The copies append after every existing model-space row, in step then
    // selection order, and keep the source layer/space.
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    for (index, object) in outcome.objects.iter().enumerate() {
        let copy = drawing.entity(EntityId(object.0)).expect("the copy");
        assert_eq!(copy.layer, LayerId(0));
        assert_eq!(copy.space, SpaceId::Model);
        assert_eq!(copy.draw_order, 4 + index as i64);
    }

    undo(&mut app, &mut session);
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    for object in &outcome.objects {
        assert!(drawing.entity(EntityId(object.0)).is_none());
    }
    assert_eq!(insert_parts(&app, 1), source_before);
    assert_eq!(undo_depth(&app), 0);
}

#[test]
fn component_pattern_linear_copies_every_selected_insert_and_keeps_attributes() {
    let (mut app, mut session) = assembly_app();
    select(&mut session, &[1, 2, 1]);
    let outcome = component_pattern(
        &mut app,
        &mut session,
        2,
        Point3 {
            x: 0.0,
            y: 5.0,
            z: 2.0,
        },
    )
    .expect("the linear pattern commits");
    // Duplicate refs collapse to two sources; count 2 produces one copy each.
    assert_eq!(outcome.objects.len(), 2);
    let (_, _, attrs_one) = insert_parts(&app, outcome.objects[0].0);
    let (_, _, attrs_two) = insert_parts(&app, outcome.objects[1].0);
    assert_eq!(attrs_one[0].value, "A");
    assert_eq!(attrs_two[0].value, "B");

    // Source 2 is scaled by 2, so `source.transform * T(0,5,2)` moves its
    // translation column by the scaled offset (0,10,4).
    let (_, transform_two, _) = insert_parts(&app, outcome.objects[1].0);
    let expected = Transform3::scale(2.0).matrix_mul(&Transform3::translation(Point3 {
        x: 0.0,
        y: 5.0,
        z: 2.0,
    }));
    assert_eq!(transform_two, expected);
    assert_eq!(
        insert_parts(&app, 1).1,
        Transform3::translation(point(1.0, 2.0))
    );
    assert_eq!(insert_parts(&app, 2).1, Transform3::scale(2.0));
}

#[test]
fn component_pattern_refuses_bad_counts_offsets_and_non_component_selections() {
    let (mut app, mut session) = assembly_app();
    select(&mut session, &[1]);
    assert_pattern_refused(
        &mut app,
        &mut session,
        1,
        Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
        "componentpattern.count",
    );
    assert_pattern_refused(
        &mut app,
        &mut session,
        65,
        Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
        "componentpattern.count",
    );
    assert_pattern_refused(
        &mut app,
        &mut session,
        3,
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        "componentpattern.offset",
    );
    assert_pattern_refused(
        &mut app,
        &mut session,
        3,
        Point3 {
            x: f64::NAN,
            y: 0.0,
            z: 0.0,
        },
        "componentpattern.offset",
    );
    assert_pattern_refused(
        &mut app,
        &mut session,
        3,
        Point3 {
            x: 0.0,
            y: f64::INFINITY,
            z: 0.0,
        },
        "componentpattern.offset",
    );

    session.selection = SelectionSet::default();
    assert_pattern_refused(
        &mut app,
        &mut session,
        2,
        Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
        "componentpattern.selection",
    );

    // A model-space LINE is not a component.
    select(&mut session, &[3]);
    assert_pattern_refused(
        &mut app,
        &mut session,
        2,
        Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
        "componentpattern.not_component",
    );
    // An INSERT outside model space is not a top-level component.
    select(&mut session, &[4]);
    assert_pattern_refused(
        &mut app,
        &mut session,
        2,
        Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
        "componentpattern.not_component",
    );
    // One invalid member refuses the whole mixed selection before any write.
    select(&mut session, &[1, 3]);
    assert_pattern_refused(
        &mut app,
        &mut session,
        2,
        Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
        "componentpattern.not_component",
    );
    // A sub-element reference is refused rather than treated as a whole INSERT.
    let mut with_sub = ref_of(1);
    with_sub.sub_element = Some(SubElementId {
        source_key: "face:0".into(),
        topology_revision: Revision(0),
    });
    session.selection = SelectionSet::from_refs([with_sub]);
    assert_pattern_refused(
        &mut app,
        &mut session,
        2,
        Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
        "componentpattern.not_component",
    );
}

#[test]
fn component_pattern_is_refused_in_viewer_mode_without_change() {
    let (mut app, mut session) = assembly_app();
    select(&mut session, &[1]);
    session.switch_mode(AppMode::Viewer).unwrap();
    let before = revision(&app);
    let depth = undo_depth(&app);
    let error = component_pattern(
        &mut app,
        &mut session,
        2,
        Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
    )
    .unwrap_err();
    assert!(matches!(error, CadError::PermissionDenied), "{error}");
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), depth);
}
