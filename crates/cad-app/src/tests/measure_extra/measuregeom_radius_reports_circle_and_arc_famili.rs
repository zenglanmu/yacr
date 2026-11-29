#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn measuregeom_radius_reports_circle_and_arc_families() {
    let (mut app, mut session) = app_with_objects();
    let before = revision(&app);
    assert!(!CommandId::MeasureGeom.requires_work_mode());
    select(&mut app, &mut session, &[CIRCLE_R2]).unwrap();
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::MeasureGeom,
        CommandPayload::MeasureGeom(MeasureGeomOption::Radius),
    )
    .expect("a circle has a radius report");
    let circle = diagnostic_text(&outcome, "measuregeom.radius");
    assert!(
        circle.contains("centre=(0.000000, 0.000000, 0.000000)"),
        "{circle}"
    );
    assert!(circle.contains("radius=2.000000"), "{circle}");
    assert!(circle.contains("diameter=4.000000"), "{circle}");
    assert!(circle.contains("circumference=12.566371"), "{circle}");
    assert!(!circle.contains("arc_length"), "{circle}");
    assert_no_write(&app, &session, before);

    select(&mut app, &mut session, &[ARC]).unwrap();
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::MeasureGeom,
        CommandPayload::MeasureGeom(MeasureGeomOption::Radius),
    )
    .expect("an arc has a radius report");
    let arc = diagnostic_text(&outcome, "measuregeom.radius");
    assert!(arc.contains("radius=4.000000"), "{arc}");
    // A quarter arc of r = 4 has length 2*pi.
    assert!(arc.contains("arc_length=6.283185"), "{arc}");
    assert_no_write(&app, &session, before);
}
#[test]
pub(crate) fn measuregeom_radius_is_viewer_legal_and_writes_nothing() {
    let (mut app, _) = app_with_objects();
    let mut session = SessionState::new(DocumentId(1), AppMode::Viewer);
    let before = revision(&app);
    select(&mut app, &mut session, &[CIRCLE_R2]).unwrap();
    execute(
        &mut app,
        &mut session,
        CommandId::MeasureGeom,
        CommandPayload::MeasureGeom(MeasureGeomOption::Radius),
    )
    .expect("MEASUREGEOM RADIUS is a read-only report and Viewer-legal");
    assert_no_write(&app, &session, before);
}
#[test]
pub(crate) fn measuregeom_radius_refuses_empty_multiple_and_wrong_kinds() {
    let (mut app, mut session) = app_with_objects();
    let empty = execute(
        &mut app,
        &mut session,
        CommandId::MeasureGeom,
        CommandPayload::MeasureGeom(MeasureGeomOption::Radius),
    )
    .expect_err("an empty selection is refused");
    assert!(
        format!("{empty:?}").contains("measuregeom.radius.selection_empty"),
        "{empty:?}"
    );

    select(&mut app, &mut session, &[CIRCLE_R2, ARC]).unwrap();
    let multiple = execute(
        &mut app,
        &mut session,
        CommandId::MeasureGeom,
        CommandPayload::MeasureGeom(MeasureGeomOption::Radius),
    )
    .expect_err("two objects are refused");
    assert!(
        format!("{multiple:?}").contains("measuregeom.radius.selection_multiple"),
        "{multiple:?}"
    );

    select(&mut app, &mut session, &[RECT_3X4]).unwrap();
    let wrong = execute(
        &mut app,
        &mut session,
        CommandId::MeasureGeom,
        CommandPayload::MeasureGeom(MeasureGeomOption::Radius),
    )
    .expect_err("a polyline has no radius");
    assert!(
        format!("{wrong:?}").contains("measuregeom.radius.not_arc_circle"),
        "{wrong:?}"
    );
}
#[test]
pub(crate) fn measuregeom_volume_without_a_body_and_bare_options_are_named_refusals() {
    // The volume measurement itself is exercised against the fake exact-body
    // kernel in `drawing::massprop_solid`; here the empty selection is pinned.
    let (mut app, mut session) = app_with_objects();
    let volume = execute(
        &mut app,
        &mut session,
        CommandId::MeasureGeom,
        CommandPayload::MeasureGeom(MeasureGeomOption::Volume),
    )
    .expect_err("an empty selection is refused");
    assert!(
        format!("{volume:?}").contains("measuregeom.volume.selection_empty"),
        "{volume:?}"
    );

    let bare = execute(
        &mut app,
        &mut session,
        CommandId::MeasureGeom,
        CommandPayload::None,
    )
    .expect_err("a bare MEASUREGEOM needs an option");
    assert!(
        format!("{bare:?}").contains("measuregeom.needs_option"),
        "{bare:?}"
    );

    // The four tool options are routed by the session, not by a command payload;
    // a direct command-layer call is refused by name instead of starting a tool
    // from the wrong layer.
    let tool_payload = execute(
        &mut app,
        &mut session,
        CommandId::MeasureGeom,
        CommandPayload::MeasureGeom(MeasureGeomOption::Distance),
    )
    .expect_err("DISTANCE starts the session tool, not a command report");
    assert!(
        format!("{tool_payload:?}").contains("measuregeom.invalid_payload"),
        "{tool_payload:?}"
    );
    assert_eq!(session.tool_snapshot(), ToolSnapshot::Idle);
    assert!(!app.can_undo(&session.document));
}
#[test]
pub(crate) fn measuregeom_radius_completes_the_arc_family() {
    let (mut app, mut session) = app_with_objects();
    let before = revision(&app);

    select(&mut app, &mut session, &[ARC]).unwrap();
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::MeasureGeom,
        CommandPayload::MeasureGeom(MeasureGeomOption::Radius),
    )
    .expect("an arc reports its radius family");
    let arc = diagnostic_text(&outcome, "measuregeom.radius");
    // A quarter arc of r = 4: sweep 90 degrees, chord 2*4*sin(45) = 5.656854.
    assert!(arc.contains("sweep_deg=90.000000"), "{arc}");
    assert!(arc.contains("chord=5.656854"), "{arc}");
    assert!(
        !arc.contains("area="),
        "an arc encloses no area, so none is printed: {arc}"
    );
    assert_no_write(&app, &session, before);

    let (mut app, mut session) = app_with_objects();
    select(&mut app, &mut session, &[CIRCLE_R2]).unwrap();
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::MeasureGeom,
        CommandPayload::MeasureGeom(MeasureGeomOption::Radius),
    )
    .expect("a circle reports its radius family");
    let circle = diagnostic_text(&outcome, "measuregeom.radius");
    assert!(circle.contains("area=12.566371"), "{circle}");
}
