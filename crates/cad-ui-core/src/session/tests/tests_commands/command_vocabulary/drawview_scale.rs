
#[test]
pub(crate) fn drawview_scale_argument_accepts_the_optional_scale_and_refuses_bad_forms() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    // Valid direction + optional SCALE (case-insensitive keyword) reach the
    // drawing command's sheet gate.
    for (argument, text) in [
        ("FRONT SCALE 2", "DRAWVIEW FRONT SCALE 2"),
        ("front scale 0.5", "DRAWVIEW front scale 0.5"),
        ("STANDARD SCALE 0.5", "DRAWVIEW STANDARD SCALE 0.5"),
        ("RIGHT SCALE 1000", "DRAWVIEW RIGHT SCALE 1000"),
        ("BOTTOM SCALE 1.25", "DRAWVIEW BOTTOM SCALE 1.25"),
        ("ISO SCALE 2", "DRAWVIEW ISO SCALE 2"),
        ("iso", "DRAWVIEW iso"),
        ("iso scale 0.5", "DRAWVIEW iso scale 0.5"),
        ("DIMETRIC", "DRAWVIEW DIMETRIC"),
        ("dimetric", "DRAWVIEW dimetric"),
        ("DIMETRIC SCALE 2", "DRAWVIEW DIMETRIC SCALE 2"),
        ("dimetric scale 0.5", "DRAWVIEW dimetric scale 0.5"),
        ("TRIMETRIC", "DRAWVIEW TRIMETRIC"),
        ("trimetric", "DRAWVIEW trimetric"),
        ("TRIMETRIC SCALE 2", "DRAWVIEW TRIMETRIC SCALE 2"),
        ("trimetric scale 0.5", "DRAWVIEW trimetric scale 0.5"),
    ] {
        let error = session.drawview_argument(argument, text).unwrap_err();
        assert!(
            !error.contains("drawing.view_scale") && !error.contains("drawing.view_argument"),
            "{text}: the optional scale parses: {error}"
        );
        assert!(
            error.contains("drawing.no_sheet") || error.contains("drawing.no_view"),
            "{text}: reached the drawing command's sheet gate: {error}"
        );
    }
    // A non-numeric, non-finite, non-positive or out-of-range scale is refused
    // by the stable `drawing.view_scale` code.
    for (argument, text) in [
        ("FRONT SCALE 0", "DRAWVIEW FRONT SCALE 0"),
        ("FRONT SCALE -1", "DRAWVIEW FRONT SCALE -1"),
        ("FRONT SCALE NaN", "DRAWVIEW FRONT SCALE NaN"),
        ("FRONT SCALE inf", "DRAWVIEW FRONT SCALE inf"),
        ("FRONT SCALE 1000.5", "DRAWVIEW FRONT SCALE 1000.5"),
        ("STANDARD SCALE abc", "DRAWVIEW STANDARD SCALE abc"),
        ("ISO SCALE 0", "DRAWVIEW ISO SCALE 0"),
        ("DIMETRIC SCALE 0", "DRAWVIEW DIMETRIC SCALE 0"),
        ("TRIMETRIC SCALE 0", "DRAWVIEW TRIMETRIC SCALE 0"),
    ] {
        let error = session.drawview_argument(argument, text).unwrap_err();
        assert!(
            error.contains("drawing.view_scale"),
            "{text}: expected drawing.view_scale, got {error}"
        );
    }
    // Extra or missing tokens are refused as an argument-form error.
    for (argument, text) in [
        ("FRONT SCALE", "DRAWVIEW FRONT SCALE"),
        ("FRONT SCALE 2 EXTRA", "DRAWVIEW FRONT SCALE 2 EXTRA"),
        ("FRONT 2", "DRAWVIEW FRONT 2"),
        ("FRONT bogus 2", "DRAWVIEW FRONT bogus 2"),
        ("FRONT SCALE 2 SCALE 3", "DRAWVIEW FRONT SCALE 2 SCALE 3"),
        ("ISO X", "DRAWVIEW ISO X"),
        ("DIMETRIC X", "DRAWVIEW DIMETRIC X"),
        ("TRIMETRIC SCALE", "DRAWVIEW TRIMETRIC SCALE"),
    ] {
        let error = session.drawview_argument(argument, text).unwrap_err();
        assert!(
            error.contains("drawing.view_argument"),
            "{text}: expected drawing.view_argument, got {error}"
        );
    }
    // The unknown-direction wording names the nine accepted directions
    // (including ISO/DIMETRIC/TRIMETRIC) and still refuses TOP/ISOMETRIC by
    // name, with or without a scale.
    for (argument, text) in [
        ("SIDE", "DRAWVIEW SIDE"),
        ("SIDE SCALE 2", "DRAWVIEW SIDE SCALE 2"),
        ("TOP", "DRAWVIEW TOP"),
        ("ISOMETRIC", "DRAWVIEW ISOMETRIC"),
        ("ISOMETRIC SCALE 2", "DRAWVIEW ISOMETRIC SCALE 2"),
    ] {
        let error = session.drawview_argument(argument, text).unwrap_err();
        assert!(
            error.contains("drawing.view_unsupported"),
            "{text}: an unknown direction is refused by name: {error}"
        );
        assert!(
            error.contains("BOTTOM, ISO, DIMETRIC, TRIMETRIC and STANDARD"),
            "{text}: the refusal lists the axonometric directions: {error}"
        );
    }
}

#[test]
pub(crate) fn drawview_rotate_argument_accepts_finite_degrees_and_refuses_bad_forms() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    // A finite ROTATE, alone or paired with SCALE in either order, parses and
    // reaches the drawing command (a blank session stops at the sheet gate).
    for (argument, text) in [
        ("FRONT ROTATE 90", "DRAWVIEW FRONT ROTATE 90"),
        ("front rotate 90", "DRAWVIEW front rotate 90"),
        (
            "RIGHT ROTATE -30 SCALE 0.5",
            "DRAWVIEW RIGHT ROTATE -30 SCALE 0.5",
        ),
        ("ISO SCALE 2 ROTATE 45", "DRAWVIEW ISO SCALE 2 ROTATE 45"),
        (
            "DIMETRIC rotate 12.5 scale 1000",
            "DRAWVIEW DIMETRIC rotate 12.5 scale 1000",
        ),
        ("TRIMETRIC ROTATE -0", "DRAWVIEW TRIMETRIC ROTATE -0"),
        ("BOTTOM ROTATE 0", "DRAWVIEW BOTTOM ROTATE 0"),
        ("BACK ROTATE 1e3", "DRAWVIEW BACK ROTATE 1e3"),
    ] {
        let error = session.drawview_argument(argument, text).unwrap_err();
        assert!(
            !error.contains("drawing.view_rotate") && !error.contains("drawing.view_argument"),
            "{text}: ROTATE parses: {error}"
        );
        assert!(
            error.contains("drawing.no_sheet") || error.contains("drawing.no_view"),
            "{text}: reached the drawing command's sheet gate: {error}"
        );
    }
    // STANDARD with ROTATE is syntactically accepted and refused by the host's
    // stable `drawing.view_rotate` code (including ROTATE 0).
    for (argument, text) in [
        ("STANDARD ROTATE 30", "DRAWVIEW STANDARD ROTATE 30"),
        ("STANDARD ROTATE 0", "DRAWVIEW STANDARD ROTATE 0"),
        (
            "STANDARD SCALE 2 ROTATE 45",
            "DRAWVIEW STANDARD SCALE 2 ROTATE 45",
        ),
    ] {
        let error = session.drawview_argument(argument, text).unwrap_err();
        assert!(
            error.contains("drawing.view_rotate")
                && error.contains("DRAWVIEW STANDARD does not take ROTATE"),
            "{text}: STANDARD refuses ROTATE at the host: {error}"
        );
    }
    // A missing, non-numeric or non-finite degree value is refused by name.
    for (argument, text) in [
        ("FRONT ROTATE abc", "DRAWVIEW FRONT ROTATE abc"),
        ("FRONT ROTATE NaN", "DRAWVIEW FRONT ROTATE NaN"),
        ("FRONT ROTATE inf", "DRAWVIEW FRONT ROTATE inf"),
        ("FRONT ROTATE -inf", "DRAWVIEW FRONT ROTATE -inf"),
        ("FRONT ROTATE 1e999", "DRAWVIEW FRONT ROTATE 1e999"),
    ] {
        let error = session.drawview_argument(argument, text).unwrap_err();
        assert!(
            error.contains("drawing.view_rotate") && error.contains("finite number of degrees"),
            "{text}: expected drawing.view_rotate, got {error}"
        );
    }
    // Missing operands, duplicate keywords and unknown/extra tokens keep the
    // argument-form refusal with the updated syntax wording.
    for (argument, text) in [
        ("FRONT ROTATE", "DRAWVIEW FRONT ROTATE"),
        (
            "FRONT ROTATE 1 ROTATE 2",
            "DRAWVIEW FRONT ROTATE 1 ROTATE 2",
        ),
        ("FRONT ROTATE 90 SCALE", "DRAWVIEW FRONT ROTATE 90 SCALE"),
        (
            "FRONT ROTATE 90 EXTRA 1",
            "DRAWVIEW FRONT ROTATE 90 EXTRA 1",
        ),
        ("FRONT ROTATE 90 EXTRA", "DRAWVIEW FRONT ROTATE 90 EXTRA"),
        (
            "FRONT SCALE 2 ROTATE 90 SCALE 3",
            "DRAWVIEW FRONT SCALE 2 ROTATE 90 SCALE 3",
        ),
        ("FRONT BOGUS 2", "DRAWVIEW FRONT BOGUS 2"),
    ] {
        let error = session.drawview_argument(argument, text).unwrap_err();
        assert!(
            error.contains("drawing.view_argument") && error.contains("[ROTATE <deg>]"),
            "{text}: expected drawing.view_argument with ROTATE syntax, got {error}"
        );
    }
}

#[test]
pub(crate) fn drawview_hidden_argument_is_projected_and_at_most_once() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    // A standalone HIDDEN token is accepted anywhere among the optional
    // keyword/value pairs; the projected forms (five orthographic and three
    // axonometric directions) reach the sheet gate.
    for (argument, text) in [
        ("FRONT HIDDEN", "DRAWVIEW FRONT HIDDEN"),
        ("front hidden", "DRAWVIEW front hidden"),
        ("RIGHT HIDDEN SCALE 2", "DRAWVIEW RIGHT HIDDEN SCALE 2"),
        ("BACK SCALE 0.5 HIDDEN", "DRAWVIEW BACK SCALE 0.5 HIDDEN"),
        ("BOTTOM HIDDEN", "DRAWVIEW BOTTOM HIDDEN"),
        ("ISO HIDDEN", "DRAWVIEW ISO HIDDEN"),
        ("DIMETRIC HIDDEN", "DRAWVIEW DIMETRIC HIDDEN"),
        (
            "TRIMETRIC HIDDEN SCALE 2",
            "DRAWVIEW TRIMETRIC HIDDEN SCALE 2",
        ),
        ("FRONT HIDDEN ROTATE 90", "DRAWVIEW FRONT HIDDEN ROTATE 90"),
        ("FRONT ROTATE 0 HIDDEN", "DRAWVIEW FRONT ROTATE 0 HIDDEN"),
        ("ISO HIDDEN ROTATE 45", "DRAWVIEW ISO HIDDEN ROTATE 45"),
    ] {
        let error = session.drawview_argument(argument, text).unwrap_err();
        assert!(
            !error.contains("drawing.view_argument") && !error.contains("drawing.view_hidden"),
            "{text}: HIDDEN parses: {error}"
        );
        assert!(
            error.contains("drawing.no_sheet") || error.contains("drawing.no_view"),
            "{text}: reached the drawing command's sheet gate: {error}"
        );
    }
    // `STANDARD` HIDDEN is syntactically accepted and refused by the host's
    // stable `drawing.view_hidden` code.
    let error = session
        .drawview_argument("STANDARD HIDDEN", "DRAWVIEW STANDARD HIDDEN")
        .unwrap_err();
    assert!(
        error.contains("drawing.view_hidden"),
        "DRAWVIEW STANDARD HIDDEN: expected drawing.view_hidden, got {error}"
    );
    // Duplicate HIDDEN and malformed trailing tokens stay argument-form errors.
    for (argument, text) in [
        ("FRONT HIDDEN HIDDEN", "DRAWVIEW FRONT HIDDEN HIDDEN"),
        ("FRONT HIDDEN 2", "DRAWVIEW FRONT HIDDEN 2"),
        ("FRONT HIDDEN SCALE", "DRAWVIEW FRONT HIDDEN SCALE"),
        (
            "FRONT SCALE 2 HIDDEN SCALE 3",
            "DRAWVIEW FRONT SCALE 2 HIDDEN SCALE 3",
        ),
        (
            "FRONT HIDDEN ROTATE 90 ROTATE 1",
            "DRAWVIEW FRONT HIDDEN ROTATE 90 ROTATE 1",
        ),
    ] {
        let error = session.drawview_argument(argument, text).unwrap_err();
        assert!(
            error.contains("drawing.view_argument"),
            "{text}: expected drawing.view_argument, got {error}"
        );
    }
}

#[test]
pub(crate) fn make2d_accepts_the_six_views_and_refuses_a_bad_form() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    for direction in ["TOP", "BOTTOM", "FRONT", "BACK", "RIGHT", "LEFT"] {
        session
            .make2d_argument(direction, &format!("MAKE2D {direction}"))
            .unwrap_or_else(|error| panic!("{direction} must parse: {error}"));
    }
    session
        .make2d_argument("TOP CUT 2.5 HIDDEN", "MAKE2D TOP CUT 2.5 HIDDEN")
        .unwrap_or_else(|error| panic!("cut/visibility words must parse: {error}"));
    for text in ["SIDE", "TOP CUT nope", "TOP CUT", "TOP BOGUS"] {
        let argument = text.strip_prefix("MAKE2D ").unwrap_or(text);
        let error = session
            .make2d_argument(argument, &format!("MAKE2D {argument}"))
            .unwrap_err();
        assert!(
            error.contains("make2d."),
            "a malformed form is refused by name: {text}: {error}"
        );
    }
}
