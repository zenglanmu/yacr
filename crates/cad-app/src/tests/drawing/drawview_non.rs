
#[test]
fn drawview_non_finite_rotate_is_refused_without_writing() {
    for (rotate, label) in [
        (f64::NAN, "NaN"),
        (f64::INFINITY, "inf"),
        (f64::NEG_INFINITY, "-inf"),
    ] {
        let (mut app, mut session) = sheet_app(horizontal_x_line());
        make_sheet(&mut app, &mut session);
        let before = drawing(&app).clone();
        let error = run(
            &mut app,
            &mut session,
            CommandId::DrawView,
            drawview_rotated("FRONT", 1.0, Some(rotate)),
        )
        .expect_err("a non-finite rotation is refused");
        let text = format!("{error}");
        assert!(
            text.contains("drawing.view_rotate")
                && text.contains("the view rotation must be a finite number of degrees")
                && text.contains(&format!("got {label}")),
            "{label}: {text}"
        );
        let after = drawing(&app);
        assert_eq!(
            after.revision(),
            before.revision(),
            "refusal writes nothing"
        );
        assert_eq!(after.entities().count(), before.entities().count());
        assert_eq!(after.layers().count(), before.layers().count());
        assert_eq!(
            after.layouts().next().expect("sheet").viewports.len(),
            1,
            "the refused rotation adds no viewport"
        );
    }
}
