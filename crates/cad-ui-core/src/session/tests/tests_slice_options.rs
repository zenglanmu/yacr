//! SLICE cutting-plane options on the session/status side (Round 60).
//!
//! The option is capture state on the live `draw.slice` tool: it changes the
//! live arity (one point for `XY`/`YZ`/`ZX`/`View`, two for `Zaxis`), is
//! projected as the additive `cad_status.tool.slicePlane` field only for a
//! non-default option, and every refusal is named (`slice.option`).
//! `Object`/`Surface` switch the capture to one entity pick and project their
//! keys too; the default `3points` capture is unchanged.

use super::super::*;
use super::test_support::*;

fn fresh_session() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}

#[test]
fn slice_plane_option_changes_the_live_arity_and_projects_on_the_status() {
    let session = fresh_session();
    session.command("SLICE").expect("SLICE starts the capture");
    let tool = session
        .snapshot(None, None, 0)
        .tool
        .expect("a capture is active");
    assert_eq!(tool.key, "draw.slice");
    assert_eq!(tool.points, 0);
    assert_eq!(
        tool.slice_plane, None,
        "the default 3points capture carries no slicePlane field"
    );

    // XY: one point on the plane (its Z coordinate is the offset).
    session
        .apply_slice_plane_option(cad_app::SlicePlane::Xy)
        .expect("XY is admitted on the live SLICE capture");
    let tool = session
        .snapshot(None, None, 0)
        .tool
        .expect("a capture is active");
    assert_eq!(tool.slice_plane.as_deref(), Some("xy"));
    session
        .capture_tool_point(0.0, 0.0, 5.0, false)
        .expect("the first XY point is captured");
    let error = session
        .capture_tool_point(0.0, 0.0, 6.0, false)
        .expect_err("XY takes exactly one point");
    assert!(error.contains("already has its 1 points"), "{error}");

    // Zaxis: the base point and the point on the normal axis.
    let session = fresh_session();
    session.command("SLICE").expect("SLICE starts the capture");
    session
        .apply_slice_plane_option(cad_app::SlicePlane::ZAxis)
        .expect("Zaxis is admitted");
    assert_eq!(
        session
            .snapshot(None, None, 0)
            .tool
            .expect("a capture is active")
            .slice_plane
            .as_deref(),
        Some("zaxis")
    );
    session
        .capture_tool_point(0.0, 0.0, 5.0, false)
        .expect("the base point is captured");
    session
        .capture_tool_point(0.0, 0.0, 9.0, false)
        .expect("the axis point is captured");
    let error = session
        .capture_tool_point(0.0, 0.0, 10.0, false)
        .expect_err("Zaxis takes exactly two points");
    assert!(error.contains("already has its 2 points"), "{error}");

    // Every supported option is projected by its machine key.
    for (plane, key) in [
        (cad_app::SlicePlane::Xy, "xy"),
        (cad_app::SlicePlane::Yz, "yz"),
        (cad_app::SlicePlane::Zx, "zx"),
        (cad_app::SlicePlane::ZAxis, "zaxis"),
        (cad_app::SlicePlane::View, "view"),
    ] {
        let session = fresh_session();
        session.command("SLICE").expect("SLICE");
        session
            .apply_slice_plane_option(plane)
            .unwrap_or_else(|error| panic!("{key}: {error}"));
        let tool = session
            .snapshot(None, None, 0)
            .tool
            .expect("a capture is active");
        assert_eq!(tool.slice_plane.as_deref(), Some(key), "{key}");
    }

    // Returning to the default removes the field again.
    let session = fresh_session();
    session.command("SLICE").expect("SLICE");
    session
        .apply_slice_plane_option(cad_app::SlicePlane::Yz)
        .expect("YZ");
    session
        .apply_slice_plane_option(cad_app::SlicePlane::ThreePoints)
        .expect("3points is the default and is accepted");
    assert_eq!(
        session
            .snapshot(None, None, 0)
            .tool
            .expect("tool")
            .slice_plane,
        None
    );
}

#[test]
fn slice_plane_option_refusals_are_named_and_leave_the_tool_untouched() {
    // No capture at all.
    let session = fresh_session();
    let error = session
        .apply_slice_plane_option(cad_app::SlicePlane::Xy)
        .expect_err("no capture is active");
    assert!(error.contains("slice.option"), "{error}");

    // Another capture: the option belongs to SLICE only.
    let session = fresh_session();
    session.command("LINE").expect("LINE starts");
    let error = session
        .apply_slice_plane_option(cad_app::SlicePlane::Xy)
        .expect_err("LINE is not a SLICE capture");
    assert!(error.contains("slice.option"), "{error}");
    assert_eq!(
        session.snapshot(None, None, 0).tool.expect("tool").key,
        "draw.line"
    );

    // After the first plane point: the capture keeps its mode and point.
    let session = fresh_session();
    session.command("SLICE").expect("SLICE");
    session
        .capture_tool_point(0.0, 0.0, 5.0, false)
        .expect("first point");
    let error = session
        .apply_slice_plane_option(cad_app::SlicePlane::Xy)
        .expect_err("too late for an option");
    assert!(error.contains("slice.option"), "{error}");
    let tool = session.snapshot(None, None, 0).tool.expect("tool");
    assert_eq!(tool.slice_plane, None);
    assert_eq!(tool.points, 1);

    // Object/Surface are accepted: the option is projected, the capture waits
    // for one entity pick, and a typed free point cannot stand in for it.
    for (plane, key) in [
        (cad_app::SlicePlane::Object, "object"),
        (cad_app::SlicePlane::Surface, "surface"),
    ] {
        let session = fresh_session();
        session.command("SLICE").expect("SLICE");
        session
            .apply_slice_plane_option(plane)
            .unwrap_or_else(|error| panic!("{key}: {error}"));
        let tool = session.snapshot(None, None, 0).tool.expect("tool");
        assert_eq!(tool.slice_plane.as_deref(), Some(key), "{key}");
        assert_eq!(tool.points, 0, "{key}");
        assert!(!tool.ready, "{key}");
        let error = session
            .capture_tool_point(0.0, 0.0, 5.0, false)
            .expect_err("a picked plane takes an entity pick, not a typed point");
        assert!(
            error.contains("captures entity picks, not free points"),
            "{key}: {error}"
        );
        let tool = session.snapshot(None, None, 0).tool.expect("tool");
        assert_eq!(tool.slice_plane.as_deref(), Some(key), "{key}");
        assert_eq!(tool.points, 0, "{key}");
    }
}
