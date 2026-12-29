//! Round-6 work-plane contracts: `WORKPLANESET` and `WORKPLANESHOW`.
//!
//! `WORKPLANESET` sets the active viewport's authoritative `work_plane` to a
//! world-axis-aligned plane (Z/X/Y with the pinned origin and orthonormal U/V
//! basis); `WORKPLANESHOW` flips the session-only grid visibility flag that
//! `cad_status.ucs.workPlaneVisible` projects. Both are session/view state:
//! no entity change, no revision bump and no undo step. Invalid input changes
//! nothing. Both commands are Viewer-legal.

#![allow(unused_imports, unused_macros)]
use super::bim_r1_foundation::{app, drawing, entity_count, execute, same_point, undo_depth};
use super::*;
use cad_domain::{Point3, WorkPlane};

fn set_payload(axis: &str, offset: f64) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::WorkPlaneSet(WorkPlaneSetInput {
        axis: axis.to_string(),
        offset,
    }))
}

fn show_payload(mode: WorkPlaneShowInput) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::WorkPlaneShow(mode))
}

fn view_plane(app: &Application) -> WorkPlane {
    app.workspace.viewports[&ViewportId(1)].work_plane
}

fn diagnostic<'a>(outcome: &'a CommandOutcome, code: &str) -> &'a Diagnostic {
    outcome
        .diagnostics
        .iter()
        .find(|row| row.code == code)
        .unwrap_or_else(|| panic!("missing {code}"))
}

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

#[test]
fn workplaneset_sets_each_axis_plane_with_origin_and_basis_and_no_drawing_writes() {
    let (mut app, mut session) = app();
    let revision_before = drawing(&app).revision();
    let entities_before = entity_count(&app);
    let undo_before = undo_depth(&app);
    let cases = [
        (
            "Z",
            12.5,
            p(0.0, 0.0, 12.5),
            p(1.0, 0.0, 0.0),
            p(0.0, 1.0, 0.0),
            p(0.0, 0.0, 1.0),
        ),
        (
            "x",
            -3.0,
            p(-3.0, 0.0, 0.0),
            p(0.0, 1.0, 0.0),
            p(0.0, 0.0, 1.0),
            p(1.0, 0.0, 0.0),
        ),
        (
            "Y",
            7.25,
            p(0.0, 7.25, 0.0),
            p(1.0, 0.0, 0.0),
            p(0.0, 0.0, 1.0),
            p(0.0, -1.0, 0.0),
        ),
    ];
    for (axis, offset, origin, u, v, normal) in cases {
        let outcome = execute(
            &mut app,
            &mut session,
            CommandId::WorkPlaneSet,
            set_payload(axis, offset),
        )
        .expect("WORKPLANESET is admitted");
        assert!(
            outcome.changes.is_none(),
            "WORKPLANESET writes no entity change"
        );
        assert!(
            outcome.objects.is_empty(),
            "WORKPLANESET returns no objects"
        );
        let row = diagnostic(&outcome, "workplaneset.applied");
        let upper = axis.to_ascii_uppercase();
        assert!(
            row.message.contains(&format!("axis {upper}")),
            "the diagnostic names the axis: {}",
            row.message
        );
        assert!(
            row.message.contains(&format!("offset {offset:.6}")),
            "the diagnostic names the offset: {}",
            row.message
        );
        assert!(
            row.message.contains("U ("),
            "the diagnostic carries U: {}",
            row.message
        );
        assert!(
            row.message.contains("V ("),
            "the diagnostic carries V: {}",
            row.message
        );
        assert!(
            row.message.contains("N ("),
            "the diagnostic carries N: {}",
            row.message
        );

        let plane = view_plane(&app);
        assert!(same_point(plane.origin, origin), "{upper} origin");
        assert!(same_point(plane.u, u), "{upper} U");
        assert!(same_point(plane.v, v), "{upper} V");
        let reported_normal = plane.normal().expect("a valid axis plane normal");
        assert!(same_point(reported_normal, normal), "{upper} U x V");
        // Right-handedness is explicit: U x V equals the reported normal (for
        // the Y plane that is -Y by design).
        plane.validate().expect("the axis plane is orthonormal");

        assert_eq!(
            drawing(&app).revision(),
            revision_before,
            "no revision bump"
        );
        assert_eq!(entity_count(&app), entities_before, "no new entity");
        assert_eq!(undo_depth(&app), undo_before, "no undo step");
    }
    assert_eq!(session.ucs.current_name(), "*UNNAMED*");

    // A plane that coincides with named/World metadata updates the display
    // name, while the authoritative work plane remains the viewport field.
    execute(
        &mut app,
        &mut session,
        CommandId::WorkPlaneSet,
        set_payload("Z", 0.0),
    )
    .expect("WORKPLANESET Z 0");
    assert_eq!(session.ucs.current_name(), "World");
    assert!(view_plane(&app).is_world_xy());
    assert_eq!(drawing(&app).revision(), revision_before);
    assert_eq!(entity_count(&app), entities_before);
    assert_eq!(undo_depth(&app), undo_before);
}

#[test]
fn workplaneset_refuses_invalid_arguments_with_zero_changes() {
    let (mut app, mut session) = app();
    execute(
        &mut app,
        &mut session,
        CommandId::WorkPlaneSet,
        set_payload("Z", 4.0),
    )
    .expect("a baseline work plane");
    let baseline = view_plane(&app);
    let revision_before = drawing(&app).revision();
    let entities_before = entity_count(&app);
    let undo_before = undo_depth(&app);
    let name_before = session.ucs.current_name().to_string();

    for axis in ["", "Q", "XY", "X Y"] {
        let error = execute(
            &mut app,
            &mut session,
            CommandId::WorkPlaneSet,
            set_payload(axis, 2.0),
        )
        .expect_err("an unknown axis must be refused");
        let text = format!("{error:?}");
        assert!(
            text.contains("workplaneset.argument"),
            "axis {axis:?}: {text}"
        );
        assert_eq!(view_plane(&app), baseline, "axis {axis:?} moved the plane");
        assert_eq!(session.ucs.current_name(), name_before);
        assert_eq!(drawing(&app).revision(), revision_before);
        assert_eq!(entity_count(&app), entities_before);
        assert_eq!(undo_depth(&app), undo_before);
    }
    for offset in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let error = execute(
            &mut app,
            &mut session,
            CommandId::WorkPlaneSet,
            set_payload("X", offset),
        )
        .expect_err("a non-finite offset must be refused");
        let text = format!("{error:?}");
        assert!(
            text.contains("workplaneset.offset"),
            "offset {offset}: {text}"
        );
        assert_eq!(
            view_plane(&app),
            baseline,
            "offset {offset} moved the plane"
        );
        assert_eq!(session.ucs.current_name(), name_before);
        assert_eq!(drawing(&app).revision(), revision_before);
        assert_eq!(entity_count(&app), entities_before);
        assert_eq!(undo_depth(&app), undo_before);
    }
    // A wrong payload type is an argument refusal, not a panic or a write.
    let error = execute(
        &mut app,
        &mut session,
        CommandId::WorkPlaneSet,
        CommandPayload::None,
    )
    .expect_err("WORKPLANESET needs its typed payload");
    assert!(format!("{error:?}").contains("workplaneset.argument"));
    assert_eq!(view_plane(&app), baseline);
    assert_eq!(drawing(&app).revision(), revision_before);

    // An unknown viewport is refused before any state change.
    let error = app
        .execute(
            &mut session,
            Command {
                schema_version: 1,
                id: CommandId::WorkPlaneSet,
                document: DocumentId(1),
                viewport: ViewportId(99),
                payload: set_payload("X", 1.0),
            },
        )
        .expect_err("an unknown viewport must be refused");
    assert!(format!("{error:?}").contains("unknown viewport"));
    assert_eq!(view_plane(&app), baseline);
    assert_eq!(drawing(&app).revision(), revision_before);
    assert_eq!(entity_count(&app), entities_before);
    assert_eq!(undo_depth(&app), undo_before);
}

#[test]
fn workplaneshow_bare_on_off_toggle_drive_the_session_flag_without_drawing_writes() {
    let (mut app, mut session) = app();
    let revision_before = drawing(&app).revision();
    let entities_before = entity_count(&app);
    let undo_before = undo_depth(&app);
    assert!(!session.view_extras.work_plane_visible());

    // Bare = toggle: off -> on.
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::WorkPlaneShow,
        CommandPayload::None,
    )
    .expect("bare WORKPLANESHOW toggles");
    assert!(outcome.changes.is_none());
    assert!(session.view_extras.work_plane_visible());
    let row = diagnostic(&outcome, "workplaneshow.applied");
    assert!(
        row.message.contains("ON"),
        "the diagnostic reports ON: {}",
        row.message
    );

    // Bare again: on -> off.
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::WorkPlaneShow,
        CommandPayload::None,
    )
    .expect("bare WORKPLANESHOW toggles back");
    assert!(!session.view_extras.work_plane_visible());
    let row = diagnostic(&outcome, "workplaneshow.applied");
    assert!(
        row.message.contains("OFF"),
        "the diagnostic reports OFF: {}",
        row.message
    );

    // Explicit ON/OFF/TOGGLE.
    for (mode, expected, label) in [
        (WorkPlaneShowInput::On, true, "ON"),
        (WorkPlaneShowInput::On, true, "ON"),
        (WorkPlaneShowInput::Off, false, "OFF"),
        (WorkPlaneShowInput::Off, false, "OFF"),
        (WorkPlaneShowInput::Toggle, true, "ON"),
        (WorkPlaneShowInput::Toggle, false, "OFF"),
    ] {
        let outcome = execute(
            &mut app,
            &mut session,
            CommandId::WorkPlaneShow,
            show_payload(mode),
        )
        .expect("WORKPLANESHOW is admitted");
        assert_eq!(session.view_extras.work_plane_visible(), expected);
        let row = diagnostic(&outcome, "workplaneshow.applied");
        assert!(
            row.message.contains(label),
            "the diagnostic reports {label}: {}",
            row.message
        );
        assert!(outcome.changes.is_none());
    }

    // A wrong payload is an argument refusal with zero state change.
    let flag_before = session.view_extras.work_plane_visible();
    let error = execute(
        &mut app,
        &mut session,
        CommandId::WorkPlaneShow,
        set_payload("X", 1.0),
    )
    .expect_err("a non-WORKPLANESHOW payload must be refused");
    assert!(format!("{error:?}").contains("workplaneshow.argument"));
    assert_eq!(session.view_extras.work_plane_visible(), flag_before);
    assert_eq!(view_plane(&app), WorkPlane::world_xy(0.0));

    assert_eq!(
        drawing(&app).revision(),
        revision_before,
        "WORKPLANESHOW writes nothing"
    );
    assert_eq!(entity_count(&app), entities_before);
    assert_eq!(undo_depth(&app), undo_before);
}

#[test]
fn work_plane_commands_are_viewer_legal() {
    let (mut app, mut session) = app();
    session.switch_mode(AppMode::Viewer).expect("Viewer mode");
    execute(
        &mut app,
        &mut session,
        CommandId::WorkPlaneSet,
        set_payload("X", 2.0),
    )
    .expect("WORKPLANESET is session/view state, legal in Viewer mode");
    assert!(same_point(view_plane(&app).origin, p(2.0, 0.0, 0.0)));
    execute(
        &mut app,
        &mut session,
        CommandId::WorkPlaneShow,
        show_payload(WorkPlaneShowInput::On),
    )
    .expect("WORKPLANESHOW is session state, legal in Viewer mode");
    assert!(session.view_extras.work_plane_visible());
}
