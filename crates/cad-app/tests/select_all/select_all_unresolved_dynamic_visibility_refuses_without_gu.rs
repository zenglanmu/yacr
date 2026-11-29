#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn unresolved_dynamic_visibility_refuses_without_guessing() {
    let visibility = DynamicBlockVisibility {
        member_entities: vec![CHILD],
        states: vec![DynamicBlockState {
            name: "child".into(),
            entities: vec![CHILD],
        }],
        active_state: None,
    };
    let (mut app, mut session) = fixture(instances(Some(visibility)), AppMode::Viewer);
    assert!(matches!(
        refused(&mut app, &mut session, command(CommandPayload::None)),
        CadError::Unsupported(_)
    ));
}
#[test]
pub(crate) fn empty_model_is_an_explicit_successful_empty_selection() {
    let (mut app, mut session) = fixture(builder(), AppMode::Viewer);
    app.execute(&mut session, command(CommandPayload::None))
        .unwrap();
    assert!(session.selection.is_empty());
    assert!(app.history.is_empty());
}
#[test]
pub(crate) fn depth_limited_insert_traversal_preserves_prior_selection() {
    let mut builder = builder();
    for depth in 0..=cad_db::MAX_INSTANCE_DEPTH {
        let block = BlockId(depth as u128);
        let id = EntityId(depth as u128 + 1);
        builder
            .insert_block(BlockDefinition {
                id: block,
                entities: vec![id],
                dynamic_visibility: None,
            })
            .unwrap();
        let geometry = if depth == cad_db::MAX_INSTANCE_DEPTH {
            line()
        } else {
            SemanticGeometry::Insert {
                block: BlockId(depth as u128 + 1),
                transform: Transform3::identity(),
                attributes: Vec::new(),
            }
        };
        builder
            .insert_entity(entity(id, LayerId(0), SpaceId::Block(block), geometry))
            .unwrap();
    }
    builder
        .insert_entity(entity(
            EntityId(1000),
            LayerId(0),
            SpaceId::Model,
            SemanticGeometry::Insert {
                block: BlockId(0),
                transform: Transform3::identity(),
                attributes: Vec::new(),
            },
        ))
        .unwrap();
    let (mut app, mut session) = fixture(builder, AppMode::Viewer);
    assert!(matches!(
        refused(&mut app, &mut session, command(CommandPayload::None)),
        CadError::Unsupported(_)
    ));
}
#[test]
pub(crate) fn missing_insert_definition_is_unsupported_not_an_empty_success() {
    let mut builder = builder();
    builder
        .insert_entity(entity(
            EntityId(1),
            LayerId(0),
            SpaceId::Model,
            SemanticGeometry::Insert {
                block: BlockId(99),
                transform: Transform3::identity(),
                attributes: Vec::new(),
            },
        ))
        .unwrap();
    let (mut app, mut session) = fixture(builder, AppMode::Viewer);
    assert!(matches!(
        refused(&mut app, &mut session, command(CommandPayload::None)),
        CadError::Unsupported(_)
    ));
}
#[test]
pub(crate) fn compound_with_opaque_or_unexpanded_insert_cannot_claim_complete_selection() {
    for unsupported in [
        SemanticGeometry::Opaque {
            type_key: "unknown".into(),
            version: 1,
            payload: vec![],
        },
        SemanticGeometry::Insert {
            block: BlockId(1),
            transform: Transform3::identity(),
            attributes: Vec::new(),
        },
    ] {
        let mut builder = instances(None);
        builder
            .insert_entity(entity(
                EntityId(50),
                LayerId(0),
                SpaceId::Model,
                SemanticGeometry::Compound(vec![line(), unsupported]),
            ))
            .unwrap();
        let (mut app, mut session) = fixture(builder, AppMode::Viewer);
        assert!(matches!(
            refused(&mut app, &mut session, command(CommandPayload::None)),
            CadError::Unsupported(_)
        ));
    }
}
#[test]
pub(crate) fn mismatched_open_document_identity_preserves_selection() {
    let (mut app, mut session) = fixture(instances(None), AppMode::Viewer);
    app.workspace.documents.get_mut(&DOC).unwrap().id = DocumentId(2);
    assert!(matches!(
        refused(&mut app, &mut session, command(CommandPayload::None)),
        CadError::StaleResult
    ));
}
/// Layers `0`(0)/WALLS(2, visible); block 7 holds a line on layer `0`; model
/// INSERT 20 places that block from WALLS.
pub(crate) fn layer_zero_member() -> DrawingDatabaseBuilder {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name, visible) in [(LayerId(0), "0", true), (LayerId(2), "WALLS", true)] {
        builder
            .insert_layer(Layer {
                id,
                name: name.into(),
                visible,
            })
            .unwrap();
    }
    builder
        .insert_block(BlockDefinition {
            id: BlockId(7),
            entities: vec![EntityId(10)],
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .insert_entity(entity(
            EntityId(10),
            LayerId(0),
            SpaceId::Block(BlockId(7)),
            line(),
        ))
        .unwrap();
    builder
        .insert_entity(entity(
            EntityId(20),
            LayerId(2),
            SpaceId::Model,
            SemanticGeometry::Insert {
                block: BlockId(7),
                transform: Transform3::identity(),
                attributes: Vec::new(),
            },
        ))
        .unwrap();
    builder
}
#[test]
pub(crate) fn select_all_follows_the_insert_layer_of_a_layer_zero_block_member() {
    // The shared effective-layer rule: a member stored on layer `0` belongs to
    // its INSERT's layer, so turning layer `0` off must not hide it…
    let (mut app, mut session) = fixture(layer_zero_member(), AppMode::Viewer);
    session.layer_overrides.set(LayerId(0), false);
    app.execute(&mut session, command(CommandPayload::None))
        .unwrap();
    assert_eq!(
        session.selection,
        SelectionSet::from_refs([SelectionRef {
            document: DOC,
            entity: EntityId(10),
            instance: InstancePath(vec![EntityId(20)]),
            sub_element: None,
        }]),
        "the member is drawn on WALLS, so layer 0 being off does not hide it"
    );

    // …while turning the INSERT's layer off does, through the same walk.
    session.layer_overrides.set(LayerId(2), false);
    app.execute(&mut session, command(CommandPayload::None))
        .unwrap();
    assert!(session.selection.is_empty());
}
