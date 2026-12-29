
#[test]
fn circle_shape_keeps_the_default_circle_geometry_and_message() {
    let (mut app, mut session) = balloon_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let outcome = run_shape(
        &mut app,
        &mut session,
        7,
        35.0,
        200.0,
        Some([80.0, 220.0]),
        crate::BalloonShape::Circle,
    )
    .expect("circle balloon");
    assert_eq!(outcome.objects.len(), 5);
    let entities = created_entities(&app, &outcome);
    assert_eq!(entities[0].object.type_key, "AcDbCircle");
    assert_eq!(entities[1].object.type_key, "AcDbText");
    assert_eq!(
        outcome.diagnostics[0].message,
        "BALLOON: wrote item 7 as a 5 mm paper circle at (35 , 200) with a leader line \
         and V arrow to (80 , 220); associative BOM links and a symbol library are NOT \
         IMPLEMENTED"
    );
    assert_eq!(
        crate::BalloonShape::from_token("square"),
        Some(crate::BalloonShape::Square)
    );
    assert_eq!(
        crate::BalloonShape::from_token("HEXAGON"),
        Some(crate::BalloonShape::Hexagon)
    );
    assert_eq!(
        crate::BalloonShape::from_token("pentagon"),
        Some(crate::BalloonShape::Pentagon)
    );
    assert_eq!(
        crate::BalloonShape::from_token("PENTAGON"),
        Some(crate::BalloonShape::Pentagon)
    );
    assert_eq!(crate::BalloonShape::default(), crate::BalloonShape::Circle);
    assert_eq!(crate::BalloonShape::Triangle.as_token(), "triangle");
    assert_eq!(
        crate::BalloonShape::from_token("diamond"),
        Some(crate::BalloonShape::Diamond)
    );
    assert_eq!(
        crate::BalloonShape::from_token("FLAG"),
        Some(crate::BalloonShape::Flag)
    );
    assert_eq!(crate::BalloonShape::Diamond.as_token(), "diamond");
    assert_eq!(crate::BalloonShape::Flag.as_token(), "flag");
    assert_eq!(crate::BalloonShape::Pentagon.as_token(), "pentagon");
    assert_eq!(
        crate::BalloonShape::from_token("FLAG_TRIANGLE"),
        Some(crate::BalloonShape::FlagTriangle)
    );
    assert_eq!(
        crate::BalloonShape::from_token("flag_triangle"),
        Some(crate::BalloonShape::FlagTriangle)
    );
    assert_eq!(
        crate::BalloonShape::FlagTriangle.as_token(),
        "flag_triangle"
    );
    assert_eq!(
        crate::BalloonShape::from_token("CIRCULAR_SPLIT_LINE"),
        Some(crate::BalloonShape::CircularSplitLine)
    );
    assert_eq!(
        crate::BalloonShape::from_token("circular_split_line"),
        Some(crate::BalloonShape::CircularSplitLine)
    );
    assert_eq!(
        crate::BalloonShape::from_token("CiRcUlAr_SpLiT_LiNe"),
        Some(crate::BalloonShape::CircularSplitLine)
    );
    assert_eq!(
        crate::BalloonShape::CircularSplitLine.as_token(),
        "circular_split_line"
    );
    assert_eq!(
        crate::BalloonShape::from_token("BOX"),
        Some(crate::BalloonShape::Box)
    );
    assert_eq!(
        crate::BalloonShape::from_token("box"),
        Some(crate::BalloonShape::Box)
    );
    assert_eq!(
        crate::BalloonShape::from_token("BoX"),
        Some(crate::BalloonShape::Box)
    );
    assert_eq!(crate::BalloonShape::Box.as_token(), "box");
    assert_eq!(crate::BalloonShape::from_token("BOXS"), None);
    assert_eq!(crate::BalloonShape::from_token("BOXES"), None);
}
