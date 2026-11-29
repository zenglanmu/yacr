#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn set_tool_parameter_replaces_polygon_sides_on_one_wire_path() {
    // ADR 0016 decision A: the narrow `SetPolygonSides` request is **gone**
    // (compile-level — the old request no longer exists) and the side count now
    // travels the one general `SetToolParameter` channel. The session routes the
    // typed request (one path only — no direct state write), so the host validates
    // the parameter's range/kind and refuses out of range explicitly (no clamp),
    // refuses the fractional 4.5 (integer rule), and refuses in Viewer mode (the
    // channel authorizes Work-only commands). A success is visible through the
    // frozen `CadTool.params.sides`.
    let session = fresh_session();
    let sides_now = |session: &CadSession| {
        session
            .snapshot(None, None, 0)
            .tool
            .expect("POLYGON is active")
            .params
            .sides
    };
    let set_sides = |session: &CadSession, sides: f64| {
        session.set_tool_parameter(ToolParameter::PolygonSides, ToolValue::Number(sides))
    };

    // No active tool carries no `params` block at all; the sysvar only surfaces
    // while POLYGON is the active capture.
    assert_eq!(session.snapshot(None, None, 0).tool, None);

    session.command("POLYGON").expect("POLYGON is admitted");
    assert_eq!(sides_now(&session), Some(4), "the default is 4");

    // The whole accepted range round-trips through the one general request.
    for accepted in [3.0, 4.0, 1024.0] {
        set_sides(&session, accepted).unwrap_or_else(|error| panic!("{accepted} refused: {error}"));
        assert_eq!(
            sides_now(&session),
            Some(accepted as u32),
            "the setter is visible through CadTool.params.sides"
        );
    }

    // The fractional 4.5 is refused (the integer rule, never rounded), and every
    // out-of-range value is an explicit refusal with the value unchanged.
    for refused in [4.5, 2.0, 1025.0] {
        let error = set_sides(&session, refused)
            .expect_err("a fractional or out-of-range value must be refused, not clamped");
        assert!(!error.is_empty(), "an explicit refusal, not empty success");
        assert_eq!(
            sides_now(&session),
            Some(1024),
            "a refused value leaves the side count unchanged"
        );
    }

    // Sysvar semantics: the value survives a tool switch and a cancel.
    session.command("LINE").expect("LINE is admitted");
    session.command("CANCEL").expect("CANCEL is admitted");
    session
        .command("POLYGON")
        .expect("POLYGON is admitted again");
    assert_eq!(sides_now(&session), Some(1024));

    // Viewer mode refuses the parameter and leaves the value unchanged.
    session
        .core
        .controller
        .borrow_mut()
        .set_mode(cad_app::AppMode::Viewer)
        .expect("switch to Viewer");
    let error = set_sides(&session, 5.0).expect_err("Viewer mode must refuse the create parameter");
    assert!(!error.is_empty(), "an explicit refusal, not empty success");
    assert_eq!(
        session
            .core
            .controller
            .borrow()
            .session
            .tool_parameter(ToolParameter::PolygonSides),
        ToolValue::Number(1024.0),
        "a Viewer refusal leaves the value unchanged"
    );
}
#[test]
pub(crate) fn chamfer_and_fillet_selectors_start_their_entity_pick_captures() {
    // ADR 0016 decisions B/C: CHAMFER/FILLET are real `COMMAND_TABLE` draw
    // selectors, disjoint from the measurement/zoom families, that start the
    // entity-pick captures.
    for (selector, key) in [("CHAMFER", "draw.chamfer"), ("FILLET", "draw.fillet")] {
        assert!(admissible_names().contains(&selector), "{selector}");
        assert_eq!(canonical_command_name(selector), Some(selector));
        assert_eq!(measurement_selector_kind(selector), None, "{selector}");
        assert_eq!(zoom_step_factor(selector), None, "{selector}");
        let session = fresh_session();
        session
            .command(selector)
            .unwrap_or_else(|error| panic!("{selector} refused: {error}"));
        let tool = session
            .snapshot(None, None, 0)
            .tool
            .unwrap_or_else(|| panic!("{selector} started no tool"));
        assert_eq!(tool.key, key, "{selector}");
        assert_eq!(tool.points, 0, "{selector} starts with no captured pick");
        assert!(!tool.ready, "{selector} must not be ready before its picks");
        // The two steps are entity picks, so no free point is offered.
        assert_eq!(tool.params.sides, None, "{selector}");
    }
}
#[test]
pub(crate) fn cad_tool_params_project_fillet_and_chamfer_values_only_for_their_tools() {
    // ADR 0016 decisions B/C (frozen frontend wire shape): the FILLET radius and
    // the two CHAMFER distances each project **only** while their own tool is
    // active; the legacy `sides` field is unchanged (never renamed).
    let fillet = fresh_session();
    fillet.command("FILLET").expect("FILLET is admitted");
    let tool = fillet
        .snapshot(None, None, 0)
        .tool
        .expect("FILLET is active");
    assert_eq!(tool.key, "draw.fillet");
    assert_eq!(
        tool.params.fillet_radius,
        Some(0.0),
        "the default radius is 0"
    );
    assert_eq!(tool.params.chamfer_distance_a, None);
    assert_eq!(tool.params.chamfer_distance_b, None);
    fillet
        .set_tool_parameter(ToolParameter::FilletRadius, ToolValue::Number(2.5))
        .expect("a valid radius is admitted");
    assert_eq!(
        fillet
            .snapshot(None, None, 0)
            .tool
            .expect("FILLET is active")
            .params
            .fillet_radius,
        Some(2.5)
    );

    let chamfer = fresh_session();
    chamfer.command("CHAMFER").expect("CHAMFER is admitted");
    let tool = chamfer
        .snapshot(None, None, 0)
        .tool
        .expect("CHAMFER is active");
    assert_eq!(tool.key, "draw.chamfer");
    assert_eq!(tool.params.chamfer_distance_a, Some(0.0));
    assert_eq!(tool.params.chamfer_distance_b, Some(0.0));
    assert_eq!(tool.params.fillet_radius, None);
    chamfer
        .set_tool_parameter(ToolParameter::ChamferDistanceA, ToolValue::Number(1.0))
        .expect("a valid distance is admitted");
    chamfer
        .set_tool_parameter(ToolParameter::ChamferDistanceB, ToolValue::Number(3.0))
        .expect("a valid distance is admitted");
    let tool = chamfer
        .snapshot(None, None, 0)
        .tool
        .expect("CHAMFER is active");
    assert_eq!(tool.params.chamfer_distance_a, Some(1.0));
    assert_eq!(tool.params.chamfer_distance_b, Some(3.0));

    // A different tool reports none of them, never a carried-over value, and the
    // legacy `sides` field stays absent.
    let line = fresh_session();
    line.command("LINE").expect("LINE is admitted");
    let tool = line.snapshot(None, None, 0).tool.expect("LINE is active");
    assert_eq!(tool.params.fillet_radius, None);
    assert_eq!(tool.params.chamfer_distance_a, None);
    assert_eq!(tool.params.chamfer_distance_b, None);
    assert_eq!(tool.params.sides, None);
}
#[test]
pub(crate) fn measuregeom_options_route_to_the_same_tool_as_their_base_selector() {
    // `MEASUREGEOM <option>` is a **router**: the four tool options must start
    // exactly the tool their base selector starts. Pinning the `tool.key` makes a
    // second measurement engine (or an option silently collapsing onto Distance)
    // a test failure instead of a UI surprise.
    for (option, base, key) in [
        ("DISTANCE", "DIST", "measure.distance"),
        ("ANGLE", "MEASUREANGLE", "measure.angle"),
        ("AREA", "AREA", "measure.area"),
        ("POLYLINE", "MEASUREPOLYLINE", "measure.polyline"),
    ] {
        let routed = fresh_session();
        routed
            .command(&format!("MEASUREGEOM {option}"))
            .unwrap_or_else(|error| panic!("MEASUREGEOM {option} refused: {error}"));
        let routed_tool = routed
            .snapshot(None, None, 0)
            .tool
            .expect("the router starts a tool");
        assert_eq!(routed_tool.key, key, "MEASUREGEOM {option}");

        let base_session = fresh_session();
        base_session
            .command(base)
            .unwrap_or_else(|error| panic!("{base} refused: {error}"));
        let base_tool = base_session
            .snapshot(None, None, 0)
            .tool
            .expect("the base selector starts a tool");
        assert_eq!(
            base_tool.key, routed_tool.key,
            "{option} must route to {base}"
        );
        assert_eq!(base_tool.points, routed_tool.points);
        assert_eq!(base_tool.ready, routed_tool.ready);
    }
    // Both selectors are advertised and the option syntax is admitted locally.
    assert!(admissible_names().contains(&"MEASUREGEOM"));
    assert_eq!(
        typed_command_argument("MEASUREGEOM DISTANCE"),
        Some(("MEASUREGEOM", "DISTANCE"))
    );
    assert_eq!(
        typed_command_argument(" measuregeom\tradius "),
        Some(("MEASUREGEOM", "radius"))
    );
    // An unknown option is refused by name, not mapped onto Distance.
    let session = fresh_session();
    let error = session.command("MEASUREGEOM RAD").unwrap_err();
    assert!(error.contains("MEASUREGEOM RAD"), "{error}");
    assert!(error.contains("DISTANCE"), "{error}");
    assert_eq!(session.snapshot(None, None, 0).tool, None);
    // A bare MEASUREGEOM reaches the command layer's named needs-option refusal.
    let bare = fresh_session();
    let error = bare.command("MEASUREGEOM").unwrap_err();
    assert!(error.contains("measuregeom.needs_option"), "{error}");
    assert_eq!(bare.snapshot(None, None, 0).tool, None);
}
#[test]
pub(crate) fn sketch_selector_starts_the_freehand_capture() {
    // SKETCH is the admitted selector for Freehand: the router starts the drag
    // capture (no points yet); the release commits one polyline via that command.
    let session = fresh_session();
    assert!(admissible_names().contains(&"SKETCH"));
    assert_eq!(normalize_command("sketch"), Some(CommandId::Sketch));
    session.command("SKETCH").expect("SKETCH is routed");
    let tool = session
        .snapshot(None, None, 0)
        .tool
        .expect("SKETCH starts a tool");
    assert_eq!(tool.key, "draw.freehand");
    assert_eq!(tool.points, 0);
    assert!(!tool.ready);
}
