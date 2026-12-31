fn point3(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

/// A drawing with several block definitions and control references.
fn builder() -> DrawingDatabaseBuilder {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(7), "WALLS")] {
        b.insert_layer(Layer {
            id,
            name: name.into(),
            visible: true,
        })
        .unwrap();
    }
    b.insert_layout(Layout {
        id: LayoutId(1),
        name: "L1".into(),
        viewports: Vec::new(),
    })
    .unwrap();

    // The source definition: a circle (order 1), a nested INSERT into block 1
    // (order 2) and a line (order 3), all in the block's local frame.
    b.insert_block(BlockDefinition {
        id: DbBlockId(0),
        entities: vec![EntityId(100), EntityId(105), EntityId(101)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.set_block_metadata(DbBlockId(0), "Widget", point(2.0, 3.0))
        .unwrap();
    b.insert_entity(block_member(0, 100, 1, geometry_circle(4.0), LayerId(0)))
        .unwrap();
    b.insert_entity(block_member(
        0,
        105,
        2,
        SemanticGeometry::Insert {
            block: DbBlockId(1),
            transform: Transform3::translation(point3(1.0, 1.0, 0.0)),
            attributes: Vec::new(),
        },
        LayerId(0),
    ))
    .unwrap();
    b.insert_entity(block_member(0, 101, 3, geometry_line(), LayerId(7)))
        .unwrap();

    // A second named block used by the case-insensitive name test.
    b.insert_block(BlockDefinition {
        id: DbBlockId(1),
        entities: vec![EntityId(102)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.set_block_metadata(DbBlockId(1), "Gadget", point(0.0, 0.0))
        .unwrap();
    b.insert_entity(block_member(1, 102, 1, geometry_line(), LayerId(0)))
        .unwrap();

    // An unnamed block.
    b.insert_block(BlockDefinition {
        id: DbBlockId(2),
        entities: vec![EntityId(103)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.insert_entity(block_member(2, 103, 1, geometry_line(), LayerId(0)))
        .unwrap();

    // A dynamic block (descriptor on the definition).
    b.insert_block(BlockDefinition {
        id: DbBlockId(3),
        entities: vec![EntityId(104)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.set_block_metadata(DbBlockId(3), "Dyn", point(0.0, 0.0))
        .unwrap();
    b.insert_entity(block_member(3, 104, 1, geometry_line(), LayerId(0)))
        .unwrap();
    b.set_block_dynamic_visibility(
        DbBlockId(3),
        DynamicBlockVisibility {
            member_entities: vec![EntityId(104)],
            states: vec![DynamicBlockState {
                name: "A".into(),
                entities: vec![EntityId(104)],
            }],
            active_state: Some("A".into()),
        },
    )
    .unwrap();

    // Two model-space references to the source definition. The second carries a
    // concrete attribute value, a different layer and draw order.
    b.insert_entity(insert_entity(
        1,
        DbBlockId(0),
        Transform3::translation(point3(10.0, 0.0, 0.0)),
        Vec::new(),
        LayerId(0),
        5,
    ))
    .unwrap();
    b.insert_entity(insert_entity(
        2,
        DbBlockId(0),
        Transform3::translation(point3(20.0, 0.0, 0.0)),
        vec![attribute_value()],
        LayerId(7),
        7,
    ))
    .unwrap();

    // Control entities: a plain line and references that refuse by name.
    b.insert_entity(model_entity(3, geometry_line(), LayerId(0), 1))
        .unwrap();
    // Paper-space reference (`makeunique.space`).
    b.insert_entity(DbEntity {
        space: DbSpaceId::Paper(LayoutId(1)),
        ..insert_entity(
            4,
            DbBlockId(0),
            Transform3::translation(point3(0.0, 0.0, 0.0)),
            Vec::new(),
            LayerId(0),
            0,
        )
    })
    .unwrap();
    // A reference whose block definition is missing.
    b.insert_entity(insert_entity(
        6,
        DbBlockId(99),
        Transform3::translation(point3(0.0, 0.0, 0.0)),
        Vec::new(),
        LayerId(0),
        0,
    ))
    .unwrap();
    // References to the unnamed and the dynamic definitions.
    b.insert_entity(insert_entity(
        7,
        DbBlockId(2),
        Transform3::translation(point3(0.0, 0.0, 0.0)),
        Vec::new(),
        LayerId(0),
        0,
    ))
    .unwrap();
    b.insert_entity(insert_entity(
        8,
        DbBlockId(3),
        Transform3::translation(point3(0.0, 0.0, 0.0)),
        Vec::new(),
        LayerId(0),
        0,
    ))
    .unwrap();
    b
}

fn geometry_line() -> SemanticGeometry {
    SemanticGeometry::Line {
        start: point(0.0, 0.0),
        end: point(1.0, 0.0),
    }
}

fn geometry_circle(radius: f64) -> SemanticGeometry {
    SemanticGeometry::Circle {
        center: point(0.0, 0.0),
        normal: point3(0.0, 0.0, 1.0),
        radius,
    }
}

fn model_entity(id: u128, geometry: SemanticGeometry, layer: LayerId, order: i64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbEntity".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer,
        space: DbSpaceId::Model,
        geometry,
        draw_order: order,
    }
}

fn block_member(
    block: u128,
    id: u128,
    order: i64,
    geometry: SemanticGeometry,
    layer: LayerId,
) -> DbEntity {
    DbEntity {
        space: DbSpaceId::Block(DbBlockId(block)),
        ..model_entity(id, geometry, layer, order)
    }
}

fn insert_entity(
    id: u128,
    block: DbBlockId,
    transform: Transform3,
    attributes: Vec<AttributeValue>,
    layer: LayerId,
    order: i64,
) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbBlockReference".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer,
        space: DbSpaceId::Model,
        geometry: SemanticGeometry::Insert {
            block,
            transform,
            attributes,
        },
        draw_order: order,
    }
}

fn attribute_value() -> AttributeValue {
    AttributeValue {
        tag: "TAG".into(),
        value: "VALUE".into(),
        flags: Default::default(),
        text: Default::default(),
        layer: LayerId(0),
        appearance: Default::default(),
        single_line_value: None,
        source_handle: None,
    }
}

fn builder_with_name_collision() -> DrawingDatabaseBuilder {
    let mut b = builder();
    b.insert_block(BlockDefinition {
        id: DbBlockId(4),
        entities: vec![EntityId(106)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.set_block_metadata(DbBlockId(4), "widget UNIQUE", point(0.0, 0.0))
        .unwrap();
    b.insert_entity(block_member(4, 106, 1, geometry_line(), LayerId(0)))
        .unwrap();
    b
}

fn finish(b: DrawingDatabaseBuilder) -> (Application, SessionState) {
    let drawing = b.finish().unwrap();
    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        Document {
            id: DocumentId(1),
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([71u8; 32]),
            units: UnitContext::drawing_units(),
            resource_keys: Vec::new(),
            compat: Vec::new(),
            sources: Vec::new(),
            persistence: crate::PersistenceState::untitled(),
        },
    );
    app.workspace.viewports.insert(
        ViewportId(1),
        Viewport::new(ViewportId(1), DocumentId(1), [800.0, 600.0]),
    );
    (app, SessionState::new(DocumentId(1), AppMode::Work))
}

fn drawing(app: &Application) -> &cad_db::DrawingDatabase {
    app.workspace.documents[&DocumentId(1)].drawing.as_ref()
}

fn entity(app: &Application, id: u128) -> DbEntity {
    drawing(app)
        .entity(EntityId(id))
        .cloned()
        .unwrap_or_else(|| panic!("entity {id} should exist"))
}

fn revision(app: &Application) -> Revision {
    drawing(app).revision()
}

fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}

fn select(session: &mut SessionState, id: u128) {
    session.selection = SelectionSet::from_refs([ref_of(id)]);
}

fn make_unique(app: &mut Application, session: &mut SessionState) -> CadResult<CommandOutcome> {
    execute(app, session, CommandId::MakeUnique, CommandPayload::None)
}

fn block_of(entity: &DbEntity) -> DbBlockId {
    match &entity.geometry {
        SemanticGeometry::Insert { block, .. } => *block,
        _ => panic!("expected an INSERT"),
    }
}

fn assert_refused(app: &mut Application, session: &mut SessionState, code: &str) {
    let before_revision = revision(app);
    let before_depth = undo_depth(app);
    let before_selection = session.selection.refs().to_vec();
    let before_blocks = drawing(app).blocks().count();
    let error = make_unique(app, session).unwrap_err();
    let message = format!("{error}");
    assert!(
        message.contains(code),
        "expected refusal {code}, got {message}"
    );
    assert_eq!(
        revision(app),
        before_revision,
        "{code} must not bump revision"
    );
    assert_eq!(undo_depth(app), before_depth, "{code} must not add history");
    assert_eq!(drawing(app).blocks().count(), before_blocks);
    assert_eq!(
        session.selection.refs(),
        before_selection.as_slice(),
        "{code} must not change the selection"
    );
}

#[test]
pub(crate) fn makeunique_clones_one_definition_and_retargets_only_the_selection() {
    let (mut app, mut session) = finish(builder());
    select(&mut session, 1);
    let start_revision = revision(&app);
    let source = entity(&app, 1);

    let outcome = make_unique(&mut app, &mut session).expect("MAKEUNIQUE should succeed");

    // One transaction / one revision / one undo step.
    assert_eq!(revision(&app), Revision(start_revision.0 + 1));
    assert_eq!(undo_depth(&app), 1);
    assert_eq!(drawing(&app).blocks().count(), 5);

    // The clone is named "<source> unique" and reuses the source base point.
    let clone = drawing(&app)
        .block_by_name("Widget unique")
        .expect("the clone is addressable by its derived name");
    let new_block = clone.id;
    assert_ne!(new_block, DbBlockId(0));
    let metadata = drawing(&app)
        .block_metadata(new_block)
        .expect("the clone carries metadata");
    assert_eq!(metadata.name, "Widget unique");
    assert_eq!(metadata.base_point, point(2.0, 3.0));
    assert!(clone.dynamic_visibility.is_none());

    // Fresh member ids, same geometry/layer/draw order, block space, ordered by
    // (draw_order, id) exactly like the database's membership rule.
    assert_eq!(clone.entities.len(), 3);
    assert!(!clone.entities.contains(&EntityId(100)));
    assert!(!clone.entities.contains(&EntityId(105)));
    assert!(!clone.entities.contains(&EntityId(101)));
    let circle_id = clone.entities[0];
    let nested_id = clone.entities[1];
    let line_id = clone.entities[2];
    let circle = drawing(&app).entity(circle_id).unwrap();
    let nested = drawing(&app).entity(nested_id).unwrap();
    let line = drawing(&app).entity(line_id).unwrap();
    assert_eq!(circle.draw_order, 1);
    assert_eq!(nested.draw_order, 2);
    assert_eq!(line.draw_order, 3);
    assert_eq!(circle.space, DbSpaceId::Block(new_block));
    assert_eq!(nested.space, DbSpaceId::Block(new_block));
    assert_eq!(line.space, DbSpaceId::Block(new_block));
    assert_eq!(circle.layer, LayerId(0));
    assert_eq!(line.layer, LayerId(7));
    assert!(matches!(circle.geometry, SemanticGeometry::Circle { .. }));
    assert!(matches!(line.geometry, SemanticGeometry::Line { .. }));
    // A nested reference keeps its existing block, not the clone.
    assert_eq!(block_of(nested), DbBlockId(1));

    // The original definition and the other instance are untouched.
    let original = drawing(&app).block(DbBlockId(0)).unwrap();
    assert_eq!(
        original.entities,
        vec![EntityId(100), EntityId(105), EntityId(101)]
    );
    assert_eq!(
        drawing(&app).block_metadata(DbBlockId(0)).unwrap().name,
        "Widget"
    );
    let other = entity(&app, 2);
    assert_eq!(block_of(&other), DbBlockId(0));

    // Only the selected reference is retargeted; transform, layer, draw order
    // and instance attribute values are preserved.
    let selected = entity(&app, 1);
    assert_eq!(block_of(&selected), new_block);
    match (&source.geometry, &selected.geometry) {
        (
            SemanticGeometry::Insert {
                transform: before_t,
                attributes: before_a,
                ..
            },
            SemanticGeometry::Insert {
                transform: after_t,
                attributes: after_a,
                ..
            },
        ) => {
            assert_eq!(before_t, after_t);
            assert_eq!(before_a, after_a);
        }
        _ => panic!("both should be INSERTs"),
    }
    assert_eq!(selected.layer, source.layer);
    assert_eq!(selected.draw_order, source.draw_order);
    assert_eq!(selected.space, DbSpaceId::Model);

    // The second reference keeps its concrete attribute value.
    match &other.geometry {
        SemanticGeometry::Insert { attributes, .. } => {
            assert_eq!(attributes.len(), 1);
            assert_eq!(attributes[0].tag, "TAG");
            assert_eq!(attributes[0].value, "VALUE");
        }
        _ => panic!("expected an INSERT"),
    }

    let diagnostic = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "drawing.makeunique")
        .expect("the success diagnostic is drawing.makeunique");
    assert!(
        diagnostic.message.contains("Widget unique"),
        "{}",
        diagnostic.message
    );
    assert!(
        diagnostic.message.contains("3 member"),
        "{}",
        diagnostic.message
    );

    // Undo restores the original definition and the selected reference, removes
    // the clone; redo applies the same step again.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(drawing(&app).blocks().count(), 4);
    assert_eq!(block_of(&entity(&app, 1)), DbBlockId(0));
    assert!(drawing(&app).block_by_name("Widget unique").is_none());

    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo");
    let restored = drawing(&app).block_by_name("Widget unique").unwrap().id;
    assert_eq!(block_of(&entity(&app, 1)), restored);
}
