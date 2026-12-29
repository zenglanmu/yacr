
#[test]
fn view_range_refuses_a_non_finite_cut_and_a_3d_view() {
    let (mut app, mut session) = application_with_document();
    let error = view_range(&mut app, &mut session, ViewRangeCommand::Cut(f64::INFINITY))
        .expect_err("non-finite");
    assert!(error.to_string().contains("viewrange.cut"));
    assert_eq!(viewport(&app).view_range, None);
    let error = view_range(&mut app, &mut session, ViewRangeCommand::Cut(1.0e12))
        .expect_err("out of range");
    assert!(error.to_string().contains("viewrange.cut"));

    let (mut app, mut session) = application_with_bounds(
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        Point3 {
            x: 1.0,
            y: 1.0,
            z: 1.0,
        },
    );
    app.execute(
        &mut session,
        command(
            CommandId::SetView,
            CommandPayload::SetView(ViewPlacement::Preset(ViewPreset::Overview)),
        ),
    )
    .expect("overview");
    let error = view_range(&mut app, &mut session, ViewRangeCommand::Cut(1.0)).expect_err("3D");
    assert!(error.to_string().contains("viewrange.requires_2d"));
}
