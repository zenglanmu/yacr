#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn p3(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}
pub(crate) fn ent(id: u128, layer: LayerId, geometry: SemanticGeometry, order: i64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbEntity".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer,
        space: SpaceId::Model,
        geometry,
        draw_order: order,
    }
}
pub(crate) fn build(entities: Vec<DbEntity>) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(7), "WALLS")] {
        builder
            .insert_layer(Layer {
                id,
                name: name.into(),
                visible: true,
            })
            .unwrap();
    }
    for entity in entities {
        builder.insert_entity(entity).unwrap();
    }
    let drawing = builder.finish().unwrap();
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
pub(crate) fn ref_of(entity: u128) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity: EntityId(entity),
        instance: InstancePath::default(),
        sub_element: None,
    }
}
pub(crate) fn select(session: &mut SessionState, ids: &[u128]) {
    session.selection =
        SelectionSet::from_refs(ids.iter().copied().map(ref_of).collect::<Vec<_>>());
}
pub(crate) fn line(x0: f64, y0: f64, x1: f64, y1: f64) -> SemanticGeometry {
    SemanticGeometry::Line {
        start: p3(x0, y0, 0.0),
        end: p3(x1, y1, 0.0),
    }
}
pub(crate) fn revision(app: &Application) -> Revision {
    app.workspace.documents[&DocumentId(1)].drawing.revision()
}
pub(crate) fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}
pub(crate) fn entity_count(app: &Application) -> usize {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count()
}
pub(crate) fn geometry(app: &Application, id: u128) -> Option<SemanticGeometry> {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(id))
        .map(|entity| entity.geometry.clone())
}
pub(crate) fn present(app: &Application, id: u128) -> bool {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(id))
        .is_some()
}
pub(crate) fn payload(settings: OverkillSettings) -> CommandPayload {
    CommandPayload::SelectionTool(Box::new(SelectionToolPayload::Overkill(Box::new(settings))))
}
pub(crate) fn run(
    app: &mut Application,
    session: &mut SessionState,
    settings: OverkillSettings,
) -> CadResult<CommandOutcome> {
    app.execute(session, command(CommandId::Overkill, payload(settings)))
}
pub(crate) fn codes(outcome: &CommandOutcome) -> Vec<&str> {
    outcome
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code.as_str())
        .collect()
}
#[test]
pub(crate) fn overkill_deletes_duplicates_and_keeps_the_lowest_draw_order() {
    let mut reversed = line(0.0, 0.0, 10.0, 0.0);
    if let SemanticGeometry::Line { start, end } = &mut reversed {
        std::mem::swap(start, end);
    }
    let (mut app, mut session) = build(vec![
        ent(1, LayerId(0), line(0.0, 0.0, 10.0, 0.0), 5),
        ent(2, LayerId(0), line(0.0, 0.0, 10.0, 0.0), 1),
        // Same unordered endpoint pair: a duplicate.
        ent(3, LayerId(0), reversed, 9),
        // Same geometry on another layer: the default compares layers.
        ent(5, LayerId(7), line(0.0, 0.0, 10.0, 0.0), 0),
        // A different line is never merged (not collinear).
        ent(4, LayerId(0), line(0.0, 0.0, 10.0, 5.0), 2),
    ]);
    select(&mut session, &[1, 2, 3, 4, 5]);
    let before = revision(&app);
    let outcome = run(&mut app, &mut session, OverkillSettings::default()).unwrap();

    assert!(
        codes(&outcome).contains(&"overkill.applied"),
        "{:?}",
        outcome.diagnostics
    );
    assert!(!present(&app, 1), "higher draw_order duplicate deleted");
    assert!(present(&app, 2), "lowest draw_order is the keeper");
    assert!(!present(&app, 3), "reversed duplicate deleted");
    assert!(present(&app, 4), "a different line stays");
    assert!(present(&app, 5), "a cross-layer duplicate is not compared");
    assert_eq!(entity_count(&app), 3);
    assert_ne!(revision(&app), before);
    assert_eq!(undo_depth(&app), 1);

    // One undo restores both deleted rows.
    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .unwrap();
    assert_eq!(entity_count(&app), 5);
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn overkill_tolerance_zero_is_exact_and_a_positive_tolerance_compares() {
    let near = || {
        vec![
            ent(1, LayerId(0), line(0.0, 0.0, 10.0, 0.0), 0),
            // Every coordinate is off by 0.001.
            ent(2, LayerId(0), line(0.001, 0.001, 10.001, 0.001), 1),
        ]
    };
    let (mut app, mut session) = build(near());
    select(&mut session, &[1, 2]);
    let before = revision(&app);
    let exact = OverkillSettings {
        tolerance: 0.0,
        ..OverkillSettings::default()
    };
    let outcome = run(&mut app, &mut session, exact).unwrap();
    assert!(codes(&outcome).contains(&"overkill.unchanged"));
    assert_eq!(entity_count(&app), 2);
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);

    let (mut app, mut session) = build(near());
    select(&mut session, &[1, 2]);
    let tolerant = OverkillSettings {
        tolerance: 0.01,
        ..OverkillSettings::default()
    };
    run(&mut app, &mut session, tolerant).unwrap();
    assert_eq!(entity_count(&app), 1);
    assert!(present(&app, 1), "the lower draw_order survives");
}
#[test]
pub(crate) fn overkill_ignore_layer_and_ignore_color_are_honoured() {
    let (mut app, mut session) = build(vec![
        ent(1, LayerId(0), line(0.0, 0.0, 10.0, 0.0), 0),
        ent(2, LayerId(7), line(0.0, 0.0, 10.0, 0.0), 1),
    ]);
    select(&mut session, &[1, 2]);
    run(&mut app, &mut session, OverkillSettings::default()).unwrap();
    assert_eq!(entity_count(&app), 2, "different layers are compared");

    let (mut app, mut session) = build(vec![
        ent(1, LayerId(0), line(0.0, 0.0, 10.0, 0.0), 0),
        ent(2, LayerId(7), line(0.0, 0.0, 10.0, 0.0), 1),
    ]);
    select(&mut session, &[1, 2]);
    let settings = OverkillSettings {
        ignore_layer: true,
        ..OverkillSettings::default()
    };
    run(&mut app, &mut session, settings).unwrap();
    assert_eq!(entity_count(&app), 1, "ignore-layer makes them duplicates");
    assert!(present(&app, 1));

    // Colour: same geometry and layer, one explicitly red.
    let colored = || {
        let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
        builder
            .insert_layer(Layer {
                id: LayerId(0),
                name: "0".into(),
                visible: true,
            })
            .unwrap();
        builder
            .insert_entity(ent(1, LayerId(0), line(0.0, 0.0, 10.0, 0.0), 0))
            .unwrap();
        builder
            .insert_entity(ent(2, LayerId(0), line(0.0, 0.0, 10.0, 0.0), 1))
            .unwrap();
        builder
            .set_entity_render_attributes(
                EntityId(2),
                EntityRenderAttributes {
                    clip: None,
                    color: EntityColor::Explicit([255, 0, 0]),
                    ..EntityRenderAttributes::default()
                },
            )
            .unwrap();
        let drawing = builder.finish().unwrap();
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
    };

    let (mut app, mut session) = colored();
    select(&mut session, &[1, 2]);
    run(&mut app, &mut session, OverkillSettings::default()).unwrap();
    assert_eq!(entity_count(&app), 2, "different colours are compared");

    let (mut app, mut session) = colored();
    select(&mut session, &[1, 2]);
    let settings = OverkillSettings {
        ignore_color: true,
        ..OverkillSettings::default()
    };
    run(&mut app, &mut session, settings).unwrap();
    assert_eq!(entity_count(&app), 1, "ignore-colour makes them duplicates");
    assert!(present(&app, 1));
}
#[test]
pub(crate) fn overkill_combines_partially_overlapping_collinear_lines() {
    let pieces = || {
        vec![
            ent(1, LayerId(0), line(0.0, 0.0, 10.0, 0.0), 0),
            ent(2, LayerId(0), line(5.0, 0.0, 20.0, 0.0), 1),
        ]
    };
    let (mut app, mut session) = build(pieces());
    select(&mut session, &[1, 2]);
    let before = revision(&app);
    let outcome = run(&mut app, &mut session, OverkillSettings::default()).unwrap();
    assert!(codes(&outcome).contains(&"overkill.applied"));
    assert_eq!(entity_count(&app), 1, "the pair becomes one LINE");
    assert!(present(&app, 1), "the lower draw_order is the keeper");
    assert_eq!(
        geometry(&app, 1).unwrap(),
        line(0.0, 0.0, 20.0, 0.0),
        "the keeper stores the union"
    );
    assert_ne!(revision(&app), before);
    assert_eq!(undo_depth(&app), 1);

    // One undo restores both rows and the keeper's original geometry.
    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .unwrap();
    assert_eq!(entity_count(&app), 2);
    assert_eq!(geometry(&app, 1).unwrap(), line(0.0, 0.0, 10.0, 0.0));

    // The option gates the partial-overlap combine.
    let (mut app, mut session) = build(pieces());
    select(&mut session, &[1, 2]);
    let settings = OverkillSettings {
        combine_partial_overlap: false,
        ..OverkillSettings::default()
    };
    let outcome = run(&mut app, &mut session, settings).unwrap();
    assert!(codes(&outcome).contains(&"overkill.unchanged"));
    assert_eq!(entity_count(&app), 2);
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn overkill_combines_end_to_end_collinear_lines() {
    let pieces = || {
        vec![
            ent(1, LayerId(0), line(0.0, 0.0, 10.0, 0.0), 0),
            ent(2, LayerId(0), line(10.0, 0.0, 20.0, 0.0), 1),
        ]
    };
    let (mut app, mut session) = build(pieces());
    select(&mut session, &[1, 2]);
    run(&mut app, &mut session, OverkillSettings::default()).unwrap();
    assert_eq!(entity_count(&app), 1);
    assert_eq!(geometry(&app, 1).unwrap(), line(0.0, 0.0, 20.0, 0.0));

    let (mut app, mut session) = build(pieces());
    select(&mut session, &[1, 2]);
    let settings = OverkillSettings {
        combine_end_to_end: false,
        ..OverkillSettings::default()
    };
    let outcome = run(&mut app, &mut session, settings).unwrap();
    assert!(codes(&outcome).contains(&"overkill.unchanged"));
    assert_eq!(entity_count(&app), 2);
}
#[test]
pub(crate) fn overkill_deletes_an_arc_drawn_over_a_circle() {
    let normal = p3(0.0, 0.0, 1.0);
    let (mut app, mut session) = build(vec![
        ent(
            1,
            LayerId(0),
            SemanticGeometry::Circle {
                center: p3(0.0, 0.0, 0.0),
                normal,
                radius: 5.0,
            },
            0,
        ),
        ent(
            2,
            LayerId(0),
            SemanticGeometry::Arc {
                center: p3(0.0, 0.0, 0.0),
                normal,
                radius: 5.0,
                start: 0.0,
                sweep: std::f64::consts::FRAC_PI_2,
            },
            1,
        ),
    ]);
    select(&mut session, &[1, 2]);
    run(&mut app, &mut session, OverkillSettings::default()).unwrap();
    assert_eq!(entity_count(&app), 1);
    assert!(present(&app, 1), "the circle stays");
    assert!(!present(&app, 2), "the redundant arc is deleted");
    assert_eq!(undo_depth(&app), 1);
}
