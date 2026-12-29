
#[test]
fn smart_dim_refuses_a_degenerate_ellipse() {
    for (major_axis, ratio) in [
        ((0.0, 0.0, 0.0), 0.5),
        ((f64::NAN, 0.0, 0.0), 0.5),
        ((f64::INFINITY, 0.0, 0.0), 0.5),
        ((30.0, 0.0, 0.0), 0.0),
        ((30.0, 0.0, 0.0), -0.5),
        ((30.0, 0.0, 0.0), 1.5),
        ((30.0, 0.0, 0.0), f64::NAN),
        ((30.0, 0.0, 0.0), f64::INFINITY),
    ] {
        let mut entities = rectangle(10);
        entities.push(ellipse(
            20,
            (60.0, 35.0),
            (0.0, 0.0, 1.0),
            major_axis,
            ratio,
            0.0,
            TAU,
        ));
        let (mut app, mut session) = app_with(entities);
        execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
        select(&mut session, 20);
        let error = execute(&mut app, &mut session, CommandId::DrawSmartDim)
            .expect_err("a degenerate ellipse is refused");
        assert!(
            format!("{error}").contains("drawsmartdim.degenerate"),
            "major {major_axis:?} ratio {ratio}: {error}"
        );
    }
    for (start, sweep) in [(f64::NAN, TAU), (0.0, f64::INFINITY)] {
        let mut entities = rectangle(10);
        entities.push(ellipse(
            20,
            (60.0, 35.0),
            (0.0, 0.0, 1.0),
            (30.0, 0.0, 0.0),
            0.5,
            start,
            sweep,
        ));
        let (mut app, mut session) = app_with(entities);
        execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
        select(&mut session, 20);
        let error = execute(&mut app, &mut session, CommandId::DrawSmartDim)
            .expect_err("a non-finite ellipse parameter is refused");
        assert!(
            format!("{error}").contains("drawsmartdim.degenerate"),
            "start {start} sweep {sweep}: {error}"
        );
    }
}

#[test]
fn smart_dim_refuses_an_elliptical_arc() {
    for sweep in [0.0, std::f64::consts::PI, -std::f64::consts::FRAC_PI_2] {
        let mut entities = rectangle(10);
        entities.push(ellipse(
            20,
            (60.0, 35.0),
            (0.0, 0.0, 1.0),
            (30.0, 0.0, 0.0),
            0.5,
            0.0,
            sweep,
        ));
        let (mut app, mut session) = app_with(entities);
        execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
        select(&mut session, 20);
        let error = execute(&mut app, &mut session, CommandId::DrawSmartDim)
            .expect_err("an elliptical arc is not a full ellipse");
        let message = format!("{error}");
        assert!(
            message.contains("drawsmartdim.ellipse_partial"),
            "sweep {sweep}: {message}"
        );
        assert!(message.contains("full ELLIPSE"), "sweep {sweep}: {message}");
    }
}
