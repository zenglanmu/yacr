
fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn line(id: u128, start: Point3, end: Point3) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Line { start, end },
        draw_order: id as i64,
    }
}

fn ref_of(entity: u128) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity: EntityId(entity),
        instance: InstancePath::default(),
        sub_element: None,
    }
}

fn app() -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    let (app, session, _) = app_from_builder(builder);
    (app, session)
}

fn execute(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload,
        },
    )
}

fn refresh(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::None,
        },
    )
}

fn drawing(app: &Application) -> &DrawingDatabase {
    &app.workspace.documents[&DocumentId(1)].drawing
}

/// Insert a closed axis-aligned rectangle as four LINE rows starting at `first`.
fn add_closed_rect(app: &mut Application, first: u128, width: f64, depth: f64, z: f64) {
    let lines = [
        line(first, p(0.0, 0.0, z), p(width, 0.0, z)),
        line(first + 1, p(width, 0.0, z), p(width, depth, z)),
        line(first + 2, p(width, depth, z), p(0.0, depth, z)),
        line(first + 3, p(0.0, depth, z), p(0.0, 0.0, z)),
    ];
    let drawing = Arc::make_mut(
        &mut app
            .workspace
            .documents
            .get_mut(&DocumentId(1))
            .unwrap()
            .drawing,
    );
    let mut staged = drawing
        .begin_drawing_transaction("fixture", TransactionId(120))
        .expect("fixture transaction");
    for entity in lines {
        staged.insert_entity(entity).expect("fixture row");
    }
    staged.commit().expect("fixture commit");
}

fn select_rect(session: &mut SessionState, first: u128) {
    session.selection = SelectionSet::from_refs((0..4u128).map(|index| ref_of(first + index)));
}

fn value_in<'a>(element: &'a BimElement, set: &str, name: &str) -> &'a BimValue {
    &element
        .psets
        .iter()
        .find(|candidate| candidate.name == set)
        .unwrap_or_else(|| panic!("missing pset `{set}`"))
        .properties
        .iter()
        .find(|property| property.name == name)
        .unwrap_or_else(|| panic!("missing property `{set}.{name}`"))
        .value
}

fn real_in(element: &BimElement, set: &str, name: &str) -> f64 {
    match value_in(element, set, name) {
        BimValue::Real { value, .. } => *value,
        other => panic!("expected real `{set}.{name}`, got {other:?}"),
    }
}

fn int_in(element: &BimElement, set: &str, name: &str) -> i64 {
    match value_in(element, set, name) {
        BimValue::Integer(value) => *value,
        other => panic!("expected integer `{set}.{name}`, got {other:?}"),
    }
}

fn text_in<'a>(element: &'a BimElement, set: &str, name: &str) -> &'a str {
    match value_in(element, set, name) {
        BimValue::Text(value) => value.as_str(),
        other => panic!("expected text `{set}.{name}`, got {other:?}"),
    }
}

fn has_pset(element: &BimElement, set: &str) -> bool {
    element.psets.iter().any(|candidate| candidate.name == set)
}

fn assert_native_element(element: &BimElement, category: &str, name: &str) {
    assert_eq!(element.category.as_deref(), Some(category));
    assert_eq!(element.name.as_deref(), Some(name));
    assert_eq!(element.source.connector, "native");
    assert_eq!(element.evidence, BimEvidence::Declared);
}

fn assert_body_row(app: &Application, id: EntityId) {
    let entity = drawing(app).entity(id).expect("solid body row");
    assert_eq!(entity.object.type_key, "AcDb3dSolid");
    assert!(matches!(entity.geometry, SemanticGeometry::Body3d(_)));
}

fn assert_refusal(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: CommandPayload,
    marker: &str,
) {
    let before = drawing(app).revision();
    let undo = app
        .history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0);
    let error = execute(app, session, id, payload).expect_err("must refuse");
    let text = format!("{error:?}");
    assert!(text.contains(marker), "expected `{marker}` in {text}");
    assert_eq!(drawing(app).revision(), before, "refusal writes nothing");
    assert_eq!(
        app.history
            .get(&DocumentId(1))
            .map(|history| history.undo_depth())
            .unwrap_or(0),
        undo
    );
}

#[test]
fn ceiling_defaults_to_point_one_and_round_trips_through_undo() {
    let (mut app, mut session) = app();
    let calls = with_modeler(&mut app);
    add_closed_rect(&mut app, 961, 3.0, 2.0, 0.0);
    select_rect(&mut session, 961);
    let before = drawing(&app).revision();
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Ceiling,
        CommandPayload::None,
    )
    .expect("bare CEILING");
    assert_eq!(drawing(&app).revision(), Revision(before.0 + 1));
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 1);
    assert_eq!(outcome.objects.len(), 1);
    let id = EntityId(outcome.objects[0].0);
    assert_body_row(&app, id);
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].distance, 0.1);
        assert_eq!(calls[0].direction, p(0.0, 0.0, -1.0));
        assert_eq!(calls[0].curves, 4);
    }
    let element = drawing(&app).bim_element(id).expect("ceiling identity");
    assert_native_element(element, "ceiling", "Ceiling 1");
    assert!((real_in(element, "Dimensions", "Thickness") - 0.1).abs() < 1e-12);
    assert!((real_in(element, "Dimensions", "Area") - 6.0).abs() < 1e-12);
    assert!((real_in(element, "Dimensions", "Volume") - 0.6).abs() < 1e-12);
    assert_eq!(text_in(element, "Identity Data", "Category"), "ceiling");
    assert_eq!(text_in(element, "Identity Data", "Name"), "Ceiling 1");
    assert!(!has_pset(element, "Level"));

    refresh(&mut app, &mut session, CommandId::Undo).expect("undo");
    assert!(drawing(&app).entity(id).is_none());
    assert!(drawing(&app).bim_element(id).is_none());
    refresh(&mut app, &mut session, CommandId::Redo).expect("redo");
    assert!(drawing(&app).entity(id).is_some());
    assert_eq!(
        drawing(&app)
            .bim_element(id)
            .and_then(|element| element.name.as_deref()),
        Some("Ceiling 1")
    );

    let typed = execute(
        &mut app,
        &mut session,
        CommandId::Ceiling,
        CommandPayload::Architecture(ArchCommand::Ceiling(SlabInput { thickness: 0.25 })),
    )
    .expect("typed CEILING");
    let typed_id = EntityId(typed.objects[0].0);
    assert_native_element(
        drawing(&app).bim_element(typed_id).expect("typed ceiling"),
        "ceiling",
        "Ceiling 2",
    );
    let calls = calls.lock().unwrap();
    assert_eq!(calls.len(), 2);
    assert!((calls[1].distance - 0.25).abs() < 1e-12);
    assert_eq!(calls[1].direction, p(0.0, 0.0, -1.0));
}

#[test]
fn stair_creates_a_stepped_solid_with_stair_data_and_level() {
    let (mut app, mut session) = app();
    let calls = with_modeler(&mut app);
    execute(
        &mut app,
        &mut session,
        CommandId::Level,
        CommandPayload::Architecture(ArchCommand::Level(LevelInput {
            elevation: 0.0,
            name: Some("Ground".into()),
        })),
    )
    .expect("LEVEL");
    let undo_before = app.history[&DocumentId(1)].undo_depth();
    let before = drawing(&app).revision();
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Stair,
        CommandPayload::Architecture(ArchCommand::Stair(StairInput {
            start: p(0.0, 0.0, 0.0),
            end: p(4.0, 0.0, 0.0),
            width: 1.0,
            risers: 4,
            riser_height: 0.25,
            name: Some("Stair A".into()),
        })),
    )
    .expect("STAIR");
    assert_eq!(drawing(&app).revision(), Revision(before.0 + 1));
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), undo_before + 1);
    assert_eq!(outcome.objects.len(), 1);
    let id = EntityId(outcome.objects[0].0);
    assert_body_row(&app, id);
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].distance, 1.0);
        assert_eq!(calls[0].direction, p(0.0, -1.0, 0.0));
        assert_eq!(calls[0].curves, 10);
        assert!(calls[0].profile.iter().all(|curve| match curve {
            BrepCurve::Line { start, end } => {
                let dx = end.x - start.x;
                let dy = end.y - start.y;
                let dz = end.z - start.z;
                dx * dx + dy * dy + dz * dz > 1e-18
            }
            _ => false,
        }));
        let BrepCurve::Line { start, end } = &calls[0].profile[0] else {
            panic!("stair profile must start with a line");
        };
        assert!((start.x).abs() < 1e-12 && (start.y - 0.5).abs() < 1e-12);
        assert!((end.x - 4.0).abs() < 1e-12 && (end.y - 0.5).abs() < 1e-12);
        let far_vertical = calls[0].profile.iter().any(|curve| match curve {
            BrepCurve::Line { start, end } => {
                (start.x - 4.0).abs() < 1e-12
                    && (end.x - 4.0).abs() < 1e-12
                    && (start.y - 0.5).abs() < 1e-12
                    && (end.y - 0.5).abs() < 1e-12
                    && (start.z).abs() < 1e-12
                    && (end.z - 1.0).abs() < 1e-12
            }
            _ => false,
        });
        assert!(
            far_vertical,
            "the far riser vertical edge (4.0, 1.0) must close the stepped profile"
        );
    }
    let element = drawing(&app).bim_element(id).expect("stair identity");
    assert_native_element(element, "stair", "Stair A");
    assert!((real_in(element, "Dimensions", "Length") - 4.0).abs() < 1e-12);
    assert!((real_in(element, "Dimensions", "Width") - 1.0).abs() < 1e-12);
    assert!((real_in(element, "Dimensions", "Height") - 1.0).abs() < 1e-12);
    assert!((real_in(element, "Dimensions", "Volume") - 2.5).abs() < 1e-12);
    assert_eq!(int_in(element, "Stair Data", "Risers"), 4);
    assert!((real_in(element, "Stair Data", "RiserHeight") - 0.25).abs() < 1e-12);
    assert!((real_in(element, "Stair Data", "TreadDepth") - 1.0).abs() < 1e-12);
    assert!((real_in(element, "Stair Data", "TotalRise") - 1.0).abs() < 1e-12);
    assert!((real_in(element, "Stair Data", "Run") - 4.0).abs() < 1e-12);
    assert!((real_in(element, "Stair Data", "Width") - 1.0).abs() < 1e-12);
    assert_eq!(text_in(element, "Identity Data", "Category"), "stair");
    assert_eq!(text_in(element, "Identity Data", "Name"), "Stair A");
    assert_eq!(text_in(element, "Level", "Name"), "Ground");
    assert!((real_in(element, "Level", "BaseOffset")).abs() < 1e-12);
}

#[test]
fn ramp_creates_a_sloped_solid_with_ramp_data() {
    let (mut app, mut session) = app();
    let calls = with_modeler(&mut app);
    let before = drawing(&app).revision();
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Ramp,
        CommandPayload::Architecture(ArchCommand::Ramp(RampInput {
            start: p(0.0, 0.0, 0.0),
            end: p(6.0, 0.0, 0.0),
            width: 2.0,
            rise: 1.5,
            name: Some("Ramp A".into()),
        })),
    )
    .expect("RAMP");
    assert_eq!(drawing(&app).revision(), Revision(before.0 + 1));
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 1);
    assert_eq!(outcome.objects.len(), 1);
    let id = EntityId(outcome.objects[0].0);
    assert_body_row(&app, id);
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].distance, 2.0);
        assert_eq!(calls[0].direction, p(0.0, -1.0, 0.0));
        assert_eq!(calls[0].curves, 3);
    }
    let element = drawing(&app).bim_element(id).expect("ramp identity");
    assert_native_element(element, "ramp", "Ramp A");
    assert!((real_in(element, "Dimensions", "Length") - 6.0).abs() < 1e-12);
    assert!((real_in(element, "Dimensions", "Width") - 2.0).abs() < 1e-12);
    assert!((real_in(element, "Dimensions", "Height") - 1.5).abs() < 1e-12);
    assert!((real_in(element, "Dimensions", "Volume") - 9.0).abs() < 1e-12);
    assert!((real_in(element, "Ramp Data", "Rise") - 1.5).abs() < 1e-12);
    assert!((real_in(element, "Ramp Data", "Slope") - 0.25).abs() < 1e-12);
    assert!((real_in(element, "Ramp Data", "Length") - 6.0).abs() < 1e-12);
    assert!((real_in(element, "Ramp Data", "Width") - 2.0).abs() < 1e-12);
    assert_eq!(text_in(element, "Identity Data", "Category"), "ramp");
    assert_eq!(text_in(element, "Identity Data", "Name"), "Ramp A");
    assert!(!has_pset(element, "Level"));
}

#[test]
fn footings_center_on_their_point_and_auto_names_count() {
    let (mut app, mut session) = app();
    let calls = with_modeler(&mut app);
    let before = drawing(&app).revision();
    let first = execute(
        &mut app,
        &mut session,
        CommandId::Footing,
        CommandPayload::Architecture(ArchCommand::Footing(FootingInput {
            center: p(1.0, 2.0, 0.0),
            width: 2.0,
            depth: 1.5,
            height: 0.5,
            name: None,
        })),
    )
    .expect("FOOTING");
    let second = execute(
        &mut app,
        &mut session,
        CommandId::Footing,
        CommandPayload::Architecture(ArchCommand::Footing(FootingInput {
            center: p(5.0, 6.0, 1.0),
            width: 1.0,
            depth: 1.0,
            height: 1.0,
            name: None,
        })),
    )
    .expect("second FOOTING");
    assert_eq!(drawing(&app).revision(), Revision(before.0 + 2));
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 2);
    assert_eq!(first.objects.len(), 1);
    assert_eq!(second.objects.len(), 1);
    let first_id = EntityId(first.objects[0].0);
    let second_id = EntityId(second.objects[0].0);
    assert_body_row(&app, first_id);
    assert_body_row(&app, second_id);
    {
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 2);
        assert_eq!(calls[0].distance, 0.5);
        assert_eq!(calls[0].direction, p(0.0, 0.0, 1.0));
        assert_eq!(calls[0].curves, 4);
        assert_eq!(calls[1].distance, 1.0);
        assert_eq!(calls[1].direction, p(0.0, 0.0, 1.0));
        assert_eq!(calls[1].curves, 4);
    }
    let element = drawing(&app)
        .bim_element(first_id)
        .expect("footing identity");
    assert_native_element(element, "footing", "Footing 1");
    assert!((real_in(element, "Dimensions", "Width") - 2.0).abs() < 1e-12);
    assert!((real_in(element, "Dimensions", "Depth") - 1.5).abs() < 1e-12);
    assert!((real_in(element, "Dimensions", "Height") - 0.5).abs() < 1e-12);
    assert!((real_in(element, "Dimensions", "Area") - 3.0).abs() < 1e-12);
    assert!((real_in(element, "Dimensions", "Volume") - 1.5).abs() < 1e-12);
    assert!((real_in(element, "Identity Data", "CenterX") - 1.0).abs() < 1e-12);
    assert!((real_in(element, "Identity Data", "CenterY") - 2.0).abs() < 1e-12);
    assert!((real_in(element, "Identity Data", "CenterZ")).abs() < 1e-12);
    let second_element = drawing(&app)
        .bim_element(second_id)
        .expect("second footing identity");
    assert_native_element(second_element, "footing", "Footing 2");
    assert!((real_in(second_element, "Identity Data", "CenterZ") - 1.0).abs() < 1e-12);
}
