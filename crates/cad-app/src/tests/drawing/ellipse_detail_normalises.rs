
fn rotated_detail_border_axis(angle_deg: f64) -> (f64, f64, f64, f64, f64) {
    let (mut app, mut session) = rotated_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    detail_ellipse_rotated(&mut app, &mut session, 0.0, 0.0, 10.0, 5.0, angle_deg)
        .expect("ellipse detail");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let detail_layer = drawing
        .layers()
        .find(|layer| layer.name.starts_with("DETAIL_"))
        .expect("detail layer")
        .clone();
    match &detail_ellipse_entity(&drawing, detail_layer.id).geometry {
        SemanticGeometry::Ellipse {
            center,
            major_axis,
            ratio,
            ..
        } => (center.x, center.y, major_axis.x, major_axis.y, *ratio),
        other => panic!("expected an ELLIPSE, got {other:?}"),
    }
}

#[test]
fn ellipse_detail_normalises_the_rotation_angle() {
    // 360° is one full turn: exactly the axis-aligned ellipse of r159.
    let zero = rotated_detail_border_axis(0.0);
    let full_turn = rotated_detail_border_axis(360.0);
    assert_eq!(full_turn, zero);
    assert_eq!(full_turn.2, 10.0);
    assert_eq!(full_turn.3, 0.0);
    // Negative angles wrap into the same turn as their positive complement.
    assert_eq!(
        rotated_detail_border_axis(-30.0),
        rotated_detail_border_axis(330.0)
    );
    // 30°: major_axis = (10 cos 30, 10 sin 30) = (5√3, 5).
    let thirty = rotated_detail_border_axis(30.0);
    assert!((thirty.2 - 5.0 * 3f64.sqrt()).abs() < 1e-12, "{thirty:?}");
    assert!((thirty.3 - 5.0).abs() < 1e-12, "{thirty:?}");
    // Any finite angle is accepted, including a huge one; the axis length
    // stays rx and the ratio stays ry / rx.
    let huge = rotated_detail_border_axis(1_000_000.0);
    assert!((huge.2.hypot(huge.3) - 10.0).abs() < 1e-9, "{huge:?}");
    assert!((huge.4 - 0.5).abs() < 1e-12, "{huge:?}");
}

#[test]
fn ellipse_detail_refuses_non_finite_rotation_angles_without_writing() {
    for angle_deg in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let (mut app, mut session) = rotated_app();
        execute(&mut app, &mut session, CommandId::MakeDrawing);
        let (layout_id, _) = sheet(&app);
        let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
        let entities_before = app.workspace.documents[&DocumentId(1)]
            .drawing
            .entities()
            .count();
        let layers_before = app.workspace.documents[&DocumentId(1)]
            .drawing
            .layers()
            .count();
        let error = detail_ellipse_rotated(&mut app, &mut session, 0.0, 0.0, 10.0, 5.0, angle_deg)
            .expect_err("non-finite angle refused");
        let text = format!("{error}");
        assert!(text.contains("drawing.detail_ellipse"), "{text}");
        assert!(text.contains("finite rotation angle in degrees"), "{text}");
        let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
        assert_eq!(drawing.revision(), before);
        assert_eq!(drawing.entities().count(), entities_before);
        assert_eq!(drawing.layers().count(), layers_before);
        assert_eq!(drawing.layout(layout_id).expect("sheet").viewports.len(), 1);
    }
    // The semi-axis gate keeps its existing code and wording when an angle is
    // present.
    let (mut app, mut session) = rotated_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let error = detail_ellipse_rotated(&mut app, &mut session, 0.0, 0.0, 0.0, 5.0, 45.0)
        .expect_err("zero semi-axis refused");
    let text = format!("{error}");
    assert!(text.contains("drawing.detail_ellipse"), "{text}");
    assert!(text.contains("positive semi-axes"), "{text}");
}
