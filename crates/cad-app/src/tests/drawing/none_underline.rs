
#[test]
fn none_and_underline_tokens_round_trip_and_default_stays_circle() {
    assert_eq!(
        crate::BalloonShape::from_token("NONE"),
        Some(crate::BalloonShape::None)
    );
    assert_eq!(
        crate::BalloonShape::from_token("none"),
        Some(crate::BalloonShape::None)
    );
    assert_eq!(
        crate::BalloonShape::from_token("NoNe"),
        Some(crate::BalloonShape::None)
    );
    assert_eq!(crate::BalloonShape::None.as_token(), "none");
    assert_eq!(crate::BalloonShape::from_token("NONES"), None);
    assert_eq!(crate::BalloonShape::from_token("NONE_"), None);
    assert_eq!(crate::BalloonShape::from_token("NO_NE"), None);
    assert_eq!(
        crate::BalloonShape::from_token("UNDERLINE"),
        Some(crate::BalloonShape::Underline)
    );
    assert_eq!(
        crate::BalloonShape::from_token("underline"),
        Some(crate::BalloonShape::Underline)
    );
    assert_eq!(
        crate::BalloonShape::from_token("UnDeRlInE"),
        Some(crate::BalloonShape::Underline)
    );
    assert_eq!(crate::BalloonShape::Underline.as_token(), "underline");
    assert_eq!(crate::BalloonShape::from_token("UNDERLINES"), None);
    assert_eq!(crate::BalloonShape::from_token("UNDERLINED"), None);
    assert_eq!(crate::BalloonShape::from_token("UNDER_LINE"), None);
    assert_eq!(crate::BalloonShape::default(), crate::BalloonShape::Circle);
}

#[test]
fn none_and_underline_leaders_on_the_centre_or_rim_are_refused_without_writing() {
    let (mut app, mut session) = balloon_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let (half_w, half_h) = half_extents(7);
    let cases = [
        ([35.0, 200.0], "centre"),
        ([35.0 + half_w, 200.0], "rim"),
        ([35.0 - half_w, 200.0], "rim"),
        ([35.0, 200.0 + half_h], "rim"),
        ([35.0, 200.0 - half_h], "rim"),
        ([35.0 + half_w, 200.0 + half_h], "rim"),
    ];
    for shape in [crate::BalloonShape::None, crate::BalloonShape::Underline] {
        for (target, detail) in cases {
            let error = run_shape(&mut app, &mut session, 7, 35.0, 200.0, Some(target), shape)
                .expect_err("refused leader");
            let text = format!("{error}");
            assert!(text.contains("drawing.symbol_position"), "{text}");
            assert!(text.contains(detail), "{shape:?} {target:?}: {text}");
        }
    }
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        before
    );
    assert_eq!(symbol_band_count(&app), 0);
}

#[test]
fn none_and_underline_keep_the_sheet_item_and_layer_gates() {
    let (mut app, mut session) = balloon_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    for shape in [crate::BalloonShape::None, crate::BalloonShape::Underline] {
        for (item, x, y, code) in [
            (0, 35.0, 200.0, "drawing.balloon_item"),
            (7, f64::NAN, 200.0, "drawing.symbol_position"),
            (7, 35.0, f64::INFINITY, "drawing.symbol_position"),
        ] {
            let error = run_shape(&mut app, &mut session, item, x, y, None, shape)
                .expect_err("refused operand");
            assert!(format!("{error}").contains(code), "{shape:?} {error}");
        }
        let error = run_shape(
            &mut app,
            &mut session,
            7,
            35.0,
            200.0,
            Some([f64::NAN, 220.0]),
            shape,
        )
        .expect_err("refused leader");
        assert!(format!("{error}").contains("drawing.symbol_position"));
        session.active_space = SpaceId::Model;
        let error = run_shape(&mut app, &mut session, 7, 35.0, 200.0, None, shape)
            .expect_err("model space");
        assert!(format!("{error}").contains("drawing.no_sheet"), "{error}");
        session.active_space = SpaceId::Paper(LayoutId(1));
    }
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        before
    );
    assert_eq!(symbol_band_count(&app), 0);

    let (mut app, mut session) = sheet_without_layer_zero();
    for shape in [crate::BalloonShape::None, crate::BalloonShape::Underline] {
        let error =
            run_shape(&mut app, &mut session, 7, 35.0, 200.0, None, shape).expect_err("no layer 0");
        assert!(
            format!("{error}").contains("drawing.missing_layer"),
            "{error}"
        );
    }
}
