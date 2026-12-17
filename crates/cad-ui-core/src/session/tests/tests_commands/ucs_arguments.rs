//! Typed `UCS`, `UCSMAN`, `PLAN` and `UCSICON` lines, plus the status
//! projection and UCS-aware typed tool input.
//!
//! These pin the textual grammars, the selector admission, the end-to-end
//! dispatch through a fresh session, the malformed-line refusals (before any
//! dispatch, changing nothing) and the additive `cad_status.ucs` block.

use super::super::super::*;
use super::super::test_support::*;
use cad_app::{ExtendedCommandId, PlanCommand, UcsCommand, UcsIconCommand};
use cad_domain::{Point3, WorldAxis};

fn fresh_session() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}

fn assert_vec_close(actual: [f64; 3], expected: [f64; 3]) {
    for (a, e) in actual.iter().zip(expected) {
        assert!(
            (a - e).abs() <= 1e-9,
            "expected {expected:?}, got {actual:?}"
        );
    }
}

fn assert_point_close(actual: Point3, expected: Point3) {
    assert!(
        (actual.x - expected.x).abs() <= 1e-9
            && (actual.y - expected.y).abs() <= 1e-9
            && (actual.z - expected.z).abs() <= 1e-9,
        "expected {expected:?}, got {actual:?}"
    );
}

fn ucs_status(session: &CadSession) -> Option<CadUcs> {
    session.snapshot(None, None, 0).ucs
}

#[test]
fn ucs_grammar_admits_every_documented_option() {
    assert_eq!(parse_ucs_argument("WORLD"), Some(UcsCommand::World));
    assert_eq!(parse_ucs_argument(" w "), Some(UcsCommand::World));

    assert_eq!(
        parse_ucs_argument("ORIGIN 1 -2.5 3"),
        Some(UcsCommand::Origin(Point3 {
            x: 1.0,
            y: -2.5,
            z: 3.0,
        }))
    );
    assert_eq!(
        parse_ucs_argument("o -1 +2"),
        Some(UcsCommand::Origin(Point3 {
            x: -1.0,
            y: 2.0,
            z: 0.0,
        }))
    );

    assert_eq!(
        parse_ucs_argument("3POINT 0 0 0 1 0 0 0 1 0"),
        Some(UcsCommand::ThreePoint {
            origin: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            x_point: Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
            y_point: Point3 {
                x: 0.0,
                y: 1.0,
                z: 0.0,
            },
        })
    );
    assert!(parse_ucs_argument("3 1 2 3 4 5 6 7 8 9").is_some());

    assert_eq!(
        parse_ucs_argument("X 90"),
        Some(UcsCommand::Rotate {
            axis: WorldAxis::X,
            degrees: 90.0,
        })
    );
    assert_eq!(
        parse_ucs_argument("y -45.5"),
        Some(UcsCommand::Rotate {
            axis: WorldAxis::Y,
            degrees: -45.5,
        })
    );
    assert_eq!(
        parse_ucs_argument("Z +180"),
        Some(UcsCommand::Rotate {
            axis: WorldAxis::Z,
            degrees: 180.0,
        })
    );

    assert_eq!(
        parse_ucs_argument("SAVE Wall North"),
        Some(UcsCommand::Save("Wall North".into()))
    );
    assert_eq!(
        parse_ucs_argument("s Wall"),
        Some(UcsCommand::Save("Wall".into()))
    );
    assert_eq!(
        parse_ucs_argument("RESTORE Wall North"),
        Some(UcsCommand::Restore("Wall North".into()))
    );
    assert_eq!(
        parse_ucs_argument("r Wall"),
        Some(UcsCommand::Restore("Wall".into()))
    );
    assert_eq!(
        parse_ucs_argument("DELETE Wall North"),
        Some(UcsCommand::Delete("Wall North".into()))
    );
    assert_eq!(
        parse_ucs_argument("D Wall"),
        Some(UcsCommand::Delete("Wall".into()))
    );
    assert_eq!(
        parse_ucs_argument("DEL Wall"),
        Some(UcsCommand::Delete("Wall".into()))
    );
    assert_eq!(parse_ucs_argument("LIST"), Some(UcsCommand::List));
    assert_eq!(parse_ucs_argument("?"), Some(UcsCommand::List));
    assert_eq!(parse_ucs_argument("PREVIOUS"), Some(UcsCommand::Previous));
    assert_eq!(parse_ucs_argument("p"), Some(UcsCommand::Previous));

    for refused in [
        "",
        "BOGUS",
        "WORLD extra",
        "ORIGIN",
        "ORIGIN 1",
        "ORIGIN 1 2 3 4",
        "ORIGIN 1 x",
        "ORIGIN NaN 0",
        "ORIGIN 1e3 0",
        "3POINT 0 0 0 1 0 0 0 1",
        "X",
        "X 90 10",
        "X NaN",
        "X 1e2",
        "SAVE",
        "SAVE   ",
        "RESTORE",
        "DELETE",
        "DEL",
        "LIST extra",
        "PREVIOUS extra",
    ] {
        assert_eq!(parse_ucs_argument(refused), None, "{refused:?}");
    }
}

#[test]
fn ucsman_plan_and_ucsicon_grammars_are_narrow() {
    assert_eq!(parse_ucsman_argument("LIST"), Some(UcsCommand::List));
    assert_eq!(parse_ucsman_argument("?"), Some(UcsCommand::List));
    assert_eq!(
        parse_ucsman_argument("RESTORE Wall"),
        Some(UcsCommand::Restore("Wall".into()))
    );
    assert_eq!(
        parse_ucsman_argument("r Wall North"),
        Some(UcsCommand::Restore("Wall North".into()))
    );
    assert_eq!(
        parse_ucsman_argument("DELETE Wall"),
        Some(UcsCommand::Delete("Wall".into()))
    );
    assert_eq!(
        parse_ucsman_argument("D Wall"),
        Some(UcsCommand::Delete("Wall".into()))
    );
    assert_eq!(
        parse_ucsman_argument("DEL Wall"),
        Some(UcsCommand::Delete("Wall".into()))
    );
    for refused in ["", "SAVE Wall", "WORLD", "RESTORE", "DELETE", "LIST extra"] {
        assert_eq!(parse_ucsman_argument(refused), None, "{refused:?}");
    }

    assert_eq!(parse_plan_argument("CURRENT"), Some(PlanCommand::Current));
    assert_eq!(parse_plan_argument("C"), Some(PlanCommand::Current));
    assert_eq!(parse_plan_argument("UCS"), Some(PlanCommand::Current));
    assert_eq!(parse_plan_argument("u"), Some(PlanCommand::Current));
    assert_eq!(parse_plan_argument("WORLD"), Some(PlanCommand::World));
    assert_eq!(parse_plan_argument("w"), Some(PlanCommand::World));
    for refused in ["", "CURRENT extra", "TOP", "C W", "UCS UP"] {
        assert_eq!(parse_plan_argument(refused), None, "{refused:?}");
    }

    assert_eq!(parse_ucsicon_argument("ON"), Some(UcsIconCommand::On));
    assert_eq!(parse_ucsicon_argument("off"), Some(UcsIconCommand::Off));
    assert_eq!(
        parse_ucsicon_argument("TOGGLE"),
        Some(UcsIconCommand::Toggle)
    );
    assert_eq!(parse_ucsicon_argument("t"), Some(UcsIconCommand::Toggle));
    for refused in ["", "ON extra", "YES", "1"] {
        assert_eq!(parse_ucsicon_argument(refused), None, "{refused:?}");
    }
}

#[test]
fn all_four_selectors_are_admitted_as_typed_arguments_only() {
    for selector in [
        UCS_SELECTOR,
        UCSMAN_SELECTOR,
        PLAN_SELECTOR,
        UCSICON_SELECTOR,
    ] {
        assert!(
            ARGUMENT_SELECTORS.contains(&selector),
            "{selector} must be an admitted argument selector"
        );
        assert!(
            canonical_command_name(selector).is_some(),
            "{selector} must stay a canonical command name"
        );
        assert_eq!(
            typed_command_argument(selector),
            None,
            "a bare {selector} keeps the name-only dispatch"
        );
    }
    assert_eq!(typed_command_argument("UCS Z 90"), Some(("UCS", "Z 90")));
    assert_eq!(
        typed_command_argument("UCSMAN LIST"),
        Some(("UCSMAN", "LIST"))
    );
    assert_eq!(
        typed_command_argument("PLAN WORLD"),
        Some(("PLAN", "WORLD"))
    );
    assert_eq!(
        typed_command_argument("UCSICON ON"),
        Some(("UCSICON", "ON"))
    );
    assert_eq!(
        command_name(CommandId::Extended(ExtendedCommandId::Ucs)),
        Some("UCS")
    );
    assert_eq!(
        command_name(CommandId::Extended(ExtendedCommandId::UcsMan)),
        Some("UCSMAN")
    );
    assert_eq!(command_name(CommandId::PlanView), Some("PLAN"));
    assert_eq!(
        command_name(CommandId::Extended(ExtendedCommandId::UcsIcon)),
        Some("UCSICON")
    );
}

#[test]
fn typed_ucs_commands_drive_the_plane_named_table_and_icon() {
    let session = fresh_session();
    let initial = ucs_status(&session).expect("a document has an active UCS");
    assert_eq!(initial.name, "World");
    assert_vec_close(initial.origin, [0.0, 0.0, 0.0]);
    assert_vec_close(initial.x_axis, [1.0, 0.0, 0.0]);
    assert_vec_close(initial.y_axis, [0.0, 1.0, 0.0]);
    assert_vec_close(initial.z_axis, [0.0, 0.0, 1.0]);
    assert!(!initial.icon_visible);

    session.command("UCS Z 90").expect("UCS Z 90 is admitted");
    let rotated = ucs_status(&session).expect("still an active UCS");
    assert_vec_close(rotated.x_axis, [0.0, 1.0, 0.0]);
    assert_vec_close(rotated.y_axis, [-1.0, 0.0, 0.0]);
    assert_vec_close(rotated.z_axis, [0.0, 0.0, 1.0]);
    assert_eq!(rotated.name, "*UNNAMED*");

    // `UCS ORIGIN` translates in the current UCS basis, including local Z.
    session
        .command("UCS ORIGIN 1 2 3")
        .expect("UCS ORIGIN is admitted");
    let moved = ucs_status(&session).expect("still an active UCS");
    assert_vec_close(moved.origin, [-2.0, 1.0, 3.0]);

    session
        .command("UCS PREVIOUS")
        .expect("UCS PREVIOUS restores the previous plane");
    let previous = ucs_status(&session).expect("still an active UCS");
    assert_vec_close(previous.origin, [0.0, 0.0, 0.0]);
    assert_vec_close(previous.x_axis, [0.0, 1.0, 0.0]);
    assert_vec_close(previous.y_axis, [-1.0, 0.0, 0.0]);

    session
        .command("UCS 3POINT 0 0 0 0 1 0 0 0 1")
        .expect("UCS 3POINT is admitted");
    let three_point = ucs_status(&session).expect("still an active UCS");
    assert_vec_close(three_point.origin, [0.0, 0.0, 0.0]);
    assert_vec_close(three_point.x_axis, [0.0, 1.0, 0.0]);
    assert_vec_close(three_point.y_axis, [0.0, 0.0, 1.0]);
    assert_vec_close(three_point.z_axis, [1.0, 0.0, 0.0]);

    session
        .command("UCS SAVE Wall")
        .expect("UCS SAVE is admitted");
    assert_eq!(
        ucs_status(&session).expect("still an active UCS").name,
        "Wall"
    );
    session.command("UCS LIST").expect("UCS LIST is admitted");
    session
        .command("UCSMAN LIST")
        .expect("UCSMAN LIST is admitted");

    session.command("UCS WORLD").expect("UCS WORLD is admitted");
    let world = ucs_status(&session).expect("still an active UCS");
    assert_eq!(world.name, "World");
    assert_vec_close(world.x_axis, [1.0, 0.0, 0.0]);
    assert_vec_close(world.y_axis, [0.0, 1.0, 0.0]);

    session
        .command("UCS RESTORE Wall")
        .expect("UCS RESTORE is admitted");
    let restored = ucs_status(&session).expect("still an active UCS");
    assert_eq!(restored.name, "Wall");
    assert_vec_close(restored.x_axis, [0.0, 1.0, 0.0]);
    assert_vec_close(restored.y_axis, [0.0, 0.0, 1.0]);

    session
        .command("UCS DELETE Wall")
        .expect("UCS DELETE is admitted");
    let error = session
        .command("UCS RESTORE Wall")
        .expect_err("a deleted named UCS cannot be restored");
    assert!(error.contains("ucs.unknown"), "{error}");
    session
        .command("UCS PREVIOUS")
        .expect("UCS PREVIOUS is admitted");
    let back = ucs_status(&session).expect("still an active UCS");
    assert_vec_close(back.x_axis, [1.0, 0.0, 0.0]);

    session
        .command("PLAN CURRENT")
        .expect("PLAN CURRENT is admitted");
    session
        .command("PLAN WORLD")
        .expect("PLAN WORLD is admitted");

    session
        .command("UCSICON ON")
        .expect("UCSICON ON is admitted");
    assert!(ucs_status(&session).expect("an active UCS").icon_visible);
    session
        .command("UCSICON TOGGLE")
        .expect("UCSICON TOGGLE is admitted");
    assert!(!ucs_status(&session).expect("an active UCS").icon_visible);
    session
        .command("UCSICON OFF")
        .expect("UCSICON OFF is admitted");
    assert!(!ucs_status(&session).expect("an active UCS").icon_visible);
}

#[test]
fn bare_selectors_keep_their_name_only_dispatch() {
    let session = fresh_session();
    session
        .command("UCS")
        .expect("bare UCS reports the current UCS");
    session
        .command("UCSMAN")
        .expect("bare UCSMAN reports the named table");
    session
        .command("PLAN")
        .expect("bare PLAN keeps the current-UCS plan");
    assert!(!ucs_status(&session).expect("an active UCS").icon_visible);
    session
        .command("UCSICON")
        .expect("bare UCSICON toggles the icon");
    assert!(ucs_status(&session).expect("an active UCS").icon_visible);
}

#[test]
fn malformed_ucs_arguments_are_refused_before_dispatch_and_change_nothing() {
    let session = fresh_session();
    let before = ucs_status(&session).expect("a document has an active UCS");
    let document = session.core.controller.borrow().document_id;
    let revision = session
        .core
        .controller
        .borrow()
        .drawing()
        .expect("a document")
        .revision();

    for (line, needle) in [
        ("UCS BOGUS", "ucs.argument"),
        ("UCS ORIGIN 1", "ucs.argument"),
        ("UCS SAVE", "ucs.argument"),
        ("UCSMAN SAVE Wall", "ucsman.argument"),
        ("PLAN TOP", "plan.argument"),
        ("UCSICON MAYBE", "ucsicon.argument"),
    ] {
        let error = session.command(line).unwrap_err();
        assert!(error.contains(needle), "{line}: {error}");

        let status = session.snapshot(None, None, 0);
        assert_eq!(status.ucs, Some(before.clone()), "{line} changed the UCS");
        assert_eq!(
            status.error.as_deref(),
            Some(error.as_str()),
            "{line} did not record its refusal"
        );
        let c = session.core.controller.borrow();
        assert_eq!(
            c.drawing().expect("a document").revision(),
            revision,
            "{line} wrote the drawing"
        );
        assert!(!c.application.can_undo(&document), "{line} recorded undo");
        assert!(!c.application.can_redo(&document), "{line} recorded redo");
    }
}

#[test]
fn cad_status_ucs_serializes_camel_case_and_is_absent_without_a_document() {
    let ucs = CadUcs {
        name: "Wall".into(),
        origin: [1.0, 2.0, 3.0],
        x_axis: [0.0, 1.0, 0.0],
        y_axis: [-1.0, 0.0, 0.0],
        z_axis: [0.0, 0.0, 1.0],
        icon_visible: true,
    };
    let value = serde_json::to_value(&ucs).expect("CadUcs serializes");
    assert_eq!(value["name"], "Wall");
    assert_eq!(value["origin"], serde_json::json!([1.0, 2.0, 3.0]));
    assert_eq!(value["xAxis"], serde_json::json!([0.0, 1.0, 0.0]));
    assert_eq!(value["yAxis"], serde_json::json!([-1.0, 0.0, 0.0]));
    assert_eq!(value["zAxis"], serde_json::json!([0.0, 0.0, 1.0]));
    assert_eq!(value["iconVisible"], serde_json::json!(true));

    let session = fresh_session();
    let status = session.snapshot(None, None, 0);
    let value = serde_json::to_value(&status).expect("CadStatus serializes");
    assert_eq!(value["ucs"]["name"], "World");
    assert_eq!(value["ucs"]["origin"], serde_json::json!([0.0, 0.0, 0.0]));
    assert_eq!(value["ucs"]["xAxis"], serde_json::json!([1.0, 0.0, 0.0]));
    assert_eq!(value["ucs"]["yAxis"], serde_json::json!([0.0, 1.0, 0.0]));
    assert_eq!(value["ucs"]["zAxis"], serde_json::json!([0.0, 0.0, 1.0]));
    assert_eq!(value["ucs"]["iconVisible"], serde_json::json!(false));

    session.command("CLOSE").expect("CLOSE is admitted");
    let closed = session.snapshot(None, None, 0);
    assert!(closed.ucs.is_none());
    let closed_value = serde_json::to_value(&closed).expect("CadStatus serializes");
    assert!(
        closed_value.get("ucs").is_none(),
        "the additive ucs key is omitted without a document: {closed_value}"
    );
    let empty = serde_json::to_value(unsupported_status(None)).expect("status serializes");
    assert!(
        empty.get("ucs").is_none(),
        "the unsupported status stays byte-identical: {empty}"
    );
}

#[test]
fn typed_tool_points_map_through_the_active_ucs() {
    let session = fresh_session();
    let error = session
        .capture_tool_point(f64::NAN, 0.0, 0.0, false)
        .expect_err("non-finite input is refused");
    assert_eq!(
        error,
        "tool.point_not_finite: a typed coordinate must be finite"
    );
    let error = session
        .capture_tool_point(1.0, 2.0, 0.0, true)
        .expect_err("relative without a base is refused");
    assert_eq!(
        error,
        "tool.point_relative_without_base: a relative coordinate needs a previous point"
    );

    session.command("UCS Z 90").expect("UCS Z 90 is admitted");
    session.command("LINE").expect("LINE is admitted");
    session
        .capture_tool_point(10.0, 0.0, 0.0, false)
        .expect("an absolute UCS point is captured");
    let last = session
        .core
        .controller
        .borrow()
        .last_draw_point()
        .expect("a captured point");
    assert_point_close(
        last,
        Point3 {
            x: 0.0,
            y: 10.0,
            z: 0.0,
        },
    );
    session
        .capture_tool_point(2.0, 0.0, 0.0, true)
        .expect("a relative UCS offset is captured");
    let last = session
        .core
        .controller
        .borrow()
        .last_draw_point()
        .expect("a captured point");
    assert_point_close(
        last,
        Point3 {
            x: 0.0,
            y: 12.0,
            z: 0.0,
        },
    );
}

#[test]
fn ucs_named_projects_saved_rows_with_their_plane_basis() {
    let session = fresh_session();
    session
        .command("UCS Z 30")
        .expect("UCS Z rotates the work plane");
    session
        .command("UCS SAVE Wall Plane")
        .expect("UCS SAVE stores the named row");
    let status = session.snapshot(None, None, 0);
    assert_eq!(status.ucs_named.len(), 1);
    let row = &status.ucs_named[0];
    assert_eq!(row.name, "Wall Plane");
    assert_eq!(row.origin, [0.0, 0.0, 0.0]);
    assert_point_close(
        Point3 {
            x: row.x_axis[0],
            y: row.x_axis[1],
            z: row.x_axis[2],
        },
        Point3 {
            x: 30_f64.to_radians().cos(),
            y: 30_f64.to_radians().sin(),
            z: 0.0,
        },
    );
    assert_eq!(row.z_axis, [0.0, 0.0, 1.0]);
    let value = serde_json::to_value(&status).unwrap();
    assert_eq!(value["ucsNamed"][0]["name"], "Wall Plane");
    assert_eq!(
        value["ucsNamed"][0]["zAxis"],
        serde_json::json!([0.0, 0.0, 1.0])
    );

    session
        .command("UCSMAN DELETE Wall Plane")
        .expect("UCSMAN DELETE removes it");
    let after = session.snapshot(None, None, 0);
    assert!(after.ucs_named.is_empty());
}
