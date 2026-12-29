
const DEFAULT_CENTERMARK_MESSAGE: &str = "CENTERMARK: arm length is 10% of the source radius \
     (the declared default; pass `CENTERMARK ARM <distance>` or `CENTERMARK <factor>x` to \
     override)";
const PAPER_CENTER_ORDER: i64 = 805;

fn p3(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn entity(
    id: u128,
    layer: LayerId,
    space: SpaceId,
    type_key: &str,
    geometry: SemanticGeometry,
    draw_order: i64,
) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: type_key.into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer,
        space,
        geometry,
        draw_order,
    }
}

fn fixture(
    layers: &[(LayerId, &str, bool)],
    paper_layout: Option<LayoutId>,
    entities: Vec<DbEntity>,
) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name, visible) in layers {
        builder
            .insert_layer(Layer {
                id: *id,
                name: (*name).into(),
                visible: *visible,
            })
            .unwrap();
    }
    if let Some(id) = paper_layout {
        builder
            .insert_layout(Layout {
                id,
                name: "Sheet1".into(),
                viewports: Vec::new(),
            })
            .unwrap();
    }
    for entity in entities {
        builder.insert_entity(entity).unwrap();
    }
    let (app, mut session, _) = app_from_builder(builder);
    if let Some(id) = paper_layout {
        session.active_space = SpaceId::Paper(id);
    }
    (app, session)
}

fn slot_geometries(start: Point3, end: Point3, width: f64) -> Vec<SemanticGeometry> {
    let dx = end.x - start.x;
    let dy = end.y - start.y;
    let length = dx.hypot(dy);
    let (ux, uy) = (dx / length, dy / length);
    let (nx, ny) = (-uy, ux);
    let half = width * 0.5;
    let at = |base: Point3, sx: f64, sy: f64| Point3 {
        x: base.x + sx * half,
        y: base.y + sy * half,
        z: base.z,
    };
    let start_plus = at(start, nx, ny);
    let start_minus = at(start, -nx, -ny);
    let end_plus = at(end, nx, ny);
    let end_minus = at(end, -nx, -ny);
    let angle = dy.atan2(dx);
    let normal = p3(0.0, 0.0, 1.0);
    vec![
        SemanticGeometry::Line {
            start: start_plus,
            end: end_plus,
        },
        SemanticGeometry::Line {
            start: start_minus,
            end: end_minus,
        },
        SemanticGeometry::Arc {
            center: start,
            normal,
            radius: half,
            start: angle + std::f64::consts::FRAC_PI_2,
            sweep: std::f64::consts::PI,
        },
        SemanticGeometry::Arc {
            center: end,
            normal,
            radius: half,
            start: angle + std::f64::consts::FRAC_PI_2,
            sweep: -std::f64::consts::PI,
        },
    ]
}

fn slot_entities(
    start: Point3,
    end: Point3,
    width: f64,
    space: SpaceId,
    layer: LayerId,
    first_id: u128,
) -> Vec<DbEntity> {
    slot_geometries(start, end, width)
        .into_iter()
        .enumerate()
        .map(|(index, geometry)| {
            let type_key = if index < 2 { "AcDbLine" } else { "AcDbArc" };
            entity(
                first_id + index as u128,
                layer,
                space.clone(),
                type_key,
                geometry,
                index as i64,
            )
        })
        .collect()
}

fn line_entity(id: u128, start: Point3, end: Point3, space: SpaceId) -> DbEntity {
    entity(
        id,
        LayerId(0),
        space,
        "AcDbLine",
        SemanticGeometry::Line { start, end },
        id as i64,
    )
}

fn circle_entity(id: u128, center: Point3, radius: f64, space: SpaceId) -> DbEntity {
    entity(
        id,
        LayerId(0),
        space,
        "AcDbCircle",
        SemanticGeometry::Circle {
            center,
            normal: p3(0.0, 0.0, 1.0),
            radius,
        },
        id as i64,
    )
}

fn drawing(app: &Application) -> &DrawingDatabase {
    app.workspace.documents[&DocumentId(1)].drawing.as_ref()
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

fn entity_count(app: &Application) -> usize {
    drawing(app).entities().count()
}

fn model_count(app: &Application) -> usize {
    drawing(app).model_space().len()
}

fn select(session: &mut SessionState, ids: &[u128]) {
    session.selection = SelectionSet::from_refs(ids.iter().map(|id| SelectionRef {
        document: DocumentId(1),
        entity: EntityId(*id),
        instance: InstancePath::default(),
        sub_element: None,
    }));
}

fn execute_payload(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(session, command(id, payload))
}

fn execute(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
) -> CadResult<CommandOutcome> {
    execute_payload(app, session, id, CommandPayload::None)
}

fn undo(app: &mut Application, session: &mut SessionState) {
    execute(app, session, CommandId::Undo).expect("undo replays the recorded step");
}

fn slot_payload(mode: crate::SlotCenterMode, arm: Option<crate::CenterArm>) -> CommandPayload {
    CommandPayload::Center(crate::CenterEditPayload::Mark(crate::CenterMarkCommand {
        arm,
        slot: Some(mode),
    }))
}

fn run_mark(
    app: &mut Application,
    session: &mut SessionState,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    execute_payload(
        app,
        session,
        CommandId::Extended(ExtendedCommandId::CenterMark),
        payload,
    )
}

fn run_slot(
    app: &mut Application,
    session: &mut SessionState,
    start: Point3,
    end: Point3,
    width: f64,
) -> CadResult<CommandOutcome> {
    execute_payload(
        app,
        session,
        CommandId::Slot,
        CommandPayload::Slot(crate::SlotInput { start, end, width }),
    )
}

fn drawview(app: &mut Application, session: &mut SessionState, direction: &str) {
    execute_payload(
        app,
        session,
        CommandId::DrawView,
        CommandPayload::DrawingView(crate::DrawingViewInput {
            direction: direction.into(),
            scale: 1.0,
            rotate: None,
            hidden: false,
        }),
    )
    .unwrap_or_else(|error| panic!("DRAWVIEW {direction}: {error}"));
}

fn layout_of(session: &SessionState) -> LayoutId {
    match &session.active_space {
        SpaceId::Paper(layout) => *layout,
        other => panic!("the active space must be a paper sheet, got {other:?}"),
    }
}

fn supported_viewport(
    app: &Application,
    session: &SessionState,
    index: usize,
) -> Box<cad_representation::layout::ViewportTransform> {
    let layout = layout_of(session);
    let row = drawing(app).layout(layout).expect("layout").clone();
    match cad_representation::layout::viewport_transform(&row.viewports[index]) {
        cad_representation::layout::ViewportState::Supported(transform) => transform,
        cad_representation::layout::ViewportState::Unsupported(reason) => {
            panic!("viewport {index} must be supported: {}", reason.message)
        }
    }
}

fn layer_id(app: &Application, name: &str) -> LayerId {
    drawing(app)
        .layers()
        .find(|layer| layer.name == name)
        .unwrap_or_else(|| panic!("missing layer {name}"))
        .id
}

fn copy_entities(app: &Application, layer: LayerId) -> Vec<DbEntity> {
    drawing(app)
        .entities()
        .filter(|entity| entity.layer == layer && entity.space == SpaceId::Model)
        .cloned()
        .collect()
}

fn created_geometries(app: &Application, outcome: &CommandOutcome) -> Vec<SemanticGeometry> {
    outcome
        .objects
        .iter()
        .map(|object| {
            drawing(app)
                .entity(EntityId(object.0))
                .expect("created entity is present")
                .geometry
                .clone()
        })
        .collect()
}

fn points_close(a: Point3, b: Point3) -> bool {
    (a.x - b.x).abs() <= 1e-9 && (a.y - b.y).abs() <= 1e-9 && (a.z - b.z).abs() <= 1e-9
}

fn has_line(geometries: &[SemanticGeometry], start: Point3, end: Point3) -> bool {
    geometries.iter().any(|geometry| match geometry {
        SemanticGeometry::Line {
            start: actual_start,
            end: actual_end,
        } => points_close(*actual_start, start) && points_close(*actual_end, end),
        _ => false,
    })
}

fn assert_cross(geometries: &[SemanticGeometry], center: Point3, arm: f64) {
    assert!(
        has_line(
            geometries,
            p3(center.x - arm, center.y, center.z),
            p3(center.x + arm, center.y, center.z)
        ),
        "missing horizontal arm at {center:?}; got {geometries:?}"
    );
    assert!(
        has_line(
            geometries,
            p3(center.x, center.y - arm, center.z),
            p3(center.x, center.y + arm, center.z)
        ),
        "missing vertical arm at {center:?}; got {geometries:?}"
    );
}

fn assert_paper_line_rows(app: &Application, outcome: &CommandOutcome, layout: LayoutId) {
    for object in &outcome.objects {
        let entity = drawing(app)
            .entity(EntityId(object.0))
            .expect("created paper entity is present");
        assert_eq!(entity.object.type_key, "AcDbLine");
        assert_eq!(entity.layer, LayerId(0));
        assert_eq!(entity.space, SpaceId::Paper(layout));
        assert_eq!(entity.draw_order, PAPER_CENTER_ORDER);
        match &entity.geometry {
            SemanticGeometry::Line { start, end } => {
                assert_eq!(start.z, 0.0, "paper LINE z is flattened to 0");
                assert_eq!(end.z, 0.0, "paper LINE z is flattened to 0");
            }
            other => panic!("a paper centre row is a LINE: {other:?}"),
        }
    }
}

fn assert_slot_selection_refusal(entities: Vec<DbEntity>, ids: &[u128]) -> String {
    let (mut app, mut session) = fixture(&[(LayerId(0), "0", true)], None, entities);
    let before_revision = revision(&app);
    let before_depth = undo_depth(&app);
    let before_count = entity_count(&app);
    select(&mut session, ids);
    let error = run_mark(
        &mut app,
        &mut session,
        slot_payload(crate::SlotCenterMode::Ends, None),
    )
    .expect_err("the slot mode must refuse");
    let text = error.to_string();
    assert!(text.contains("centermark.slot_selection"), "{text}");
    assert_eq!(revision(&app), before_revision);
    assert_eq!(undo_depth(&app), before_depth);
    assert_eq!(entity_count(&app), before_count);
    text
}

#[test]
fn slot_ends_in_model_writes_four_lines_on_the_active_layer_and_undoes_once() {
    let (mut app, mut session) = application_with_document();
    let made = run_slot(
        &mut app,
        &mut session,
        p3(0.0, 0.0, 0.0),
        p3(10.0, 0.0, 0.0),
        2.0,
    )
    .expect("SLOT");
    let ids: Vec<u128> = made.objects.iter().map(|object| object.0).collect();
    assert_eq!(ids.len(), 4);
    session.active_layer = LayerId(3);
    let before_revision = revision(&app);
    let before_depth = undo_depth(&app);
    let before_count = model_count(&app);
    select(&mut session, &[ids[3], ids[1], ids[0], ids[2]]);
    let outcome = run_mark(
        &mut app,
        &mut session,
        slot_payload(crate::SlotCenterMode::Ends, None),
    )
    .expect("slot ends");
    assert_eq!(outcome.objects.len(), 4);
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));
    assert_eq!(undo_depth(&app), before_depth + 1);
    assert_eq!(model_count(&app), before_count + 4);
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "centermark.applied");
    assert_eq!(outcome.diagnostics[0].message, DEFAULT_CENTERMARK_MESSAGE);
    let geometries = created_geometries(&app, &outcome);
    for center in [p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0)] {
        assert_cross(&geometries, center, 0.1);
    }
    for object in &outcome.objects {
        let created = drawing(&app).entity(EntityId(object.0)).unwrap();
        assert_eq!(created.layer, LayerId(3));
        assert_eq!(created.space, SpaceId::Model);
    }
    undo(&mut app, &mut session);
    assert_eq!(model_count(&app), before_count);
    assert_eq!(undo_depth(&app), before_depth);
}
