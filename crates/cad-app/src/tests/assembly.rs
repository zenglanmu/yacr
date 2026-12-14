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
