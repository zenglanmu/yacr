#![allow(unused_imports, unused_macros)]
use super::*;

/// A drawing with layers `0`/`WALLS`, linetypes `CONTINUOUS`/`DASHED`, two
/// independent lines (ids 1 and 2), a block with one member (id 100) and an
/// INSERT (id 3) so a block-instance ref can be selected.
pub(crate) fn property_app() -> (Application, SessionState) {
    property_app_with(None)
}
pub(crate) fn property_app_with(
    attributes: Option<EntityRenderAttributes>,
) -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(1), "WALLS")] {
        b.insert_layer(Layer {
            id,
            name: name.into(),
            visible: true,
        })
        .unwrap();
    }
    for (id, name, pattern) in [
        (LinetypeId(0), "CONTINUOUS", LinetypePattern::continuous()),
        (
            LinetypeId(1),
            "DASHED",
            LinetypePattern::from_elements([0.5, -0.25]),
        ),
    ] {
        b.insert_linetype(LineType {
            id,
            name: name.into(),
            pattern,
            complex: false,
        })
        .unwrap();
    }
    b.insert_block(BlockDefinition {
        id: BlockId(0),
        entities: vec![EntityId(100)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.insert_entity(ent(
        100,
        SemanticGeometry::Line {
            start: point(0.0, 0.0),
            end: point(1.0, 0.0),
        },
        0,
    ))
    .unwrap();
    b.insert_entity(ent(
        1,
        SemanticGeometry::Line {
            start: point(0.0, 0.0),
            end: point(10.0, 0.0),
        },
        1,
    ))
    .unwrap();
    b.insert_entity(ent(
        2,
        SemanticGeometry::Line {
            start: point(0.0, 1.0),
            end: point(10.0, 1.0),
        },
        2,
    ))
    .unwrap();
    b.insert_entity(ent(
        3,
        SemanticGeometry::Insert {
            block: BlockId(0),
            transform: Transform3::translation(p3(5.0, 5.0, 0.0)),
            attributes: Vec::new(),
        },
        3,
    ))
    .unwrap();
    if let Some(attributes) = attributes {
        b.set_entity_render_attributes(EntityId(1), attributes)
            .unwrap();
    }
    let drawing = b.finish().unwrap();

    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        Document {
            id: DocumentId(1),
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([9u8; 32]),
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
pub(crate) fn set_property(
    app: &mut Application,
    session: &mut SessionState,
    key: &str,
    value: &str,
) -> CadResult<CommandOutcome> {
    execute(
        app,
        session,
        CommandId::SetEntityProperty,
        CommandPayload::EntityProperty {
            key: key.into(),
            value: value.into(),
        },
    )
}
pub(crate) fn stored_drawing(app: &Application) -> Arc<DrawingDatabase> {
    app.workspace.documents[&DocumentId(1)].drawing.clone()
}
pub(crate) fn stored_layer(app: &Application, entity: u128) -> LayerId {
    stored_drawing(app)
        .entity(EntityId(entity))
        .expect("the entity")
        .layer
}
pub(crate) fn stored_attributes(app: &Application, entity: u128) -> EntityRenderAttributes {
    stored_drawing(app).entity_render_attributes(EntityId(entity))
}
#[test]
pub(crate) fn layer_applies_to_the_whole_selection_as_one_undo_step() {
    let (mut app, mut session) = property_app();
    session.selection.replace([ref_of(1), ref_of(2)]);
    let before = revision(&app);

    let outcome = set_property(&mut app, &mut session, "layer", "WALLS").unwrap();

    // One transaction: one revision bump, every selected entity changed.
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(stored_layer(&app, 1), LayerId(1));
    assert_eq!(stored_layer(&app, 2), LayerId(1));
    let changes = outcome.changes.expect("the edit publishes a ChangeSet");
    assert_eq!(changes.changes.len(), 2);
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "drawing.property.set"));

    // The selection survives the edit and the rows show the new layer.
    assert_eq!(session.selection.len(), 2);
    let drawing = stored_drawing(&app);
    let props = SelectionProperties::extract(&drawing, &session.selection);
    let layer = props.rows.iter().find(|row| row.key == "layer").unwrap();
    assert_eq!(layer.value.as_deref(), Some("WALLS (1)"));
    assert!(!layer.mixed);

    // Exactly one undo step restores both entities, and nothing else remains.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(stored_layer(&app, 1), LayerId(0));
    assert_eq!(stored_layer(&app, 2), LayerId(0));
    assert!(!app.can_undo(&DocumentId(1)));

    // Redo restores the change.
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(stored_layer(&app, 1), LayerId(1));
    assert_eq!(stored_layer(&app, 2), LayerId(1));
}
#[test]
pub(crate) fn invalid_layer_name_is_refused_without_writing_or_history() {
    let (mut app, mut session) = property_app();
    session.selection.replace([ref_of(1), ref_of(2)]);
    let before = revision(&app);

    let error = set_property(&mut app, &mut session, "layer", "NO_SUCH_LAYER").unwrap_err();
    assert!(
        format!("{error:?}").contains("property.unknown_layer"),
        "a stable code, got {error:?}"
    );
    assert_eq!(revision(&app), before, "no revision bump");
    assert_eq!(stored_layer(&app, 1), LayerId(0));
    assert_eq!(stored_layer(&app, 2), LayerId(0));
    assert!(!app.can_undo(&DocumentId(1)), "no undo entry");
}
#[test]
pub(crate) fn transparency_grammar_is_exact_and_never_clamps() {
    let (mut app, mut session) = property_app();
    session.selection.replace([ref_of(1)]);
    let before = revision(&app);

    for invalid in ["91", "-1", "abc", "5.0", "", "+5", " 5"] {
        let error = set_property(&mut app, &mut session, "transparency", invalid).unwrap_err();
        assert!(
            format!("{error:?}").contains("property.invalid_value"),
            "{invalid:?} must be refused, got {error:?}"
        );
    }
    assert_eq!(revision(&app), before, "refusals write nothing");
    assert!(!app.can_undo(&DocumentId(1)));

    // The bounds are accepted, and the percent is converted to opacity once.
    set_property(&mut app, &mut session, "transparency", "90").unwrap();
    let EntityTransparency::Explicit(opacity) = stored_attributes(&app, 1).transparency else {
        panic!("90 percent is an explicit opacity");
    };
    assert!(
        (opacity - 0.1).abs() < 1e-6,
        "90 percent is opacity 0.1, got {opacity}"
    );
    assert_eq!(
        property_value::property_value(
            &stored_drawing(&app),
            stored_drawing(&app).entity(EntityId(1)).unwrap(),
            "transparency",
        )
        .as_deref(),
        Some("90")
    );

    set_property(&mut app, &mut session, "transparency", "0").unwrap();
    assert_eq!(
        stored_attributes(&app, 1).transparency,
        EntityTransparency::Explicit(1.0)
    );
    assert_eq!(
        property_value::property_value(
            &stored_drawing(&app),
            stored_drawing(&app).entity(EntityId(1)).unwrap(),
            "transparency",
        )
        .as_deref(),
        Some("0")
    );
}
#[test]
pub(crate) fn rewriting_the_displayed_percentage_is_a_no_op() {
    // The importer once derived opacity from a source byte (1 - byte/255), so
    // the stored float need not equal the exact percent-derived float. The no-op
    // rule compares the displayed percentage.
    let attributes = EntityRenderAttributes {
        clip: None,
        transparency: EntityTransparency::Explicit(1.0 - 140.0 / 255.0),
        ..EntityRenderAttributes::default()
    };
    let (mut app, mut session) = property_app_with(Some(attributes));
    session.selection.replace([ref_of(1)]);
    let before = revision(&app);
    let displayed = transparency_percent(&app);
    assert_eq!(displayed, 55, "140/255 displays as 55 percent");

    let outcome = set_property(&mut app, &mut session, "transparency", "55").unwrap();
    assert!(
        outcome.changes.is_none(),
        "the displayed value is unchanged"
    );
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
}
pub(crate) fn transparency_percent(app: &Application) -> i32 {
    let drawing = stored_drawing(app);
    let value = property_value::property_value(
        &drawing,
        drawing.entity(EntityId(1)).unwrap(),
        "transparency",
    )
    .expect("a projected transparency");
    value.parse().expect("an integer percent")
}
#[test]
pub(crate) fn non_addressable_ref_refuses_the_whole_selection() {
    let (mut app, mut session) = property_app();
    let instance_member = SelectionRef {
        instance: InstancePath(vec![EntityId(3)]),
        ..ref_of(2)
    };
    let sub_element = SelectionRef {
        sub_element: Some(cad_domain::SubElementId {
            source_key: "face:0".into(),
            topology_revision: Revision(0),
        }),
        ..ref_of(2)
    };
    for bad in [instance_member, sub_element] {
        // One editable ref plus one non-editable ref: the whole command refuses.
        session.selection.replace([ref_of(1), bad]);
        let before = revision(&app);
        let error = set_property(&mut app, &mut session, "layer", "WALLS").unwrap_err();
        assert!(
            format!("{error:?}").contains("property.not_addressable"),
            "got {error:?}"
        );
        assert_eq!(revision(&app), before);
        assert_eq!(stored_layer(&app, 1), LayerId(0), "no partial write");
        assert_eq!(stored_layer(&app, 2), LayerId(0));
        assert!(!app.can_undo(&DocumentId(1)));
    }
}
#[test]
pub(crate) fn setting_the_current_value_creates_no_undo_entry() {
    let (mut app, mut session) = property_app();
    session.selection.replace([ref_of(1), ref_of(2)]);
    let before = revision(&app);

    let outcome = set_property(&mut app, &mut session, "layer", "0").unwrap();
    assert!(outcome.changes.is_none(), "a no-op publishes no ChangeSet");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "property.unchanged"));
    assert_eq!(revision(&app), before, "no revision bump");
    assert!(!app.can_undo(&DocumentId(1)), "no undo entry");
}
#[test]
pub(crate) fn only_the_entities_that_change_are_patched() {
    let (mut app, mut session) = property_app();
    // Entity 1 already sits on WALLS; only entity 2 changes.
    session.selection.replace([ref_of(1)]);
    set_property(&mut app, &mut session, "layer", "WALLS").unwrap();
    session.selection.replace([ref_of(1), ref_of(2)]);
    let before = revision(&app);

    let outcome = set_property(&mut app, &mut session, "layer", "WALLS").unwrap();
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert!(outcome.changes.is_some());
    assert_eq!(stored_layer(&app, 1), LayerId(1));
    assert_eq!(stored_layer(&app, 2), LayerId(1));

    // The undo record holds exactly the one changed entity; undoing leaves the
    // already-WALLS entity untouched.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(stored_layer(&app, 1), LayerId(1));
    assert_eq!(stored_layer(&app, 2), LayerId(0));
}
