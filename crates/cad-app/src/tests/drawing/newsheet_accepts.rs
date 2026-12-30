
#[test]
fn newsheet_accepts_a_sheet_format_and_bare_newsheet_stays_a4() {
    let (mut app, mut session, _) = app_from_builder(base_builder());
    run(
        &mut app,
        &mut session,
        CommandId::MakeDrawing,
        CommandPayload::None,
    )
    .expect("first sheet");
    run(
        &mut app,
        &mut session,
        CommandId::NewSheet,
        CommandPayload::SheetFormat(crate::SheetFormat::A2),
    )
    .expect("A2 sheet");
    let sheets = layouts(&app);
    assert_eq!(sheets.len(), 2);
    assert_eq!(sheets[0].1, "Sheet1");
    assert_eq!(sheets[1].1, "Sheet2");
    assert_eq!(sheets[1].2, 1, "one model viewport");
    assert!(matches!(
        session.active_space,
        SpaceId::Paper(id) if id == sheets[1].0
    ));
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let sheet2 = sheets[1].0;
    let segments: Vec<((f64, f64), (f64, f64))> = drawing
        .entities()
        .filter(|entity| entity.space == SpaceId::Paper(sheet2))
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Line { start, end } => Some(((start.x, start.y), (end.x, end.y))),
            _ => None,
        })
        .collect();
    // A2 is 594 x 420: outer border 10..584 by 10..410; the view frame grows
    // with the sheet to (30,60)-(574,400). Title block left = 594 - 130 = 464.
    for (a, b) in [
        ((10.0, 10.0), (584.0, 10.0)),
        ((584.0, 10.0), (584.0, 410.0)),
        ((584.0, 410.0), (10.0, 410.0)),
        ((10.0, 410.0), (10.0, 10.0)),
        ((30.0, 60.0), (574.0, 60.0)),
        ((574.0, 60.0), (574.0, 400.0)),
        ((574.0, 400.0), (30.0, 400.0)),
        ((30.0, 400.0), (30.0, 60.0)),
        ((464.0, 10.0), (584.0, 10.0)),
        ((584.0, 10.0), (584.0, 48.0)),
        ((584.0, 48.0), (464.0, 48.0)),
        ((464.0, 48.0), (464.0, 10.0)),
        ((464.0, 29.0), (584.0, 29.0)),
        ((527.0, 10.0), (527.0, 48.0)),
    ] {
        assert!(segments.contains(&(a, b)), "missing A2 line {a:?}->{b:?}");
    }
    let texts: Vec<(f64, f64, String)> = drawing
        .entities()
        .filter(|entity| entity.space == SpaceId::Paper(sheet2))
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { position, text, .. } => {
                Some((position.x, position.y, text.clone()))
            }
            _ => None,
        })
        .collect();
    assert_eq!(texts.len(), 8);
    assert_eq!(texts[0], (467.0, 33.0, "YACR DRAWING".to_string()));
    assert_eq!(texts[1], (530.0, 33.0, "SHEET 2/2".to_string()));
    assert_eq!((texts[2].0, texts[2].1), (467.0, 15.0));
    assert!(texts[2].2.starts_with("SCALE 1:"), "{}", texts[2].2);
    assert_eq!(texts[3], (530.0, 15.0, "PROJECT".to_string()));
    assert_eq!(texts[4], (530.0, 24.0, "AUTHOR".to_string()));
    assert_eq!(texts[5], (467.0, 42.0, "PROJECT NO.".to_string()));
    assert_eq!(texts[6], (467.0, 24.0, "CLIENT".to_string()));
    assert_eq!(texts[7], (530.0, 42.0, "ISSUE DATE".to_string()));
    let paper_entities = drawing
        .entities()
        .filter(|entity| entity.space == SpaceId::Paper(sheet2))
        .count();
    assert_eq!(paper_entities, 22, "frame + title block + eight TEXT rows");
    let clip = &drawing.layout(sheet2).expect("A2 sheet").viewports[0].clip;
    assert_eq!((clip[0].x, clip[0].y), (30.0, 60.0));
    assert_eq!((clip[2].x, clip[2].y), (574.0, 400.0));

    // A bare NEWSHEET keeps the historical A4 sheet.
    run(
        &mut app,
        &mut session,
        CommandId::NewSheet,
        CommandPayload::None,
    )
    .expect("third sheet");
    let sheets = layouts(&app);
    assert_eq!(sheets.len(), 3);
    assert_eq!(sheets[2].1, "Sheet3");
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let sheet3 = sheets[2].0;
    let a4_segments: Vec<((f64, f64), (f64, f64))> = drawing
        .entities()
        .filter(|entity| entity.space == SpaceId::Paper(sheet3))
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Line { start, end } => Some(((start.x, start.y), (end.x, end.y))),
            _ => None,
        })
        .collect();
    for (a, b) in [
        ((10.0, 10.0), (287.0, 10.0)),
        ((287.0, 10.0), (287.0, 200.0)),
        ((287.0, 200.0), (10.0, 200.0)),
        ((10.0, 200.0), (10.0, 10.0)),
        ((167.0, 10.0), (287.0, 10.0)),
        ((230.0, 10.0), (230.0, 48.0)),
    ] {
        assert!(
            a4_segments.contains(&(a, b)),
            "missing A4 line {a:?}->{b:?}"
        );
    }
}

#[test]
fn newsheet_refuses_a_payload_other_than_none_or_sheet_format() {
    let (mut app, mut session, _) = app_from_builder(base_builder());
    run(
        &mut app,
        &mut session,
        CommandId::MakeDrawing,
        CommandPayload::None,
    )
    .expect("first sheet");
    let error = run(
        &mut app,
        &mut session,
        CommandId::NewSheet,
        CommandPayload::Points(vec![point(0.0, 0.0)]),
    )
    .expect_err("wrong payload");
    let text = format!("{error}");
    assert!(text.contains("drawing.sheet_payload"), "{text}");
    assert!(
        text.contains("NEWSHEET takes an optional sheet format A4, A3, A2, A1 or A0"),
        "{text}"
    );
    assert_eq!(layouts(&app).len(), 1, "no sheet appended on refusal");
}
