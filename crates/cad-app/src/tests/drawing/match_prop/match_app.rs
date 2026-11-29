#![allow(unused_imports, unused_macros)]
use super::*;

/// A drawing with layers `0`/`WALLS`, linetypes `CONTINUOUS`/`DASHED`, a block
/// with one member (id 100) plus an INSERT (id 4), and three model-space
/// entities:
///
/// * id 1 — a **property-rich** LINE on `WALLS` (the usual source);
/// * id 2 — a plain LINE with an explicit `CONTINUOUS` linetype scale 2.5;
/// * id 3 — a plain ARC (a different kind, valid destination).
pub(crate) fn match_app() -> (Application, SessionState) {
    match_app_with_source(source_attributes())
}
/// The same fixture with the source entity's display attributes replaced, so a
/// test can store a legal-but-unwritable display state on the source.
pub(crate) fn match_app_with_source(
    attributes: EntityRenderAttributes,
) -> (Application, SessionState) {
    match_app_with_source_and_locked(attributes, None)
}
pub(crate) fn match_app_with_source_and_locked(
    attributes: EntityRenderAttributes,
    locked: Option<LayerId>,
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
    if let Some(layer) = locked {
        b.set_layer_attributes(
            layer,
            cad_db::LayerAttributes {
                locked: true,
                ..cad_db::LayerAttributes::default()
            },
        )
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

    let mut source = ent(
        1,
        SemanticGeometry::Line {
            start: point(0.0, 0.0),
            end: point(10.0, 0.0),
        },
        1,
    );
    source.layer = LayerId(1);
    b.insert_entity(source).unwrap();
    b.set_entity_render_attributes(EntityId(1), attributes)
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
    b.set_entity_render_attributes(EntityId(2), destination_attributes())
        .unwrap();

    b.insert_entity(ent(
        3,
        SemanticGeometry::Arc {
            center: point(0.0, 0.0),
            normal: p3(0.0, 0.0, 1.0),
            radius: 5.0,
            start: 0.0,
            sweep: 1.0,
        },
        3,
    ))
    .unwrap();
    b.insert_entity(ent(
        4,
        SemanticGeometry::Insert {
            block: BlockId(0),
            transform: Transform3::translation(p3(5.0, 5.0, 0.0)),
            attributes: Vec::new(),
        },
        4,
    ))
    .unwrap();
    let drawing = b.finish().unwrap();

    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        Document {
            id: DocumentId(1),
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([11u8; 32]),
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
/// The source's five writable display values: `layer` lives on the entity row
/// (set by the fixture), the other four here.
pub(crate) fn source_attributes() -> EntityRenderAttributes {
    EntityRenderAttributes {
        clip: None,
        transparency: EntityTransparency::Explicit(0.5),
        color: EntityColor::Explicit([255, 0, 0]),
        lineweight: EntityLineWeight::Explicit(0.35),
        linetype: EntityLineType::Explicit {
            name: "DASHED".into(),
            pattern: LinetypePattern::from_elements([0.5, -0.25]),
            scale: 1.0,
        },
        ..EntityRenderAttributes::default()
    }
}
/// A destination whose display values differ from [`source_attributes`] in every
/// attribute, with a linetype scale the default paint replaces (the scale is a
/// separate Settings toggle).
pub(crate) fn destination_attributes() -> EntityRenderAttributes {
    EntityRenderAttributes {
        clip: None,
        linetype: EntityLineType::Explicit {
            name: "CONTINUOUS".into(),
            pattern: LinetypePattern::continuous(),
            scale: 2.5,
        },
        linetype_scale: 2.5,
        ..EntityRenderAttributes::default()
    }
}
/// The display values a destination is expected to hold after the default paint
/// from the fixture's source: all four display attributes plus the source's
/// linetype scale.
pub(crate) fn painted_attributes(scale: f64) -> EntityRenderAttributes {
    EntityRenderAttributes {
        clip: None,
        transparency: EntityTransparency::Explicit(0.5),
        color: EntityColor::Explicit([255, 0, 0]),
        lineweight: EntityLineWeight::Explicit(0.35),
        linetype: EntityLineType::Explicit {
            name: "DASHED".into(),
            pattern: LinetypePattern::from_elements([0.5, -0.25]),
            scale,
        },
        linetype_scale: scale,
        ..EntityRenderAttributes::default()
    }
}
pub(crate) fn run_match(
    app: &mut Application,
    session: &mut SessionState,
) -> CadResult<CommandOutcome> {
    execute(app, session, CommandId::MatchProp, CommandPayload::None)
}
pub(crate) fn approx(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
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
pub(crate) fn undo(app: &mut Application, session: &mut SessionState) {
    execute(app, session, CommandId::Undo, CommandPayload::None).unwrap();
}
#[test]
pub(crate) fn same_kind_copies_all_five_properties_in_one_undo_step() {
    let (mut app, mut session) = match_app();
    session.selection.replace([ref_of(1), ref_of(2)]);
    let before = revision(&app);

    let outcome = run_match(&mut app, &mut session).unwrap();

    // One transaction: one revision bump, one changed entity.
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(
        stored_layer(&app, 2),
        LayerId(1),
        "layer comes from the source"
    );
    assert_eq!(
        stored_attributes(&app, 2),
        painted_attributes(1.0),
        "colour/linetype/lineweight/transparency and the source linetype scale \
         come from the source"
    );
    // The source itself is untouched.
    assert_eq!(stored_layer(&app, 1), LayerId(1));
    assert_eq!(stored_attributes(&app, 1), source_attributes());

    let changes = outcome.changes.expect("the edit publishes a ChangeSet");
    assert_eq!(changes.changes.len(), 1, "only the destination changed");
    let mask = changes
        .changes
        .iter()
        .find_map(|change| match change {
            ObjectChange::Update(object, mask) if object.0 == 2 => Some(*mask),
            _ => None,
        })
        .expect("an update for the destination");
    assert!(
        mask.contains(ChangeMask::STYLE) && mask.invalidates_representation(),
        "a display-attribute edit is a style change: {mask:?}"
    );
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "drawing.matchprop"));

    // Exactly one undo step restores both state layers of the destination, and
    // nothing else remains to undo.
    undo(&mut app, &mut session);
    assert_eq!(stored_layer(&app, 2), LayerId(0));
    assert_eq!(stored_attributes(&app, 2), destination_attributes());
    assert_eq!(
        stored_layer(&app, 1),
        LayerId(1),
        "the source was never staged"
    );
    assert!(!app.can_undo(&DocumentId(1)), "exactly one undo entry");

    // Redo restores the painted values.
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(stored_layer(&app, 2), LayerId(1));
    assert_eq!(stored_attributes(&app, 2), painted_attributes(1.0));
}
#[test]
pub(crate) fn different_kinds_copy_when_every_value_is_valid() {
    let (mut app, mut session) = match_app();
    // A LINE source painted onto an ARC destination: different kinds are the
    // point of MATCHPROP, and every one of the five values is valid for an ARC.
    session.selection.replace([ref_of(1), ref_of(3)]);
    let before = revision(&app);

    run_match(&mut app, &mut session).unwrap();

    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(stored_layer(&app, 3), LayerId(1));
    assert_eq!(
        stored_attributes(&app, 3),
        painted_attributes(1.0),
        "the ARC's own (symbolic) linetype had scale 1.0"
    );
}
#[test]
pub(crate) fn destination_already_matching_contributes_no_change() {
    let (mut app, mut session) = match_app();
    // Paint entity 2 once so it matches the source, then select it again together
    // with a still-mismatching destination (the ARC).
    session.selection.replace([ref_of(1), ref_of(2)]);
    run_match(&mut app, &mut session).unwrap();
    assert_eq!(stored_attributes(&app, 2), painted_attributes(1.0));

    session.selection.replace([ref_of(1), ref_of(2), ref_of(3)]);
    let before = revision(&app);
    let outcome = run_match(&mut app, &mut session).unwrap();

    // Only the ARC changes: one revision bump, one ChangeSet entry, one undo entry.
    assert_eq!(revision(&app), Revision(before.0 + 1));
    let changes = outcome.changes.expect("the edit publishes a ChangeSet");
    assert_eq!(changes.changes.len(), 1);
    assert!(matches!(
        changes.changes[0],
        ObjectChange::Update(object, _) if object.0 == 3
    ));

    undo(&mut app, &mut session);
    assert_eq!(
        stored_attributes(&app, 3),
        EntityRenderAttributes::default(),
        "undo restores only the entity that changed"
    );
    assert_eq!(
        stored_attributes(&app, 2),
        painted_attributes(1.0),
        "the already-matching destination was never staged"
    );
    // The second command recorded exactly one entry: undoing it removed only the
    // ARC. The earlier paint is still undoable and restores entity 2.
    assert!(app.can_undo(&DocumentId(1)), "the earlier paint remains");
    undo(&mut app, &mut session);
    assert_eq!(stored_attributes(&app, 2), destination_attributes());
    assert!(!app.can_undo(&DocumentId(1)));
}
#[test]
pub(crate) fn all_destinations_matching_is_a_no_op_without_an_undo_entry() {
    let (mut app, mut session) = match_app();
    session.selection.replace([ref_of(1), ref_of(2)]);
    run_match(&mut app, &mut session).unwrap();
    let before = revision(&app);

    let outcome = run_match(&mut app, &mut session).unwrap();

    assert!(outcome.changes.is_none(), "a no-op publishes no ChangeSet");
    assert_eq!(revision(&app), before, "no revision bump");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "matchprop.unchanged"),
        "an explicit nothing-to-change completion: {:?}",
        outcome.diagnostics
    );
    assert_eq!(stored_attributes(&app, 2), painted_attributes(1.0));
    // Undo removes the *first* paint (the only real entry), never an empty one.
    undo(&mut app, &mut session);
    assert_eq!(stored_attributes(&app, 2), destination_attributes());
    assert!(!app.can_undo(&DocumentId(1)), "no empty undo entry");
}
#[test]
pub(crate) fn fewer_than_two_entities_is_refused_by_name() {
    let (mut app, mut session) = match_app();
    let before = revision(&app);

    // Zero selection and a single selection are the same refusal: MATCHPROP has
    // no source-without-destination form.
    for selection in [Vec::new(), vec![ref_of(1)]] {
        session.selection.replace(selection);
        let error = run_match(&mut app, &mut session).unwrap_err();
        assert!(
            format!("{error:?}").contains("matchprop.needs_two"),
            "got {error:?}"
        );
        assert_eq!(revision(&app), before, "a refusal writes nothing");
        assert!(!app.can_undo(&DocumentId(1)), "no undo entry");
    }
}
