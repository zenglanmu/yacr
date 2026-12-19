//! Polar-tracking `SETVAR` contracts: the six session tokens, the `ORTHO`
//! exclusion and the live tracking projection.
//!
//! Split out of `utility_arguments.rs` so both files stay inside the code-size
//! gate; the fixtures come from the same shared test module.

use super::super::super::*;
use super::super::test_support::*;

fn fresh_session() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}

fn drawing(session: &CadSession) -> std::sync::Arc<cad_db::DrawingDatabase> {
    session
        .core
        .controller
        .borrow()
        .drawing()
        .expect("a drawing is open")
}

#[test]
fn setvar_polar_tokens_write_the_session_and_project_the_polar_block() {
    let session = fresh_session();
    let before = drawing(&session).revision();
    // The documented initial values of the six registry-style tokens.
    let status = session.snapshot(None, None, 0);
    assert_eq!(status.polar.autosnap, 63);
    assert_eq!(status.polar.increment_degrees, 90.0);
    assert!(status.polar.additional_angles.is_empty());
    assert_eq!(status.polar.mode, 0);
    assert_eq!(status.polar.distance, 0.0);
    assert_eq!(status.polar.snap_type, 0);
    assert!(
        status.polar_tracking.is_none(),
        "no capture cursor means no tracking vector, never a fabricated one"
    );
    let wire = serde_json::to_value(&status).expect("status serializes");
    assert_eq!(wire["polar"]["autosnap"], 63);
    assert_eq!(wire["polar"]["incrementDegrees"], 90.0);
    assert_eq!(wire["polar"]["additionalAngles"], serde_json::json!([]));
    assert_eq!(wire["polar"]["mode"], 0);
    assert_eq!(wire["polar"]["distance"], 0.0);
    assert_eq!(wire["polar"]["snapType"], 0);
    assert!(
        wire.get("polarTracking").is_none(),
        "an absent hint is omitted, not serialized as null"
    );

    // Report form: all six names are in the modelled closed set.
    for name in [
        "AUTOSNAP",
        "POLARANG",
        "POLARADDANG",
        "POLARMODE",
        "POLARDIST",
        "SNAPTYPE",
    ] {
        session
            .command(&format!("SETVAR {name}"))
            .unwrap_or_else(|error| panic!("SETVAR {name} report: {error}"));
    }

    // Write form: each one is a session-only write.
    session
        .command("SETVAR AUTOSNAP 55")
        .expect("polar bit off");
    assert_eq!(session.snapshot(None, None, 0).polar.autosnap, 55);
    assert!(!session.core.controller.borrow().polar_tracking_enabled());
    session
        .command("SETVAR POLARANG 45")
        .expect("a 45 degree increment");
    assert_eq!(
        session.snapshot(None, None, 0).polar.increment_degrees,
        45.0
    );
    session
        .command("SETVAR POLARADDANG 45;135")
        .expect("two additional angles");
    assert_eq!(
        session.snapshot(None, None, 0).polar.additional_angles,
        vec![45.0, 135.0]
    );
    session
        .command("SETVAR POLARMODE 5")
        .expect("relative measurement plus the additional angles");
    assert_eq!(session.snapshot(None, None, 0).polar.mode, 5);
    session
        .command("SETVAR POLARDIST 2.5")
        .expect("a PolarSnap distance");
    assert_eq!(session.snapshot(None, None, 0).polar.distance, 2.5);
    session
        .command("SETVAR SNAPTYPE 1")
        .expect("PolarSnap style");
    assert_eq!(session.snapshot(None, None, 0).polar.snap_type, 1);
    assert_eq!(drawing(&session).revision(), before, "no drawing write");
    // `POLARADDANG` clears through the `""` spelling of the empty list.
    session
        .command("SETVAR POLARADDANG \"\"")
        .expect("clearing the list is admitted");
    assert!(session
        .snapshot(None, None, 0)
        .polar
        .additional_angles
        .is_empty());

    // Every invalid form is refused by a stable named reason and changes
    // nothing.
    session
        .command("SETVAR POLARANG 30")
        .expect("restore a valid increment");
    for (line, needle) in [
        ("SETVAR AUTOSNAP 64", "setvar.invalid_value: AUTOSNAP"),
        ("SETVAR AUTOSNAP ON", "setvar.invalid_value: AUTOSNAP"),
        ("SETVAR POLARANG 0", "setvar.invalid_value: POLARANG"),
        ("SETVAR POLARANG 360", "setvar.invalid_value: POLARANG"),
        ("SETVAR POLARANG 4e1", "setvar.invalid_value: POLARANG"),
        (
            "SETVAR POLARADDANG 45;",
            "setvar.invalid_value: POLARADDANG",
        ),
        (
            "SETVAR POLARADDANG 360",
            "setvar.invalid_value: POLARADDANG",
        ),
        ("SETVAR POLARMODE 16", "setvar.invalid_value: POLARMODE"),
        ("SETVAR POLARDIST -1", "setvar.invalid_value: POLARDIST"),
        ("SETVAR SNAPTYPE 2", "setvar.invalid_value: SNAPTYPE"),
    ] {
        let error = session.command(line).unwrap_err();
        assert!(error.contains(needle), "{line}: {error}");
    }
    assert_eq!(
        session.snapshot(None, None, 0).polar.increment_degrees,
        30.0,
        "refusals never change the stored value"
    );
    assert_eq!(drawing(&session).revision(), before);
}

#[test]
fn setvar_autosnap_respects_the_ortho_exclusion_both_ways() {
    let session = fresh_session();
    session.command("SETVAR ORTHO ON").expect("ORTHO on");
    assert!(session.core.controller.borrow().ortho_enabled());
    assert!(!session.core.controller.borrow().polar_tracking_enabled());

    // Turning the polar bit on clears ORTHO: the two constraints never both
    // claim the next point entry.
    session
        .command("SETVAR AUTOSNAP 63")
        .expect("polar tracking on");
    assert!(session.core.controller.borrow().polar_tracking_enabled());
    assert!(!session.core.controller.borrow().ortho_enabled());

    session.command("SETVAR ORTHO ON").expect("ORTHO on again");
    assert!(session.core.controller.borrow().ortho_enabled());
    assert!(
        !session.core.controller.borrow().polar_tracking_enabled(),
        "enabling ORTHO cleared the AUTOSNAP polar bit"
    );
    assert_eq!(
        session.snapshot(None, None, 0).polar.autosnap & 8,
        0,
        "the wire reports the cleared bit"
    );
}

#[test]
fn the_polar_tracking_hint_projects_the_live_preview_vector() {
    let session = fresh_session();
    let controller = || session.core.controller.borrow_mut();
    {
        let mut controller = controller();
        controller.set_snap_enabled(false);
        controller
            .begin_draw_tool(cad_app::DrawToolKind::Line)
            .unwrap();
    }
    controller()
        .capture_tool_point(cad_domain::Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        })
        .unwrap();
    controller().set_polar_tracking_enabled(true);
    // 10 right / 0.6 up (3.4°) is inside the 5 degree band of the 0 degree ray.
    controller()
        .move_tool_cursor(cad_domain::Point3 {
            x: 10.0,
            y: 0.6,
            z: 0.0,
        })
        .unwrap();
    let status = session.snapshot(None, None, 0);
    let hint = status.polar_tracking.expect("the cursor is on a ray");
    assert!((hint.angle_degrees - 0.0).abs() < 1e-9);
    assert!((hint.distance - 10.0).abs() < 1e-9);
    let wire = serde_json::to_value(&status).expect("status serializes");
    assert_eq!(wire["polarTracking"]["angleDegrees"], 0.0);
    assert_eq!(wire["polarTracking"]["distance"], 10.0);

    // Away from the band the hint is absent again (never a stale vector).
    controller()
        .move_tool_cursor(cad_domain::Point3 {
            x: 10.0,
            y: 10.0,
            z: 0.0,
        })
        .unwrap();
    assert!(session.snapshot(None, None, 0).polar_tracking.is_none());
}
