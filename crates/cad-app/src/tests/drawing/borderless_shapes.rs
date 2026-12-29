
#[test]
fn borderless_shapes_keep_their_geometry_and_leader_rim_with_size() {
    for shape in [crate::BalloonShape::None, crate::BalloonShape::Underline] {
        let (mut app_none, mut session_none) = balloon_app();
        make_drawing(&mut app_none, &mut session_none);
        let legacy = run_balloon(
            &mut app_none,
            &mut session_none,
            1,
            35.0,
            200.0,
            Some([80.0, 200.0]),
            shape,
            None,
        )
        .expect("borderless leader");
        let legacy_entities = created_entities(&app_none, &legacy);

        let (mut app_size, mut session_size) = balloon_app();
        make_drawing(&mut app_size, &mut session_size);
        let sized = run_balloon(
            &mut app_size,
            &mut session_size,
            1,
            35.0,
            200.0,
            Some([80.0, 200.0]),
            shape,
            Some(BalloonSize::Fixed(50.0)),
        )
        .expect("borderless sized leader");
        let sized_entities = created_entities(&app_size, &sized);
        assert_eq!(
            legacy_entities, sized_entities,
            "SIZE has no geometry effect on {shape:?}"
        );
        assert_eq!(legacy.diagnostics[0].message, sized.diagnostics[0].message);
        let leader_index = match shape {
            crate::BalloonShape::None => 1,
            crate::BalloonShape::Underline => 2,
            _ => unreachable!(),
        };
        let (start, _) = line_points(&sized_entities[leader_index]);
        assert!(
            close(start, (37.05, 200.0)),
            "the text-box rim half-width stays 2.05 mm"
        );
    }
}

#[test]
fn invalid_size_refuses_before_writing() {
    let (mut app, mut session) = balloon_app();
    make_drawing(&mut app, &mut session);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    for size in [
        BalloonSize::Fixed(0.0),
        BalloonSize::Fixed(-1.0),
        BalloonSize::Fixed(1000.0001),
        BalloonSize::Fixed(f64::NAN),
        BalloonSize::Fixed(f64::INFINITY),
        BalloonSize::Fixed(f64::NEG_INFINITY),
    ] {
        let error = run_balloon(
            &mut app,
            &mut session,
            7,
            35.0,
            200.0,
            None,
            crate::BalloonShape::Circle,
            Some(size),
        )
        .expect_err("invalid size");
        assert!(
            format!("{error}").contains("drawing.balloon_size"),
            "{size:?}: {error}"
        );
    }
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        before
    );
    assert_eq!(symbol_band_count(&app), 0);

    let error = run_balloon(
        &mut app,
        &mut session,
        0,
        35.0,
        200.0,
        None,
        crate::BalloonShape::Circle,
        Some(BalloonSize::Tight),
    )
    .expect_err("zero item");
    assert!(format!("{error}").contains("drawing.balloon_item"));
    assert_eq!(symbol_band_count(&app), 0);
}

#[test]
fn size_can_be_mixed_with_every_shape_and_undo_removes_the_placement() {
    for shape in [
        crate::BalloonShape::Circle,
        crate::BalloonShape::Square,
        crate::BalloonShape::Triangle,
        crate::BalloonShape::Hexagon,
        crate::BalloonShape::Diamond,
        crate::BalloonShape::Flag,
        crate::BalloonShape::Pentagon,
        crate::BalloonShape::FlagTriangle,
        crate::BalloonShape::CircularSplitLine,
        crate::BalloonShape::Box,
        crate::BalloonShape::SquareSplitLine,
        crate::BalloonShape::None,
        crate::BalloonShape::Underline,
        crate::BalloonShape::SquareCircleInspection,
    ] {
        let (mut app, mut session) = balloon_app();
        make_drawing(&mut app, &mut session);
        let outcome = run_balloon(
            &mut app,
            &mut session,
            9,
            35.0,
            200.0,
            Some([80.0, 220.0]),
            shape,
            Some(BalloonSize::Fixed(14.0)),
        )
        .expect("sized shape");
        assert!(!outcome.objects.is_empty(), "{shape:?} writes rows");
        assert_eq!(outcome.diagnostics[0].code, "drawing.balloon_created");
        assert!(symbol_band_count(&app) > 0);
        undo(&mut app, &mut session);
        assert_eq!(symbol_band_count(&app), 0, "one undo removes {shape:?}");
    }
}

fn undo(app: &mut Application, session: &mut SessionState) {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::Undo,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::None,
        },
    )
    .expect("undo");
}
