
#[test]
fn polygon_leaders_start_at_the_exact_outline_rim() {
    let (mut app, mut session) = balloon_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let half = 5.0 / 2.0_f64.sqrt();
    let cases = [
        (
            crate::BalloonShape::Square,
            [80.0, 220.0],
            (35.0 + half, 200.0 + half * 20.0 / 45.0),
            8,
        ),
        (
            crate::BalloonShape::Square,
            [65.0, 230.0],
            (35.0 + half, 200.0 + half),
            8,
        ),
        (
            crate::BalloonShape::Triangle,
            [35.0, 260.0],
            (35.0, 205.0),
            7,
        ),
        (
            crate::BalloonShape::Triangle,
            [80.0, 200.0],
            (35.0 + 5.0 / 3.0_f64.sqrt(), 200.0),
            7,
        ),
        (
            crate::BalloonShape::Hexagon,
            [35.0, 260.0],
            (35.0, 200.0 + 2.5 * 3.0_f64.sqrt()),
            10,
        ),
        (
            crate::BalloonShape::Hexagon,
            [80.0, 200.0],
            (40.0, 200.0),
            10,
        ),
        (
            crate::BalloonShape::Pentagon,
            [35.0, 260.0],
            (35.0, 205.0),
            9,
        ),
        (
            crate::BalloonShape::Pentagon,
            [
                35.0 + 10.0 * 162.0_f64.to_radians().cos(),
                200.0 + 10.0 * 162.0_f64.to_radians().sin(),
            ],
            (
                35.0 + 5.0 * 162.0_f64.to_radians().cos(),
                200.0 + 5.0 * 162.0_f64.to_radians().sin(),
            ),
            9,
        ),
        (
            crate::BalloonShape::Pentagon,
            [80.0, 200.0],
            (
                35.0 + 5.0 * (std::f64::consts::PI / 5.0).cos()
                    / (std::f64::consts::PI / 10.0).cos(),
                200.0,
            ),
            9,
        ),
    ];
    for (shape, target, rim, expected_rows) in cases {
        let outcome = run_shape(&mut app, &mut session, 7, 35.0, 200.0, Some(target), shape)
            .expect("leader balloon");
        assert_eq!(
            outcome.objects.len(),
            expected_rows,
            "{shape:?}: outline rows, text, leader LINE and two arrow legs"
        );
        let entities = created_entities(&app, &outcome);
        let count = entities.len();
        assert_eq!(entities[count - 3].draw_order, LEADER_ORDER);
        assert_eq!(entities[count - 2].draw_order, ARROW_ORDER);
        assert_eq!(entities[count - 1].draw_order, ARROW_ORDER + 1);
        let (start, end) = line_points(&entities[count - 3]);
        assert!(
            close(start, rim),
            "{shape:?} leader starts on the outline: expected {rim:?}, got {start:?}"
        );
        assert!(close(end, (target[0], target[1])));
        let message = &outcome.diagnostics[0].message;
        assert!(
            message.contains(&format!("mm paper {} outline", shape.as_token())),
            "{message}"
        );
        assert!(
            message.contains("with a leader line and V arrow to"),
            "{message}"
        );
        execute(&mut app, &mut session, CommandId::Undo);
    }
    assert_eq!(symbol_band_count(&app), 0);
}

#[test]
fn diamond_and_flag_leaders_start_at_the_exact_outline_rim() {
    let (mut app, mut session) = balloon_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let cases = [
        (
            crate::BalloonShape::Diamond,
            [80.0, 200.0],
            (40.0, 200.0),
            8,
        ),
        (
            crate::BalloonShape::Diamond,
            [35.0, 260.0],
            (35.0, 205.0),
            8,
        ),
        (
            crate::BalloonShape::Diamond,
            [80.0, 220.0],
            (35.0 + 45.0 / 13.0, 200.0 + 20.0 / 13.0),
            8,
        ),
        (crate::BalloonShape::Flag, [80.0, 200.0], (37.75, 200.0), 9),
        (crate::BalloonShape::Flag, [35.0, 260.0], (35.0, 205.0), 9),
        (crate::BalloonShape::Flag, [0.0, 200.0], (30.0, 200.0), 9),
        (crate::BalloonShape::Flag, [35.0, 140.0], (35.0, 195.0), 9),
        (
            crate::BalloonShape::Flag,
            [75.0, 220.0],
            (35.0 + 110.0 / 31.0, 200.0 + 55.0 / 31.0),
            9,
        ),
        (crate::BalloonShape::Flag, [55.0, 240.0], (37.5, 205.0), 9),
    ];
    for (shape, target, rim, expected_rows) in cases {
        let outcome = run_shape(&mut app, &mut session, 7, 35.0, 200.0, Some(target), shape)
            .expect("leader balloon");
        assert_eq!(
            outcome.objects.len(),
            expected_rows,
            "{shape:?}: outline rows, text, leader LINE and two arrow legs"
        );
        let entities = created_entities(&app, &outcome);
        let count = entities.len();
        assert_eq!(entities[count - 3].draw_order, LEADER_ORDER);
        assert_eq!(entities[count - 2].draw_order, ARROW_ORDER);
        assert_eq!(entities[count - 1].draw_order, ARROW_ORDER + 1);
        let (start, end) = line_points(&entities[count - 3]);
        assert!(
            close(start, rim),
            "{shape:?} leader starts on the outline: expected {rim:?}, got {start:?}"
        );
        assert!(close(end, (target[0], target[1])));
        let message = &outcome.diagnostics[0].message;
        assert!(
            message.contains(&format!("mm paper {} outline", shape.as_token())),
            "{message}"
        );
        assert!(
            message.contains("with a leader line and V arrow to"),
            "{message}"
        );
        execute(&mut app, &mut session, CommandId::Undo);
    }
    assert_eq!(symbol_band_count(&app), 0);
}

#[test]
fn flag_triangle_leaders_start_at_the_exact_outline_rim() {
    let (mut app, mut session) = balloon_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let cases = [
        (
            crate::BalloonShape::FlagTriangle,
            [80.0, 200.0],
            (40.0, 200.0),
            7,
        ),
        (
            crate::BalloonShape::FlagTriangle,
            [0.0, 200.0],
            (30.0, 200.0),
            7,
        ),
        (
            crate::BalloonShape::FlagTriangle,
            [35.0, 260.0],
            (35.0, 202.5),
            7,
        ),
        (
            crate::BalloonShape::FlagTriangle,
            [35.0, 140.0],
            (35.0, 197.5),
            7,
        ),
        (
            crate::BalloonShape::FlagTriangle,
            [75.0, 220.0],
            (37.5, 201.25),
            7,
        ),
        (
            crate::BalloonShape::FlagTriangle,
            [55.0, 220.0],
            (35.0 + 5.0 / 3.0, 200.0 + 5.0 / 3.0),
            7,
        ),
        (
            crate::BalloonShape::FlagTriangle,
            [55.0, 240.0],
            (36.0, 202.0),
            7,
        ),
        (
            crate::BalloonShape::FlagTriangle,
            [75.0, 180.0],
            (37.5, 198.75),
            7,
        ),
        (
            crate::BalloonShape::FlagTriangle,
            [15.0, 180.0],
            (30.0, 195.0),
            7,
        ),
    ];
    for (shape, target, rim, expected_rows) in cases {
        let outcome = run_shape(&mut app, &mut session, 7, 35.0, 200.0, Some(target), shape)
            .expect("leader balloon");
        assert_eq!(
            outcome.objects.len(),
            expected_rows,
            "{shape:?}: three outline rows, text, leader LINE and two arrow legs"
        );
        let entities = created_entities(&app, &outcome);
        let count = entities.len();
        assert_eq!(entities[count - 3].draw_order, LEADER_ORDER);
        assert_eq!(entities[count - 2].draw_order, ARROW_ORDER);
        assert_eq!(entities[count - 1].draw_order, ARROW_ORDER + 1);
        let (start, end) = line_points(&entities[count - 3]);
        assert!(
            close(start, rim),
            "{shape:?} leader starts on the outline: expected {rim:?}, got {start:?}"
        );
        assert!(close(end, (target[0], target[1])));
        let message = &outcome.diagnostics[0].message;
        assert!(
            message.contains(&format!("mm paper {} outline", shape.as_token())),
            "{message}"
        );
        assert!(
            message.contains("with a leader line and V arrow to"),
            "{message}"
        );
        execute(&mut app, &mut session, CommandId::Undo);
    }
    assert_eq!(symbol_band_count(&app), 0);
}

#[test]
fn circular_split_line_leaders_start_on_the_circle_rim() {
    let (mut app, mut session) = balloon_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let cases = [
        ([80.0, 200.0], "(80 , 200)"),
        ([35.0, 260.0], "(35 , 260)"),
        ([80.0, 220.0], "(80 , 220)"),
        ([0.0, 200.0], "(0 , 200)"),
    ];
    for (target, target_text) in cases {
        let outcome = run_shape(
            &mut app,
            &mut session,
            7,
            35.0,
            200.0,
            Some(target),
            crate::BalloonShape::CircularSplitLine,
        )
        .expect("leader balloon");
        assert_eq!(
            outcome.objects.len(),
            6,
            "circle, diameter, text, leader LINE and two arrow legs"
        );
        let entities = created_entities(&app, &outcome);
        assert_eq!(entities[0].object.type_key, "AcDbCircle");
        assert_eq!(entities[1].object.type_key, "AcDbLine");
        assert_eq!(entities[2].object.type_key, "AcDbText");
        assert_eq!(entities[3].draw_order, LEADER_ORDER);
        assert_eq!(entities[4].draw_order, ARROW_ORDER);
        assert_eq!(entities[5].draw_order, ARROW_ORDER + 1);
        let (start, end) = line_points(&entities[3]);
        let distance = (target[0] - 35.0).hypot(target[1] - 200.0);
        let rim = (
            35.0 + 5.0 * (target[0] - 35.0) / distance,
            200.0 + 5.0 * (target[1] - 200.0) / distance,
        );
        assert!(
            close(start, rim),
            "leader starts on the circle rim: expected {rim:?}, got {start:?}"
        );
        assert!(close(end, (target[0], target[1])));
        assert_eq!(
            outcome.diagnostics[0].message,
            format!(
                "BALLOON: wrote item 7 as a 5 mm paper circular_split_line outline at \
                 (35 , 200) with a leader line and V arrow to {target_text}; associative \
                 BOM links and a symbol library are NOT IMPLEMENTED"
            )
        );
        execute(&mut app, &mut session, CommandId::Undo);
    }
    assert_eq!(symbol_band_count(&app), 0);
}

#[test]
fn polygon_leader_targets_on_the_centre_or_rim_are_refused_without_writing() {
    let (mut app, mut session) = balloon_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let half = 5.0 / 2.0_f64.sqrt();
    for (shape, target, detail) in [
        (crate::BalloonShape::Square, [35.0, 200.0], "centre"),
        (crate::BalloonShape::Triangle, [35.0, 200.0], "centre"),
        (crate::BalloonShape::Hexagon, [35.0, 200.0], "centre"),
        (crate::BalloonShape::Diamond, [35.0, 200.0], "centre"),
        (crate::BalloonShape::Flag, [35.0, 200.0], "centre"),
        (crate::BalloonShape::Pentagon, [35.0, 200.0], "centre"),
        (crate::BalloonShape::FlagTriangle, [35.0, 200.0], "centre"),
        (
            crate::BalloonShape::CircularSplitLine,
            [35.0, 200.0],
            "centre",
        ),
        (crate::BalloonShape::Box, [35.0, 200.0], "centre"),
        (crate::BalloonShape::Square, [35.0 + half, 200.0], "rim"),
        (crate::BalloonShape::Triangle, [35.0, 205.0], "rim"),
        (crate::BalloonShape::Hexagon, [40.0, 200.0], "rim"),
        (crate::BalloonShape::Diamond, [40.0, 200.0], "rim"),
        (crate::BalloonShape::Diamond, [35.0, 205.0], "rim"),
        (crate::BalloonShape::Flag, [30.0, 200.0], "rim"),
        (crate::BalloonShape::Flag, [37.75, 200.0], "rim"),
        (crate::BalloonShape::Flag, [35.0, 205.0], "rim"),
        (crate::BalloonShape::Pentagon, [35.0, 205.0], "rim"),
        (crate::BalloonShape::FlagTriangle, [40.0, 200.0], "rim"),
        (crate::BalloonShape::FlagTriangle, [30.0, 200.0], "rim"),
        (crate::BalloonShape::FlagTriangle, [35.0, 202.5], "rim"),
        (crate::BalloonShape::CircularSplitLine, [40.0, 200.0], "rim"),
        (crate::BalloonShape::CircularSplitLine, [35.0, 205.0], "rim"),
        (crate::BalloonShape::Box, [40.0, 200.0], "rim"),
        (crate::BalloonShape::Box, [35.0, 202.5], "rim"),
        (crate::BalloonShape::Box, [30.0, 197.5], "rim"),
    ] {
        let error = run_shape(&mut app, &mut session, 7, 35.0, 200.0, Some(target), shape)
            .expect_err("refused leader");
        let text = format!("{error}");
        assert!(text.contains("drawing.symbol_position"), "{text}");
        assert!(text.contains(detail), "{shape:?} {target:?}: {text}");
    }
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        before
    );
    assert_eq!(symbol_band_count(&app), 0);
}

#[test]
fn polygon_balloons_keep_the_existing_sheet_item_and_layer_gates() {
    let (mut app, mut session) = balloon_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let shape = crate::BalloonShape::Hexagon;
    for (item, x, y, code) in [
        (0, 35.0, 200.0, "drawing.balloon_item"),
        (7, f64::NAN, 200.0, "drawing.symbol_position"),
        (7, 35.0, f64::INFINITY, "drawing.symbol_position"),
    ] {
        let error = run_shape(&mut app, &mut session, item, x, y, None, shape)
            .expect_err("refused operand");
        assert!(format!("{error}").contains(code), "{error}");
    }
    session.active_space = SpaceId::Model;
    let error =
        run_shape(&mut app, &mut session, 7, 35.0, 200.0, None, shape).expect_err("model space");
    assert!(format!("{error}").contains("drawing.no_sheet"), "{error}");
    session.active_space = SpaceId::Paper(LayoutId(1));
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        before
    );
    assert_eq!(symbol_band_count(&app), 0);

    let (mut app, mut session) = sheet_without_layer_zero();
    let error =
        run_shape(&mut app, &mut session, 7, 35.0, 200.0, None, shape).expect_err("no layer 0");
    assert!(
        format!("{error}").contains("drawing.missing_layer"),
        "{error}"
    );
}
