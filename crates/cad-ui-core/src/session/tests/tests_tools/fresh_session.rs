#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn fresh_session() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}
#[test]
pub(crate) fn rectang_selector_is_admitted_and_starts_the_rectangle_kind() {
    // ADR 0015 P3a: RECTANG is a real `COMMAND_TABLE` draw selector that routes to
    // `BeginDraw(Rectang)`, and it is disjoint from the interaction-only selector
    // families (a measurement/zoom name would otherwise silently win the lookup).
    assert!(admissible_names().contains(&"RECTANG"));
    assert_eq!(canonical_command_name("RECTANG"), Some("RECTANG"));
    assert_eq!(
        normalize_command("rectang"),
        Some(CommandId::CreateRectangle)
    );
    assert_eq!(measurement_selector_kind("RECTANG"), None);
    assert!(zoom_step_factor("RECTANG").is_none());
    assert!(
        !COMMAND_ALIASES.iter().any(|(alias, _)| *alias == "RECTANG"),
        "RECTANG must not be an alias"
    );

    // The session really starts the rectangle kind (the typed request reaches the
    // host), with no captured point and not ready.
    let session = fresh_session();
    session.command("RECTANG").expect("RECTANG is admitted");
    let tool = session
        .snapshot(None, None, 0)
        .tool
        .expect("RECTANG starts a tool");
    assert_eq!(tool.key, "draw.rectang");
    assert_eq!(tool.points, 0);
    assert!(!tool.ready);

    // Two clicks make it ready: the router-started tool is the real arity-2 capture.
    let capture = |pixel: [f64; 2], sequence: u64| {
        session
            .handle_input(&pointer_at(InputKind::PointerDown, sequence, pixel, None))
            .expect("the press is admitted");
        session
            .handle_input(&pointer_at(InputKind::PointerUp, sequence + 1, pixel, None))
            .expect("the release is admitted");
    };
    capture([400.0, 300.0], 1);
    assert_eq!(session.snapshot(None, None, 0).tool.unwrap().points, 1);
    capture([460.0, 340.0], 3);
    let tool = session.snapshot(None, None, 0).tool.unwrap();
    assert_eq!(tool.key, "draw.rectang");
    assert_eq!(tool.points, 2);
    assert!(tool.ready, "two corners define a rectangle");
}
#[test]
pub(crate) fn ellipse_selector_is_admitted_and_starts_the_ellipse_kind() {
    // ADR 0015 P3a: ELLIPSE is a real `COMMAND_TABLE` draw selector that routes to
    // `BeginDraw(Ellipse)`, and it is disjoint from the interaction-only selector
    // families (a measurement/zoom name would otherwise silently win the lookup).
    assert!(admissible_names().contains(&"ELLIPSE"));
    assert_eq!(canonical_command_name("ELLIPSE"), Some("ELLIPSE"));
    assert_eq!(normalize_command("ellipse"), Some(CommandId::CreateEllipse));
    assert_eq!(measurement_selector_kind("ELLIPSE"), None);
    assert!(zoom_step_factor("ELLIPSE").is_none());
    assert!(
        !COMMAND_ALIASES.iter().any(|(alias, _)| *alias == "ELLIPSE"),
        "ELLIPSE must not be an alias"
    );

    // The session really starts the ellipse kind (the typed request reaches the
    // host), with no captured point and not ready.
    let session = fresh_session();
    session.command("ELLIPSE").expect("ELLIPSE is admitted");
    let tool = session
        .snapshot(None, None, 0)
        .tool
        .expect("ELLIPSE starts a tool");
    assert_eq!(tool.key, "draw.ellipse");
    assert_eq!(tool.points, 0);
    assert!(!tool.ready);

    // Three clicks make it ready: the router-started tool is the real arity-3
    // axis-endpoint capture (ready exactly at the third pick, not before).
    let capture = |pixel: [f64; 2], sequence: u64| {
        session
            .handle_input(&pointer_at(InputKind::PointerDown, sequence, pixel, None))
            .expect("the press is admitted");
        session
            .handle_input(&pointer_at(InputKind::PointerUp, sequence + 1, pixel, None))
            .expect("the release is admitted");
    };
    capture([400.0, 300.0], 1);
    assert_eq!(session.snapshot(None, None, 0).tool.unwrap().points, 1);
    capture([500.0, 300.0], 3);
    let tool = session.snapshot(None, None, 0).tool.unwrap();
    assert_eq!(tool.points, 2);
    assert!(!tool.ready, "two picks are not an ellipse");
    capture([450.0, 360.0], 5);
    let tool = session.snapshot(None, None, 0).tool.unwrap();
    assert_eq!(tool.key, "draw.ellipse");
    assert_eq!(tool.points, 3);
    assert!(tool.ready, "three picks define an ellipse");
}
#[test]
pub(crate) fn polygon_selector_is_admitted_and_starts_the_polygon_kind() {
    // ADR 0015 P3b: POLYGON is a real `COMMAND_TABLE` draw selector that routes to
    // `BeginDraw(Polygon)`, and it is disjoint from the interaction-only selector
    // families (a measurement/zoom name would otherwise silently win the lookup).
    assert!(admissible_names().contains(&"POLYGON"));
    assert_eq!(canonical_command_name("POLYGON"), Some("POLYGON"));
    assert_eq!(normalize_command("polygon"), Some(CommandId::CreatePolygon));
    assert_eq!(measurement_selector_kind("POLYGON"), None);
    assert!(zoom_step_factor("POLYGON").is_none());
    assert!(
        !COMMAND_ALIASES.iter().any(|(alias, _)| *alias == "POLYGON"),
        "POLYGON must not be an alias"
    );
    // Admitted exactly once in the canonical vocabulary.
    assert_eq!(
        COMMAND_TABLE
            .iter()
            .filter(|(name, _)| *name == "POLYGON")
            .count(),
        1
    );

    // The session really starts the polygon kind (the typed request reaches the
    // host), with no captured point and not ready.
    let session = fresh_session();
    session.command("POLYGON").expect("POLYGON is admitted");
    let tool = session
        .snapshot(None, None, 0)
        .tool
        .expect("POLYGON starts a tool");
    assert_eq!(tool.key, "draw.polygon");
    assert_eq!(tool.points, 0);
    assert!(!tool.ready);

    // Two clicks make it ready: the router-started tool is the real arity-2
    // centre+radius capture.
    let capture = |pixel: [f64; 2], sequence: u64| {
        session
            .handle_input(&pointer_at(InputKind::PointerDown, sequence, pixel, None))
            .expect("the press is admitted");
        session
            .handle_input(&pointer_at(InputKind::PointerUp, sequence + 1, pixel, None))
            .expect("the release is admitted");
    };
    capture([400.0, 300.0], 1);
    assert_eq!(session.snapshot(None, None, 0).tool.unwrap().points, 1);
    capture([460.0, 300.0], 3);
    let tool = session.snapshot(None, None, 0).tool.unwrap();
    assert_eq!(tool.key, "draw.polygon");
    assert_eq!(tool.points, 2);
    assert!(tool.ready, "a centre and a radius point define a polygon");
}
#[test]
pub(crate) fn point_selector_is_admitted_and_starts_the_point_kind() {
    // ADR 0015 P3c: POINT is a real `COMMAND_TABLE` draw selector that routes to
    // `BeginDraw(Point)`, and it is disjoint from the interaction-only selector
    // families (a measurement/zoom name would otherwise silently win the lookup).
    assert!(admissible_names().contains(&"POINT"));
    assert_eq!(canonical_command_name("POINT"), Some("POINT"));
    assert_eq!(normalize_command("point"), Some(CommandId::CreatePoint));
    assert_eq!(measurement_selector_kind("POINT"), None);
    assert!(zoom_step_factor("POINT").is_none());
    assert!(
        !COMMAND_ALIASES.iter().any(|(alias, _)| *alias == "POINT"),
        "POINT must not be an alias"
    );
    assert_eq!(
        COMMAND_TABLE
            .iter()
            .filter(|(name, _)| *name == "POINT")
            .count(),
        1
    );

    // The session really starts the point kind, with no captured point and not
    // ready; a single click makes it ready (exact arity 1, single placement).
    let session = fresh_session();
    session.command("POINT").expect("POINT is admitted");
    let tool = session
        .snapshot(None, None, 0)
        .tool
        .expect("POINT starts a tool");
    assert_eq!(tool.key, "draw.point");
    assert_eq!(tool.points, 0);
    assert!(!tool.ready);

    let capture = |pixel: [f64; 2], sequence: u64| {
        session
            .handle_input(&pointer_at(InputKind::PointerDown, sequence, pixel, None))
            .expect("the press is admitted");
        session
            .handle_input(&pointer_at(InputKind::PointerUp, sequence + 1, pixel, None))
            .expect("the release is admitted");
    };
    capture([400.0, 300.0], 1);
    let tool = session.snapshot(None, None, 0).tool.unwrap();
    assert_eq!(tool.key, "draw.point");
    assert_eq!(tool.points, 1);
    assert!(tool.ready, "one click places a point");
}
#[test]
pub(crate) fn spline_selector_is_admitted_and_starts_the_spline_kind() {
    // ADR 0015 P3d: SPLINE is a real `COMMAND_TABLE` draw selector that routes to
    // `BeginDraw(Spline)`, and it is disjoint from the interaction-only selector
    // families (a measurement/zoom name would otherwise silently win the lookup).
    assert!(admissible_names().contains(&"SPLINE"));
    assert_eq!(canonical_command_name("SPLINE"), Some("SPLINE"));
    assert_eq!(normalize_command("spline"), Some(CommandId::CreateSpline));
    assert_eq!(measurement_selector_kind("SPLINE"), None);
    assert!(zoom_step_factor("SPLINE").is_none());
    assert!(
        !COMMAND_ALIASES.iter().any(|(alias, _)| *alias == "SPLINE"),
        "SPLINE must not be an alias"
    );
    assert_eq!(
        COMMAND_TABLE
            .iter()
            .filter(|(name, _)| *name == "SPLINE")
            .count(),
        1
    );

    // The session really starts the spline kind, with no captured fit point and
    // not ready; it is open-ended (at least four fit points) and never ready
    // below four.
    let session = fresh_session();
    session.command("SPLINE").expect("SPLINE is admitted");
    let tool = session
        .snapshot(None, None, 0)
        .tool
        .expect("SPLINE starts a tool");
    assert_eq!(tool.key, "draw.spline");
    assert_eq!(tool.points, 0);
    assert!(!tool.ready);

    let capture = |pixel: [f64; 2], sequence: u64| {
        session
            .handle_input(&pointer_at(InputKind::PointerDown, sequence, pixel, None))
            .expect("the press is admitted");
        session
            .handle_input(&pointer_at(InputKind::PointerUp, sequence + 1, pixel, None))
            .expect("the release is admitted");
    };
    capture([400.0, 300.0], 1);
    capture([460.0, 260.0], 3);
    capture([520.0, 320.0], 5);
    let tool = session.snapshot(None, None, 0).tool.unwrap();
    assert_eq!(tool.points, 3);
    assert!(
        !tool.ready,
        "three fit points are below the degree-3 minimum"
    );
    capture([580.0, 280.0], 7);
    let tool = session.snapshot(None, None, 0).tool.unwrap();
    assert_eq!(tool.key, "draw.spline");
    assert_eq!(tool.points, 4);
    assert!(tool.ready, "four fit points confirm a degree-3 fit spline");
}
#[test]
pub(crate) fn command_routing_starts_measurement_distance() {
    // The Distance capture's selector is the official `DIST` (2026-12-19): the
    // measurement tool kept its behaviour and moved to the name it really has.
    // `MEASURE` is the drawing command that places marks at a fixed interval, so
    // it must never start this tool any more.
    let session = fresh_session();
    session.command("DIST").expect("DIST is admitted");
    let tool = session
        .snapshot(None, None, 0)
        .tool
        .expect("DIST starts a measurement tool");
    assert_eq!(tool.key, "measure.distance");
    assert_eq!(tool.points, 0);
    assert!(!tool.ready);
    assert_eq!(measurement_selector_kind("MEASURE"), None);
    assert_eq!(
        normalize_command("MEASURE"),
        Some(cad_app::CommandId::MeasurePoints),
        "MEASURE is the drawing command, not a measurement selector"
    );
}
#[test]
pub(crate) fn measurement_selectors_start_distinct_kinds() {
    // The interaction-only measurement selectors dispatch
    // `BeginMeasurement(<kind>)`, and each kind is distinct so no button silently
    // collapses onto Distance. Distance's one selector is the command-table
    // `DIST` row (`CommandId::Measure`), checked right after the loop: it has one
    // definition and one name, exactly like the other kinds.
    let cases: &[(&str, cad_app::MeasurementToolKind, &str)] = &[
        (
            "MEASUREPOLYLINE",
            cad_app::MeasurementToolKind::PolylineLength,
            "measure.polyline",
        ),
        (
            "MEASUREANGLE",
            cad_app::MeasurementToolKind::Angle,
            "measure.angle",
        ),
        ("AREA", cad_app::MeasurementToolKind::Area, "measure.area"),
    ];
    // Every selector is router-admitted; the UI enables it from this one
    // vocabulary (never a second list).
    let admitted = admissible_names();
    for (selector, kind, _) in cases {
        assert!(admitted.contains(selector), "{selector} not advertised");
        assert_eq!(canonical_command_name(selector), Some(*selector));
        assert_eq!(
            measurement_selector_kind(selector),
            Some(*kind),
            "{selector} maps to the wrong kind"
        );
    }
    // `DIST` is the Distance kind's selector, and it is a *command*: the
    // interaction-only table deliberately does not repeat it.
    assert!(admitted.contains(&"DIST"), "DIST not advertised");
    assert_eq!(canonical_command_name("DIST"), Some("DIST"));
    assert_eq!(measurement_selector_kind("DIST"), None);
    assert_eq!(normalize_command("DIST"), Some(cad_app::CommandId::Measure));
    let distinct: std::collections::BTreeSet<&str> = cases
        .iter()
        .map(|(_, _, key)| *key)
        .chain(std::iter::once("measure.distance"))
        .collect();
    assert_eq!(
        distinct.len(),
        4,
        "the four measurement kinds must be distinct"
    );
    // The session really starts each kind (the typed request reaches the host).
    for (selector, _, key) in cases {
        let session = fresh_session();
        session
            .command(selector)
            .unwrap_or_else(|error| panic!("{selector} refused: {error}"));
        let tool = session
            .snapshot(None, None, 0)
            .tool
            .unwrap_or_else(|| panic!("{selector} started no tool"));
        assert_eq!(&tool.key, key, "{selector} started the wrong kind");
    }
    // And so does `DIST`, through its own command-table row.
    let session = fresh_session();
    session.command("DIST").expect("DIST is admitted");
    assert_eq!(
        session.snapshot(None, None, 0).tool.unwrap().key,
        "measure.distance"
    );
}
#[test]
pub(crate) fn pan_selector_enters_modal_pan_without_a_host_error() {
    let session = fresh_session();
    // The bare `PAN` selector must not reach the payload-requiring
    // `CommandId::Pan` command (which needs a `Points` world delta and would
    // error). It starts modal pan mode exactly like the other interactive tools.
    session.command("PAN").expect("PAN is admitted");
    assert!(
        matches!(session.core.tool_snapshot(), cad_app::ToolSnapshot::Panning),
        "PAN must enter modal pan mode"
    );
    let status = session.snapshot(None, None, 0);
    assert_eq!(status.error, None, "PAN must not produce a host error");
}
#[test]
pub(crate) fn zoom_step_selectors_are_opposite_and_centred() {
    let session = fresh_session();
    let base = session
        .snapshot(None, None, 0)
        .camera
        .expect("the demo view is a 2D plan");
    // The two selectors are router-admitted and carry opposite factors.
    for selector in ["ZOOMIN", "ZOOMOUT"] {
        assert!(admissible_names().contains(&selector), "{selector}");
        assert_eq!(canonical_command_name(selector), Some(selector));
    }
    let zoom_in_factor = zoom_step_factor("ZOOMIN").expect("ZOOMIN has a factor");
    let zoom_out_factor = zoom_step_factor("ZOOMOUT").expect("ZOOMOUT has a factor");
    assert_eq!(zoom_in_factor, ZOOM_IN_FACTOR);
    assert_eq!(zoom_out_factor, ZOOM_OUT_FACTOR);
    assert!(zoom_in_factor > 1.0, "zoom in must enlarge");
    assert!(zoom_out_factor < 1.0, "zoom out must shrink");
    assert!(
        (zoom_in_factor * zoom_out_factor - 1.0).abs() < 1e-12,
        "the two steps are exact opposites"
    );

    session.command("ZOOMIN").expect("ZOOMIN is admitted");
    let zoomed_in = session
        .snapshot(None, None, 0)
        .camera
        .expect("still a 2D plan");
    // Zooming in reduces world-units-per-pixel; the centre is unchanged because
    // the step is anchored at the viewport centre.
    assert!(
        zoomed_in.scale < base.scale,
        "zoom in must reduce the scale"
    );
    assert_eq!(zoomed_in.center, base.center, "zoom is about the centre");

    session.command("ZOOMOUT").expect("ZOOMOUT is admitted");
    let zoomed_out = session
        .snapshot(None, None, 0)
        .camera
        .expect("still a 2D plan");
    assert!(
        zoomed_out.scale > zoomed_in.scale,
        "zoom out must increase the scale"
    );
    assert_eq!(zoomed_out.center, base.center, "zoom is about the centre");
    assert!(
        (zoomed_out.scale - base.scale).abs() < 1e-9,
        "opposite steps round trip"
    );
}
