
#[test]
fn hidden_rotate_keeps_hlr_budget_and_empty_refusals_before_rotation() {
    let (mut app, mut session) = make_hidden_rotation_app(vec![entity(
        1,
        "AcDbEntity",
        SemanticGeometry::Point(point3(1.0, 2.0, 0.0)),
        1,
    )]);
    let revision_before = revision(&app);
    let layers_before = drawing(&app).layers().count();
    let error = run_hidden_rotated(&mut app, &mut session, "FRONT", 1.0, Some(30.0))
        .expect_err("point-only HIDDEN view stays empty");
    assert!(format!("{error}").contains("drawing.view_empty"), "{error}");
    assert_eq!(revision(&app), revision_before);
    assert_eq!(drawing(&app).layers().count(), layers_before);
    assert!(app.drawing_view_rotations.is_empty());

    let many: Vec<DbEntity> = (0..=crate::app_drawing_view_hlr::MAX_HIDDEN_EDGES)
        .map(|index| {
            let x = index as f64;
            entity(
                index as u128 + 1,
                "AcDbLine",
                line_geometry((x, 0.0, 0.0), (x + 0.5, 0.0, 0.0)),
                index as i64,
            )
        })
        .collect();
    let (mut app, mut session) = make_hidden_rotation_app(many);
    let revision_before = revision(&app);
    let layers_before = drawing(&app).layers().count();
    let error = run_hidden_rotated(&mut app, &mut session, "FRONT", 1.0, Some(30.0))
        .expect_err("over-budget HIDDEN ROTATE is refused");
    let message = format!("{error}");
    assert!(message.contains("drawing.view_hlr_budget"), "{message}");
    assert!(message.contains("2001 edge segments"), "{message}");
    assert_eq!(revision(&app), revision_before);
    assert_eq!(drawing(&app).layers().count(), layers_before);
    assert!(app.drawing_view_rotations.is_empty());
}
