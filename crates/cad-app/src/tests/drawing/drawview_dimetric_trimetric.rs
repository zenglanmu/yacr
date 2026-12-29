
#[test]
fn drawview_dimetric_and_trimetric_refuse_unknown_directions_and_bad_scales() {
    let (mut app, mut session) = sheet_app(unit_axis_lines());
    make_sheet(&mut app, &mut session);
    for direction in ["ISOMETRIC", "TOP", "ISODIMETRIC"] {
        let error = run(
            &mut app,
            &mut session,
            CommandId::DrawView,
            drawview(direction),
        )
        .expect_err("only ISO/DIMETRIC/TRIMETRIC are axonometric direction tokens");
        let text = match error {
            CadError::Unsupported(text) => text,
            other => panic!("{direction}: expected Unsupported, got {other:?}"),
        };
        assert!(
            text.contains(
                "drawing.view_unsupported: DRAWVIEW supports FRONT, RIGHT, LEFT, BACK, BOTTOM, \
                 ISO, DIMETRIC, TRIMETRIC and STANDARD"
            ),
            "{direction}: {text}"
        );
        assert!(
            text.contains(&format!("got {direction}")),
            "{direction}: {text}"
        );
    }
    for direction in ["DIMETRIC", "TRIMETRIC"] {
        let error = run(
            &mut app,
            &mut session,
            CommandId::DrawView,
            drawview_scaled(direction, 0.0),
        )
        .expect_err("SCALE 0 is refused");
        assert!(
            error.to_string().contains("drawing.view_scale"),
            "{direction}: expected drawing.view_scale, got {error:?}"
        );
    }
}
