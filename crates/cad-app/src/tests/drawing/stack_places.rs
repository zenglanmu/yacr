
const SYMBOL_ORDER: i64 = 810;
const LEADER_ORDER: i64 = 811;
const ARROW_ORDER: i64 = 812;

fn stack_app() -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    for (id, a, c) in [
        (1u128, (0.0, 0.0), (100.0, 0.0)),
        (2, (100.0, 0.0), (100.0, 60.0)),
        (3, (100.0, 60.0), (0.0, 60.0)),
        (4, (0.0, 60.0), (0.0, 0.0)),
    ] {
        b.insert_entity(ent(
            id,
            SemanticGeometry::Line {
                start: point(a.0, a.1),
                end: point(c.0, c.1),
            },
            id as i64,
        ))
        .unwrap();
    }
    let (app, session, _) = app_from_builder(b);
    (app, session)
}

fn make_drawing(app: &mut Application, session: &mut SessionState) {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::MakeDrawing,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::None,
        },
    )
    .expect("drawing sheet");
}

fn input(
    items: Vec<u32>,
    direction: BalloonStackDirection,
    spacing: f64,
    shape: BalloonShape,
    size: Option<BalloonSize>,
    leaders: Option<Vec<[f64; 2]>>,
) -> BalloonStackInput {
    BalloonStackInput {
        x: 35.0,
        y: 200.0,
        items,
        direction,
        spacing,
        shape,
        size,
        leaders,
    }
}

fn run_stack(
    app: &mut Application,
    session: &mut SessionState,
    payload: BalloonStackInput,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::BalloonStack,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::BalloonStack(payload),
        },
    )
}

fn run_balloon(
    app: &mut Application,
    session: &mut SessionState,
    item: u32,
    x: f64,
    y: f64,
    shape: BalloonShape,
    size: Option<BalloonSize>,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::Balloon,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::Balloon(crate::BalloonInput {
                item,
                x,
                y,
                leader: None,
                shape,
                size,
            }),
        },
    )
}

fn created_entities(app: &Application, outcome: &CommandOutcome) -> Vec<DbEntity> {
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    outcome
        .objects
        .iter()
        .map(|id| {
            drawing
                .entity(EntityId(id.0))
                .expect("created entity is present")
                .clone()
        })
        .collect()
}

fn line_points(entity: &DbEntity) -> ((f64, f64), (f64, f64)) {
    let SemanticGeometry::Line { start, end } = &entity.geometry else {
        panic!("a leader row is a LINE: {entity:?}");
    };
    ((start.x, start.y), (end.x, end.y))
}

fn circle_row(entity: &DbEntity) -> ((f64, f64), f64) {
    let SemanticGeometry::Circle { center, radius, .. } = &entity.geometry else {
        panic!("an outline row is a CIRCLE: {entity:?}");
    };
    ((center.x, center.y), *radius)
}

fn text_row(entity: &DbEntity) -> (&str, (f64, f64), f64) {
    let SemanticGeometry::Text {
        text,
        position,
        height,
        ..
    } = &entity.geometry
    else {
        panic!("expected the item TEXT: {entity:?}");
    };
    (text.as_str(), (position.x, position.y), *height)
}

fn close(actual: (f64, f64), expected: (f64, f64)) -> bool {
    (actual.0 - expected.0).abs() < 1e-9 && (actual.1 - expected.1).abs() < 1e-9
}

fn symbol_band_count(app: &Application) -> usize {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .filter(|entity| {
            entity.space == SpaceId::Paper(LayoutId(1))
                && (SYMBOL_ORDER..=ARROW_ORDER + 1).contains(&entity.draw_order)
        })
        .count()
}

fn execute_id(app: &mut Application, session: &mut SessionState, id: CommandId) {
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
    .expect("history command");
}

fn strip_ids(mut entities: Vec<DbEntity>) -> Vec<DbEntity> {
    for entity in &mut entities {
        entity.id = EntityId(0);
        entity.object.id = ObjectId(0);
    }
    entities
}

#[test]
fn default_stack_places_circles_upward_with_two_mm_gaps_and_one_transaction() {
    let (mut app, mut session) = stack_app();
    make_drawing(&mut app, &mut session);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome = run_stack(
        &mut app,
        &mut session,
        input(
            vec![1, 2, 3],
            BalloonStackDirection::Up,
            2.0,
            BalloonShape::Circle,
            None,
            None,
        ),
    )
    .expect("default stack");
    assert_eq!(outcome.objects.len(), 6, "three circles and three texts");
    let entities = created_entities(&app, &outcome);
    for (index, item) in [1u32, 2, 3].into_iter().enumerate() {
        let center_y = 200.0 + index as f64 * 12.0;
        let circle = &entities[index * 2];
        let text = &entities[index * 2 + 1];
        let (center, radius) = circle_row(circle);
        assert!(close(center, (35.0, center_y)), "item {item} centre");
        assert!((radius - 5.0).abs() < 1e-12, "item {item} radius");
        assert_eq!(circle.object.type_key, "AcDbCircle");
        assert_eq!(circle.layer, LayerId(0));
        assert_eq!(circle.space, SpaceId::Paper(LayoutId(1)));
        assert_eq!(circle.draw_order, SYMBOL_ORDER);
        let (label, position, height) = text_row(text);
        assert_eq!(label, item.to_string());
        assert!(close(position, (35.0, center_y)));
        assert!((height - 3.0).abs() < 1e-12);
        assert_eq!(text.object.type_key, "AcDbText");
        assert_eq!(text.layer, LayerId(0));
        assert_eq!(text.space, SpaceId::Paper(LayoutId(1)));
        assert_eq!(text.draw_order, SYMBOL_ORDER);
        if let SemanticGeometry::Text { position, .. } = &text.geometry {
            assert!(position.z.abs() < 1e-12);
        }
    }
    assert_eq!(outcome.diagnostics[0].code, "drawing.balloon_stack_created");
    assert_eq!(
        outcome.diagnostics[0].message,
        "BALLOONSTACK: wrote 3 stacked balloons for items 1, 2, 3 from (35 , 200) going UP \
         with 2 mm gaps; associative BOM links and a symbol library are NOT IMPLEMENTED"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before.0 + 1)
    );
    execute_id(&mut app, &mut session, CommandId::Undo);
    assert_eq!(
        symbol_band_count(&app),
        0,
        "one undo removes the whole stack"
    );
    execute_id(&mut app, &mut session, CommandId::Redo);
    assert_eq!(symbol_band_count(&app), 6, "redo restores every row");
}

#[test]
fn tight_size_spaces_each_pair_by_both_radii_plus_the_gap() {
    let (mut app, mut session) = stack_app();
    make_drawing(&mut app, &mut session);
    let outcome = run_stack(
        &mut app,
        &mut session,
        input(
            vec![1, 12, 123],
            BalloonStackDirection::Up,
            2.0,
            BalloonShape::Circle,
            Some(BalloonSize::Tight),
            None,
        ),
    )
    .expect("tight stack");
    let entities = created_entities(&app, &outcome);
    assert_eq!(entities.len(), 6);
    let expected = [
        (200.0, 2.5),
        (200.0 + 2.5 + 3.1 + 2.0, 3.1),
        (200.0 + 2.5 + 3.1 + 2.0 + 3.1 + 4.15 + 2.0, 4.15),
    ];
    for (index, (center_y, radius)) in expected.into_iter().enumerate() {
        let (center, actual) = circle_row(&entities[index * 2]);
        assert!(close(center, (35.0, center_y)), "item {index} centre");
        assert!((actual - radius).abs() < 1e-9, "item {index} radius");
    }
}

#[test]
fn every_direction_moves_along_its_unit_axis() {
    for (direction, expected) in [
        (BalloonStackDirection::Up, (35.0, 212.0)),
        (BalloonStackDirection::Down, (35.0, 188.0)),
        (BalloonStackDirection::Left, (23.0, 200.0)),
        (BalloonStackDirection::Right, (47.0, 200.0)),
    ] {
        let (mut app, mut session) = stack_app();
        make_drawing(&mut app, &mut session);
        let outcome = run_stack(
            &mut app,
            &mut session,
            input(vec![1, 2], direction, 2.0, BalloonShape::Circle, None, None),
        )
        .expect("direction stack");
        let entities = created_entities(&app, &outcome);
        let (first, _) = circle_row(&entities[0]);
        let (second, _) = circle_row(&entities[2]);
        assert!(close(first, (35.0, 200.0)), "{direction:?} first");
        assert!(close(second, expected), "{direction:?} second");
    }
}

#[test]
fn leaders_are_written_per_item_after_each_shape_in_item_order() {
    let (mut app, mut session) = stack_app();
    make_drawing(&mut app, &mut session);
    let outcome = run_stack(
        &mut app,
        &mut session,
        input(
            vec![1, 2, 3],
            BalloonStackDirection::Up,
            2.0,
            BalloonShape::Circle,
            None,
            Some(vec![[50.0, 200.0], [50.0, 212.0], [50.0, 224.0]]),
        ),
    )
    .expect("leader stack");
    assert_eq!(
        outcome.objects.len(),
        15,
        "each item adds three leader rows"
    );
    let entities = created_entities(&app, &outcome);
    for index in 0..3 {
        let center_y = 200.0 + index as f64 * 12.0;
        let base = index * 5;
        let (center, radius) = circle_row(&entities[base]);
        assert!(close(center, (35.0, center_y)));
        assert!((radius - 5.0).abs() < 1e-12);
        let (label, position, _) = text_row(&entities[base + 1]);
        assert_eq!(label, (index + 1).to_string());
        assert!(close(position, (35.0, center_y)));
        let (start, end) = line_points(&entities[base + 2]);
        assert!(close(start, (40.0, center_y)), "rim starts at R=5");
        assert!(close(end, (50.0, center_y)));
        assert_eq!(entities[base + 2].draw_order, LEADER_ORDER);
        for leg in 0..2 {
            let arrow = &entities[base + 3 + leg];
            let (tip, _) = line_points(arrow);
            assert!(close(tip, (50.0, center_y)), "arrow tip sits on target");
            assert_eq!(arrow.draw_order, ARROW_ORDER + leg as i64);
        }
    }
}

#[test]
fn leader_rims_follow_the_shape_and_the_sized_radius() {
    let (mut app, mut session) = stack_app();
    make_drawing(&mut app, &mut session);
    let outcome = run_stack(
        &mut app,
        &mut session,
        input(
            vec![12],
            BalloonStackDirection::Up,
            2.0,
            BalloonShape::Box,
            Some(BalloonSize::Tight),
            Some(vec![[80.0, 200.0]]),
        ),
    )
    .expect("box leader stack");
    let entities = created_entities(&app, &outcome);
    assert_eq!(entities.len(), 8, "4 box edges + text + 3 leader rows");
    let (start, end) = line_points(&entities[5]);
    assert!(close(start, (38.1, 200.0)), "tight box half-width 3.1");
    assert!(close(end, (80.0, 200.0)));

    let (mut app, mut session) = stack_app();
    make_drawing(&mut app, &mut session);
    let outcome = run_stack(
        &mut app,
        &mut session,
        input(
            vec![1],
            BalloonStackDirection::Up,
            2.0,
            BalloonShape::None,
            None,
            Some(vec![[80.0, 200.0]]),
        ),
    )
    .expect("none leader stack");
    let entities = created_entities(&app, &outcome);
    assert_eq!(entities.len(), 4, "text + 3 leader rows");
    let (start, _) = line_points(&entities[1]);
    assert!(
        close(start, (37.05, 200.0)),
        "the borderless text-box rim stays 2.05 mm"
    );
}

#[test]
fn every_shape_matches_the_single_balloon_helper_at_the_stacked_centres() {
    for shape in [
        BalloonShape::Circle,
        BalloonShape::Square,
        BalloonShape::Triangle,
        BalloonShape::Hexagon,
        BalloonShape::Diamond,
        BalloonShape::Flag,
        BalloonShape::Pentagon,
        BalloonShape::FlagTriangle,
        BalloonShape::CircularSplitLine,
        BalloonShape::Box,
        BalloonShape::SquareSplitLine,
        BalloonShape::None,
        BalloonShape::Underline,
        BalloonShape::SquareCircleInspection,
    ] {
        let (mut app, mut session) = stack_app();
        make_drawing(&mut app, &mut session);
        let stack = run_stack(
            &mut app,
            &mut session,
            input(
                vec![1, 12],
                BalloonStackDirection::Up,
                2.0,
                shape,
                Some(BalloonSize::Tight),
                None,
            ),
        )
        .expect("stack shape");
        let stack_entities = strip_ids(created_entities(&app, &stack));

        let (mut first_app, mut first_session) = stack_app();
        make_drawing(&mut first_app, &mut first_session);
        let first = run_balloon(
            &mut first_app,
            &mut first_session,
            1,
            35.0,
            200.0,
            shape,
            Some(BalloonSize::Tight),
        )
        .expect("first single balloon");
        let first_entities = strip_ids(created_entities(&first_app, &first));
        let second_y = 200.0 + 2.5 + 3.1 + 2.0;
        let (mut second_app, mut second_session) = stack_app();
        make_drawing(&mut second_app, &mut second_session);
        let second = run_balloon(
            &mut second_app,
            &mut second_session,
            12,
            35.0,
            second_y,
            shape,
            Some(BalloonSize::Tight),
        )
        .expect("second single balloon");
        let second_entities = strip_ids(created_entities(&second_app, &second));

        let mut expected = first_entities.clone();
        expected.extend(second_entities);
        assert_eq!(
            stack_entities, expected,
            "{shape:?} stack rows match two BALLOON placements"
        );
    }
}
