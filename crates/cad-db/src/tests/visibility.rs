//! Dynamic-block visibility states and deltas.

use super::*;

// ---- Dynamic-block visibility (spec §3.2) ----

/// A block definition + members for the dynamic-visibility tests.
///
/// Block 0 owns three lines (entities 10, 11, 12) governed by a two-state
/// visibility parameter: "A" shows 10 and 11, "B" shows 11 and 12.
fn dynamic_block_db(active: Option<&str>) -> DrawingDatabase {
    use crate::tables::{DynamicBlockState, DynamicBlockVisibility};
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_block(BlockDefinition {
        id: BlockId(0),
        entities: vec![EntityId(10), EntityId(11), EntityId(12)],
        dynamic_visibility: None,
    })
    .unwrap();
    for id in [10u128, 11, 12] {
        b.insert_entity(raw_entity(
            id,
            SpaceId::Block(BlockId(0)),
            SemanticGeometry::Line {
                start: point(id as f64, 0.0),
                end: point(id as f64 + 1.0, 0.0),
            },
        ))
        .unwrap();
    }
    b.set_block_dynamic_visibility(
        BlockId(0),
        DynamicBlockVisibility {
            member_entities: vec![EntityId(10), EntityId(11), EntityId(12)],
            states: vec![
                DynamicBlockState {
                    name: "A".into(),
                    entities: vec![EntityId(10), EntityId(11)],
                },
                DynamicBlockState {
                    name: "B".into(),
                    entities: vec![EntityId(11), EntityId(12)],
                },
            ],
            active_state: active.map(str::to_string),
        },
    )
    .unwrap();
    b.finish().unwrap()
}

#[test]
fn dynamic_block_emits_only_the_active_state_entities() {
    let db = dynamic_block_db(Some("A"));
    let visible: Vec<EntityId> = db.block_entities(BlockId(0)).iter().map(|e| e.id).collect();
    assert_eq!(visible, vec![EntityId(10), EntityId(11)]);
    assert_eq!(
        db.block_visible_entities(BlockId(0)),
        Some(vec![EntityId(10), EntityId(11)])
    );

    let db = dynamic_block_db(Some("B"));
    let visible: Vec<EntityId> = db.block_entities(BlockId(0)).iter().map(|e| e.id).collect();
    assert_eq!(visible, vec![EntityId(11), EntityId(12)]);
}

#[test]
fn unknown_active_state_draws_every_member_never_a_guess() {
    let db = dynamic_block_db(None);
    assert_eq!(db.block_entities(BlockId(0)).len(), 3);
    // Entities outside the governed set are always visible.
    assert!(db
        .block_dynamic_visibility(BlockId(0))
        .unwrap()
        .is_visible(EntityId(999)));
}

#[test]
fn visibility_switch_emits_the_expected_delta_and_raises_revision() {
    let mut db = dynamic_block_db(Some("A"));
    let before_revision = db.revision();
    let changeset = db
        .set_block_visibility_state(BlockId(0), "B", TransactionId(7), "switch to B")
        .unwrap();
    assert_eq!(changeset.before, before_revision);
    assert_eq!(changeset.after, Revision(before_revision.0 + 1));
    assert_eq!(db.revision(), changeset.after);
    // Only the entities that entered/left the visible set are reported:
    // 10 leaves, 12 enters, 11 is common to both states.
    let mut reported: Vec<u128> = changeset
        .changes
        .iter()
        .map(|c| match c {
            ObjectChange::Update(id, mask) => {
                assert!(mask.contains(ChangeMask::GEOMETRY));
                id.0
            }
            other => panic!("unexpected change {other:?}"),
        })
        .collect();
    reported.sort();
    assert_eq!(reported, vec![10, 12]);
    assert_eq!(
        db.block_visible_entities(BlockId(0)),
        Some(vec![EntityId(11), EntityId(12)])
    );
}

#[test]
fn switching_to_the_already_active_state_is_a_no_op() {
    let mut db = dynamic_block_db(Some("A"));
    let before = db.revision();
    let changeset = db
        .set_block_visibility_state(BlockId(0), "A", TransactionId(1), "same state")
        .unwrap();
    assert!(changeset.is_empty());
    assert_eq!(changeset.after, before);
    assert_eq!(db.revision(), before);
}

#[test]
fn unknown_visibility_state_is_rejected() {
    let mut db = dynamic_block_db(Some("A"));
    let before = db.revision();
    let result = db.set_block_visibility_state(BlockId(0), "NOPE", TransactionId(1), "bad state");
    assert!(matches!(result, Err(CadError::InvalidInput(_))));
    assert_eq!(db.revision(), before, "a rejected switch changes nothing");
    assert_eq!(
        db.block_visible_entities(BlockId(0)),
        Some(vec![EntityId(10), EntityId(11)])
    );
}

#[test]
fn visibility_for_a_block_without_a_parameter_is_rejected() {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_block(BlockDefinition {
        id: BlockId(0),
        entities: Vec::new(),
        dynamic_visibility: None,
    })
    .unwrap();
    let mut db = b.finish().unwrap();
    assert!(db.block_visible_entities(BlockId(0)).is_none());
    assert!(matches!(
        db.set_block_visibility_state(BlockId(0), "A", TransactionId(1), "no parameter"),
        Err(CadError::InvalidInput(_))
    ));
}

#[test]
fn builder_rejects_a_visibility_state_for_a_non_member_entity() {
    use crate::tables::{DynamicBlockState, DynamicBlockVisibility};
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_block(BlockDefinition {
        id: BlockId(0),
        entities: vec![EntityId(1)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.insert_entity(raw_entity(
        1,
        SpaceId::Block(BlockId(0)),
        SemanticGeometry::Point(point(0.0, 0.0)),
    ))
    .unwrap();
    // Entity 2 is not a member of the block.
    b.set_block_dynamic_visibility(
        BlockId(0),
        DynamicBlockVisibility {
            member_entities: vec![EntityId(1)],
            states: vec![DynamicBlockState {
                name: "A".into(),
                entities: vec![EntityId(2)],
            }],
            active_state: Some("A".into()),
        },
    )
    .unwrap();
    assert!(b.finish().is_err(), "a non-member entity must be rejected");
}

#[test]
fn builder_rejects_duplicate_state_names_and_an_undefined_active_state() {
    use crate::tables::{DynamicBlockState, DynamicBlockVisibility};
    let make = |states: Vec<DynamicBlockState>, active: Option<&str>| {
        let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
        b.insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
        b.insert_block(BlockDefinition {
            id: BlockId(0),
            entities: vec![EntityId(1)],
            dynamic_visibility: None,
        })
        .unwrap();
        b.insert_entity(raw_entity(
            1,
            SpaceId::Block(BlockId(0)),
            SemanticGeometry::Point(point(0.0, 0.0)),
        ))
        .unwrap();
        b.set_block_dynamic_visibility(
            BlockId(0),
            DynamicBlockVisibility {
                member_entities: vec![EntityId(1)],
                states,
                active_state: active.map(str::to_string),
            },
        )
        .unwrap();
        b.finish()
    };
    let state = |name: &str| DynamicBlockState {
        name: name.into(),
        entities: vec![EntityId(1)],
    };
    assert!(make(vec![state("A"), state("A")], Some("A")).is_err());
    assert!(make(vec![state("A")], Some("B")).is_err());
    assert!(make(vec![state("A")], Some("A")).is_ok());
}

// ---- Baked `invisible` member flags (evaluated anonymous blocks) ----

/// A block (0) with members 10 and 11 plus one model-space INSERT of it.
///
/// Member 10 is at x=100..101 (the geometry a real file bakes as hidden) and
/// member 11 at x=0..1 (the visible one). `hidden` records the baked-hidden set.
fn baked_hidden_block_db(hidden: &[u128]) -> DrawingDatabase {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_block(BlockDefinition {
        id: BlockId(0),
        entities: vec![EntityId(10), EntityId(11)],
        dynamic_visibility: None,
    })
    .unwrap();
    for (id, x) in [(10u128, 100.0), (11, 0.0)] {
        b.insert_entity(raw_entity(
            id,
            SpaceId::Block(BlockId(0)),
            SemanticGeometry::Line {
                start: point(x, 0.0),
                end: point(x + 1.0, 0.0),
            },
        ))
        .unwrap();
    }
    b.insert_entity(raw_entity(
        1,
        SpaceId::Model,
        SemanticGeometry::Insert {
            block: BlockId(0),
            transform: Transform3::identity(),
            attributes: Vec::new(),
        },
    ))
    .unwrap();
    b.set_hidden_entities(hidden.iter().copied().map(EntityId))
        .unwrap();
    b.finish().unwrap()
}

#[test]
fn baked_hidden_members_are_not_drawn_or_bounded_without_a_visibility_state() {
    let db = baked_hidden_block_db(&[10]);
    // No visibility descriptor: `block_visible_entities` keeps its `None`
    // contract (callers that need the descriptor still get no invented one).
    assert!(db.block_visible_entities(BlockId(0)).is_none());
    // The baked hidden member is not drawn.
    let drawn: Vec<EntityId> = db.block_entities(BlockId(0)).iter().map(|e| e.id).collect();
    assert_eq!(drawn, vec![EntityId(11)]);
    // ... and its far-away geometry does not enter the model bounds.
    let (min, max) = db.bounds().expect("a visible member is bounded");
    assert_eq!(min.x, 0.0);
    assert_eq!(max.x, 1.0);
}

#[test]
fn a_resolved_visibility_state_wins_over_baked_hidden_flags() {
    use crate::tables::{DynamicBlockState, DynamicBlockVisibility};
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_block(BlockDefinition {
        id: BlockId(0),
        entities: vec![EntityId(10), EntityId(11), EntityId(12)],
        dynamic_visibility: None,
    })
    .unwrap();
    for id in [10u128, 11, 12] {
        b.insert_entity(raw_entity(
            id,
            SpaceId::Block(BlockId(0)),
            SemanticGeometry::Line {
                start: point(id as f64, 0.0),
                end: point(id as f64 + 1.0, 0.0),
            },
        ))
        .unwrap();
    }
    b.set_block_dynamic_visibility(
        BlockId(0),
        DynamicBlockVisibility {
            member_entities: vec![EntityId(10), EntityId(11), EntityId(12)],
            states: vec![
                DynamicBlockState {
                    name: "A".into(),
                    entities: vec![EntityId(10), EntityId(11)],
                },
                DynamicBlockState {
                    name: "B".into(),
                    entities: vec![EntityId(11), EntityId(12)],
                },
            ],
            active_state: Some("A".into()),
        },
    )
    .unwrap();
    // Entity 11 is baked hidden, but state A makes it visible: the resolved
    // state is the authority, otherwise a state switch could not re-show it.
    b.set_hidden_entities([EntityId(11)]).unwrap();
    let mut db = b.finish().unwrap();

    let ids = |db: &DrawingDatabase| -> Vec<EntityId> {
        db.block_entities(BlockId(0)).iter().map(|e| e.id).collect()
    };
    assert_eq!(ids(&db), vec![EntityId(10), EntityId(11)]);

    // Switching to B still works: 11 (baked hidden) stays visible, 10 leaves and
    // 12 enters, reported as a GEOMETRY delta.
    let changeset = db
        .set_block_visibility_state(BlockId(0), "B", TransactionId(3), "switch to B")
        .unwrap();
    let mut reported: Vec<u128> = changeset
        .changes
        .iter()
        .map(|change| match change {
            ObjectChange::Update(id, mask) => {
                assert!(mask.contains(ChangeMask::GEOMETRY));
                id.0
            }
            other => panic!("unexpected change {other:?}"),
        })
        .collect();
    reported.sort();
    assert_eq!(reported, vec![10, 12]);
    assert_eq!(ids(&db), vec![EntityId(11), EntityId(12)]);
}

#[test]
fn builder_rejects_nonexistent_baked_hidden_entities() {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_entity(raw_entity(
        1,
        SpaceId::Model,
        SemanticGeometry::Point(point(0.0, 0.0)),
    ))
    .unwrap();
    // Duplicate ids collapse into the set (no duplicate row is stored).
    b.set_hidden_entities([EntityId(1), EntityId(1)]).unwrap();
    // A whole-set replacement, not an accumulation: entity 1 is no longer hidden.
    b.set_hidden_entities([]).unwrap();
    assert!(b.finish().is_ok(), "an empty set is valid");

    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_entity(raw_entity(
        1,
        SpaceId::Model,
        SemanticGeometry::Point(point(0.0, 0.0)),
    ))
    .unwrap();
    // Entity 2 has no row: rejected at `finish()`.
    b.set_hidden_entities([EntityId(1), EntityId(2)]).unwrap();
    assert!(b.finish().is_err(), "a nonexistent entity must be rejected");
}

#[test]
fn top_level_baked_hidden_entity_is_not_bounded() {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    // Model entity 1 is far away and baked hidden; entity 2 is the visible one.
    b.insert_entity(raw_entity(
        1,
        SpaceId::Model,
        SemanticGeometry::Line {
            start: point(100.0, 0.0),
            end: point(101.0, 0.0),
        },
    ))
    .unwrap();
    b.insert_entity(raw_entity(
        2,
        SpaceId::Model,
        SemanticGeometry::Line {
            start: point(0.0, 0.0),
            end: point(1.0, 0.0),
        },
    ))
    .unwrap();
    b.set_hidden_entities([EntityId(1)]).unwrap();
    let db = b.finish().unwrap();

    assert!(db.entity_hidden(EntityId(1)));
    assert!(!db.entity_hidden(EntityId(2)));
    let (min, max) = db.bounds().expect("the visible entity is bounded");
    assert_eq!(min.x, 0.0);
    assert_eq!(max.x, 1.0);
}

#[test]
fn deleting_a_baked_hidden_entity_clears_the_flag() {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_entity(raw_entity(
        1,
        SpaceId::Model,
        SemanticGeometry::Point(point(0.0, 0.0)),
    ))
    .unwrap();
    b.set_hidden_entities([EntityId(1)]).unwrap();
    let mut db = b.finish().unwrap();
    assert!(db.entity_hidden(EntityId(1)));

    let mut tx = db
        .begin_drawing_transaction("delete hidden", TransactionId(1))
        .unwrap();
    tx.delete_entity(EntityId(1)).unwrap();
    tx.commit().unwrap();
    assert!(db.entity(EntityId(1)).is_none());
    assert!(!db.entity_hidden(EntityId(1)));
}

#[test]
fn read_only_dynamic_parameters_stay_beside_the_block_definition() {
    use crate::tables::{DynamicBlockParameter, DynamicBlockParameterValue};
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    for id in [BlockId(0), BlockId(1)] {
        b.insert_block(BlockDefinition {
            id,
            entities: vec![],
            dynamic_visibility: None,
        })
        .unwrap();
    }
    let parameters = vec![
        DynamicBlockParameter {
            name: "Radial".into(),
            description: "radius".into(),
            type_code: 1,
            units: 2,
            value: DynamicBlockParameterValue::Real(5.0),
            allowed_values: vec![
                DynamicBlockParameterValue::Real(5.0),
                DynamicBlockParameterValue::Real(10.0),
            ],
            show: true,
            visible: true,
            read_only: true,
            parameter_handle: Some(77),
            source_unresolved: false,
        },
        DynamicBlockParameter {
            name: "Size".into(),
            description: String::new(),
            type_code: 5,
            units: 0,
            value: DynamicBlockParameterValue::Text(String::new()),
            allowed_values: vec![],
            show: true,
            visible: true,
            read_only: true,
            parameter_handle: Some(78),
            source_unresolved: true,
        },
    ];
    b.set_block_dynamic_parameters(BlockId(0), parameters.clone())
        .unwrap();
    let db = b.finish().unwrap();
    assert_eq!(
        db.block_dynamic_parameters(BlockId(0)),
        Some(parameters.as_slice())
    );
    assert!(db.block_dynamic_parameters(BlockId(1)).is_none());
    // Visibility keeps its own descriptor; the parameter list is independent.
    assert!(db.block_dynamic_visibility(BlockId(0)).is_none());
}

#[test]
fn dynamic_parameters_refuse_unknown_blocks_and_editable_descriptors() {
    use crate::tables::{DynamicBlockParameter, DynamicBlockParameterValue};
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    let editable = DynamicBlockParameter {
        name: "Linear".into(),
        description: String::new(),
        type_code: 1,
        units: 2,
        value: DynamicBlockParameterValue::Real(1.0),
        allowed_values: vec![],
        show: true,
        visible: true,
        read_only: false,
        parameter_handle: Some(1),
        source_unresolved: false,
    };
    assert!(b
        .set_block_dynamic_parameters(BlockId(9), vec![editable.clone()])
        .is_err());
    b.insert_block(BlockDefinition {
        id: BlockId(0),
        entities: vec![],
        dynamic_visibility: None,
    })
    .unwrap();
    assert!(b
        .set_block_dynamic_parameters(BlockId(0), vec![editable])
        .is_err());
}

#[test]
fn read_only_dynamic_parameters_stay_beside_the_insert_reference() {
    use crate::tables::{DynamicBlockParameter, DynamicBlockParameterValue};
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_block(BlockDefinition {
        id: BlockId(0),
        entities: vec![],
        dynamic_visibility: None,
    })
    .unwrap();
    b.insert_entity(raw_entity(
        1,
        SpaceId::Model,
        SemanticGeometry::Insert {
            block: BlockId(0),
            transform: Transform3::identity(),
            attributes: Vec::new(),
        },
    ))
    .unwrap();
    b.insert_entity(raw_entity(
        2,
        SpaceId::Model,
        SemanticGeometry::Line {
            start: point(0.0, 0.0),
            end: point(1.0, 0.0),
        },
    ))
    .unwrap();
    let parameters = vec![DynamicBlockParameter {
        name: "Radial".into(),
        description: "radius".into(),
        type_code: 1,
        units: 2,
        value: DynamicBlockParameterValue::Real(20.0),
        allowed_values: vec![DynamicBlockParameterValue::Real(5.0)],
        show: true,
        visible: true,
        read_only: true,
        parameter_handle: Some(9001),
        source_unresolved: false,
    }];
    b.set_entity_dynamic_parameters(EntityId(1), parameters.clone())
        .unwrap();
    let db = b.finish().unwrap();
    assert_eq!(
        db.entity_dynamic_parameters(EntityId(1)),
        Some(parameters.as_slice())
    );
    assert!(db.entity_dynamic_parameters(EntityId(2)).is_none());
    // Clearing with an empty list returns the reference to the ordinary state.
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_block(BlockDefinition {
        id: BlockId(0),
        entities: vec![],
        dynamic_visibility: None,
    })
    .unwrap();
    b.insert_entity(raw_entity(
        1,
        SpaceId::Model,
        SemanticGeometry::Insert {
            block: BlockId(0),
            transform: Transform3::identity(),
            attributes: Vec::new(),
        },
    ))
    .unwrap();
    b.set_entity_dynamic_parameters(EntityId(1), parameters)
        .unwrap();
    b.set_entity_dynamic_parameters(EntityId(1), Vec::new())
        .unwrap();
    let db = b.finish().unwrap();
    assert!(db.entity_dynamic_parameters(EntityId(1)).is_none());
}

#[test]
fn entity_dynamic_parameters_refuse_unknown_and_non_insert_entities_and_editable_descriptors() {
    use crate::tables::{DynamicBlockParameter, DynamicBlockParameterValue};
    let editable = DynamicBlockParameter {
        name: "Linear".into(),
        description: String::new(),
        type_code: 1,
        units: 2,
        value: DynamicBlockParameterValue::Real(1.0),
        allowed_values: vec![],
        show: true,
        visible: true,
        read_only: false,
        parameter_handle: Some(1),
        source_unresolved: false,
    };
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_block(BlockDefinition {
        id: BlockId(0),
        entities: vec![],
        dynamic_visibility: None,
    })
    .unwrap();
    b.insert_entity(raw_entity(
        1,
        SpaceId::Model,
        SemanticGeometry::Insert {
            block: BlockId(0),
            transform: Transform3::identity(),
            attributes: Vec::new(),
        },
    ))
    .unwrap();
    b.insert_entity(raw_entity(
        2,
        SpaceId::Model,
        SemanticGeometry::Point(point(0.0, 0.0)),
    ))
    .unwrap();
    // Unknown entity.
    assert!(b
        .set_entity_dynamic_parameters(EntityId(9), vec![editable.clone()])
        .is_err());
    // Existing non-INSERT entity.
    assert!(b
        .set_entity_dynamic_parameters(EntityId(2), vec![editable.clone()])
        .is_err());
    // Editable descriptor on a real INSERT.
    assert!(b
        .set_entity_dynamic_parameters(EntityId(1), vec![editable])
        .is_err());
    // Non-finite value on a real INSERT.
    let non_finite = DynamicBlockParameter {
        name: "Radial".into(),
        description: String::new(),
        type_code: 1,
        units: 2,
        value: DynamicBlockParameterValue::Real(f64::NAN),
        allowed_values: vec![],
        show: true,
        visible: true,
        read_only: true,
        parameter_handle: None,
        source_unresolved: false,
    };
    assert!(b
        .set_entity_dynamic_parameters(EntityId(1), vec![non_finite])
        .is_err());
}

#[test]
fn deleting_an_insert_drops_its_dynamic_parameter_list() {
    use crate::tables::{DynamicBlockParameter, DynamicBlockParameterValue};
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_block(BlockDefinition {
        id: BlockId(0),
        entities: vec![],
        dynamic_visibility: None,
    })
    .unwrap();
    b.insert_entity(raw_entity(
        1,
        SpaceId::Model,
        SemanticGeometry::Insert {
            block: BlockId(0),
            transform: Transform3::identity(),
            attributes: Vec::new(),
        },
    ))
    .unwrap();
    b.set_entity_dynamic_parameters(
        EntityId(1),
        vec![DynamicBlockParameter {
            name: "Radial".into(),
            description: String::new(),
            type_code: 1,
            units: 2,
            value: DynamicBlockParameterValue::Real(5.0),
            allowed_values: vec![],
            show: true,
            visible: true,
            read_only: true,
            parameter_handle: None,
            source_unresolved: false,
        }],
    )
    .unwrap();
    let mut db = b.finish().unwrap();
    assert!(db.entity_dynamic_parameters(EntityId(1)).is_some());
    let mut tx = db
        .begin_drawing_transaction("delete insert", TransactionId(1))
        .unwrap();
    tx.delete_entity(EntityId(1)).unwrap();
    tx.commit().unwrap();
    assert!(db.entity(EntityId(1)).is_none());
    assert!(db.entity_dynamic_parameters(EntityId(1)).is_none());
}
