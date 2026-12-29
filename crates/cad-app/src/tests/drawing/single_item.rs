
#[test]
fn a_single_item_is_a_one_balloon_stack_with_one_undo_step() {
    let (mut app, mut session) = stack_app();
    make_drawing(&mut app, &mut session);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome = run_stack(
        &mut app,
        &mut session,
        input(
            vec![7],
            BalloonStackDirection::Up,
            2.0,
            BalloonShape::Circle,
            None,
            None,
        ),
    )
    .expect("single item stack");
    assert_eq!(outcome.objects.len(), 2);
    assert_eq!(
        outcome.diagnostics[0].message,
        "BALLOONSTACK: wrote 1 stacked balloon for items 7 from (35 , 200) going UP \
         with 2 mm gaps; associative BOM links and a symbol library are NOT IMPLEMENTED"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before.0 + 1)
    );
    execute_id(&mut app, &mut session, CommandId::Undo);
    assert_eq!(symbol_band_count(&app), 0);
}

#[test]
fn invalid_inputs_refuse_with_zero_writes_and_no_revision_bump() {
    let (mut app, mut session) = stack_app();
    make_drawing(&mut app, &mut session);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let cases: Vec<(BalloonStackInput, &str)> = vec![
        (
            input(
                vec![],
                BalloonStackDirection::Up,
                2.0,
                BalloonShape::Circle,
                None,
                None,
            ),
            "drawing.balloonstack_argument",
        ),
        (
            input(
                vec![0],
                BalloonStackDirection::Up,
                2.0,
                BalloonShape::Circle,
                None,
                None,
            ),
            "drawing.balloon_item",
        ),
        (
            input(
                vec![1; 65],
                BalloonStackDirection::Up,
                2.0,
                BalloonShape::Circle,
                None,
                None,
            ),
            "drawing.balloonstack_argument",
        ),
        (
            input(
                vec![1],
                BalloonStackDirection::Up,
                -0.1,
                BalloonShape::Circle,
                None,
                None,
            ),
            "drawing.balloonstack_spacing",
        ),
        (
            input(
                vec![1],
                BalloonStackDirection::Up,
                1000.1,
                BalloonShape::Circle,
                None,
                None,
            ),
            "drawing.balloonstack_spacing",
        ),
        (
            input(
                vec![1],
                BalloonStackDirection::Up,
                f64::NAN,
                BalloonShape::Circle,
                None,
                None,
            ),
            "drawing.balloonstack_spacing",
        ),
        (
            input(
                vec![1],
                BalloonStackDirection::Up,
                f64::INFINITY,
                BalloonShape::Circle,
                None,
                None,
            ),
            "drawing.balloonstack_spacing",
        ),
        (
            input(
                vec![1],
                BalloonStackDirection::Up,
                2.0,
                BalloonShape::Circle,
                Some(BalloonSize::Fixed(0.0)),
                None,
            ),
            "drawing.balloon_size",
        ),
        (
            input(
                vec![1],
                BalloonStackDirection::Up,
                2.0,
                BalloonShape::Circle,
                Some(BalloonSize::Fixed(1000.1)),
                None,
            ),
            "drawing.balloon_size",
        ),
        (
            input(
                vec![1],
                BalloonStackDirection::Up,
                2.0,
                BalloonShape::Circle,
                Some(BalloonSize::Fixed(f64::NAN)),
                None,
            ),
            "drawing.balloon_size",
        ),
        (
            input(
                vec![1, 2],
                BalloonStackDirection::Up,
                2.0,
                BalloonShape::Circle,
                None,
                Some(vec![[1.0, 2.0]]),
            ),
            "drawing.balloonstack_argument",
        ),
        (
            input(
                vec![1],
                BalloonStackDirection::Up,
                2.0,
                BalloonShape::Circle,
                None,
                Some(vec![[1.0, f64::NAN]]),
            ),
            "drawing.balloonstack_argument",
        ),
        (
            BalloonStackInput {
                x: f64::NAN,
                ..input(
                    vec![1],
                    BalloonStackDirection::Up,
                    2.0,
                    BalloonShape::Circle,
                    None,
                    None,
                )
            },
            "drawing.symbol_position",
        ),
        (
            BalloonStackInput {
                y: f64::INFINITY,
                ..input(
                    vec![1],
                    BalloonStackDirection::Up,
                    2.0,
                    BalloonShape::Circle,
                    None,
                    None,
                )
            },
            "drawing.symbol_position",
        ),
        (
            input(
                vec![1],
                BalloonStackDirection::Up,
                2.0,
                BalloonShape::Circle,
                None,
                Some(vec![[35.0, 200.0]]),
            ),
            "drawing.symbol_position",
        ),
        (
            input(
                vec![1],
                BalloonStackDirection::Up,
                2.0,
                BalloonShape::Circle,
                None,
                Some(vec![[40.0000000001, 200.0]]),
            ),
            "drawing.symbol_position",
        ),
        (
            input(
                vec![1, 2],
                BalloonStackDirection::Up,
                2.0,
                BalloonShape::Circle,
                None,
                Some(vec![[50.0, 200.0], [35.0, 212.0]]),
            ),
            "drawing.symbol_position",
        ),
    ];
    for (payload, code) in cases {
        let error = run_stack(&mut app, &mut session, payload).expect_err("invalid stack");
        assert!(
            format!("{error}").contains(code),
            "expected {code}: {error}"
        );
        assert_eq!(
            app.workspace.documents[&DocumentId(1)].drawing.revision(),
            before
        );
        assert_eq!(symbol_band_count(&app), 0);
    }

    let error = app
        .execute(
            &mut session,
            Command {
                schema_version: 1,
                id: CommandId::BalloonStack,
                document: DocumentId(1),
                viewport: ViewportId(1),
                payload: CommandPayload::None,
            },
        )
        .expect_err("wrong payload");
    assert!(format!("{error}").contains("drawing.balloonstack_payload"));
    assert_eq!(symbol_band_count(&app), 0);
}

#[test]
fn no_sheet_and_missing_layer_zero_refuse_before_writing() {
    let (mut app, mut session) = stack_app();
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let error = run_stack(
        &mut app,
        &mut session,
        input(
            vec![1],
            BalloonStackDirection::Up,
            2.0,
            BalloonShape::Circle,
            None,
            None,
        ),
    )
    .expect_err("model space has no paper sheet");
    assert!(format!("{error}").contains("drawing.no_sheet"));
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        before
    );

    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layout(Layout {
        id: LayoutId(1),
        name: "Sheet1".into(),
        viewports: Vec::new(),
    })
    .unwrap();
    let (mut app, mut session, _) = app_from_builder(b);
    session.active_space = SpaceId::Paper(LayoutId(1));
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let error = run_stack(
        &mut app,
        &mut session,
        input(
            vec![1],
            BalloonStackDirection::Up,
            2.0,
            BalloonShape::Circle,
            None,
            None,
        ),
    )
    .expect_err("layer 0 is missing");
    assert!(format!("{error}").contains("drawing.missing_layer"));
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        before
    );
}
