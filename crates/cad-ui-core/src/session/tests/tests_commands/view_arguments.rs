//! The 2026-11-07 view batch typed lines: `VIEW`, `-VIEW`, `VIEWGO`, `VPOINT`.
//!
//! Pins the grammar, the single-selector rule (`-VIEW` is an alias, not a second
//! command), the named-view round trip through the session, the back/forward
//! no-ops and the `VPOINT` zero-vector refusal. Every assertion is contract
//! level: no GUI, no GPU.

use super::super::super::*;
use super::super::test_support::*;

fn fresh_session() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}

fn camera(session: &CadSession) -> CadCamera {
    session
        .snapshot(None, None, 0)
        .camera
        .expect("the demo view is a 2D plan")
}

fn assert_no_history(session: &CadSession) {
    let c = session.core.controller.borrow();
    assert!(!c.application.can_undo(&c.document_id));
    assert!(!c.application.can_redo(&c.document_id));
}

#[test]
fn view_has_one_typed_grammar_and_view_is_an_alias() {
    assert_eq!(
        parse_view_argument("SAVE Plan A"),
        Some(ViewOption::Save("Plan A".into()))
    );
    assert_eq!(
        parse_view_argument("restore plan a"),
        Some(ViewOption::Restore("plan a".into()))
    );
    assert_eq!(parse_view_argument("LIST"), Some(ViewOption::List));
    assert_eq!(
        parse_view_argument("delete  Old  "),
        Some(ViewOption::Delete("Old".into()))
    );
    // A fully double-quoted token is unquoted; the name keeps its case/spaces.
    assert_eq!(
        parse_view_argument("SAVE \"Plan A\""),
        Some(ViewOption::Save("Plan A".into()))
    );
    assert_eq!(
        parse_view_argument("restore \"Level 1\""),
        Some(ViewOption::Restore("Level 1".into()))
    );
    assert_eq!(
        parse_view_argument("DELETE \"Old\""),
        Some(ViewOption::Delete("Old".into()))
    );
    for refused in [
        "",
        "SAVE",
        "RESTORE",
        "DELETE",
        "LIST extra",
        "BOGUS",
        "SAVE \"\"",
        "SAVE \"unterminated",
        "SAVE \"A\" extra",
        "SAVE \"A\"\"B\"",
    ] {
        assert_eq!(parse_view_argument(refused), None, "{refused:?}");
    }
    assert_eq!(
        typed_command_argument("VIEW SAVE Plan A"),
        Some(("VIEW", "SAVE Plan A"))
    );
    assert_eq!(typed_command_argument("VIEW"), None);
    // `-VIEW` is the command-line spelling of the same selector.
    assert_eq!(canonical_command_name("-VIEW"), Some("VIEW"));
    assert_eq!(normalize_command("-VIEW"), Some(CommandId::View));
    assert_eq!(
        typed_command_argument("-VIEW RESTORE Plan A"),
        Some(("VIEW", "RESTORE Plan A"))
    );
    assert_eq!(command_name(CommandId::View), Some("VIEW"));
    assert!(!CommandId::View.requires_work_mode());
}

#[test]
fn viewgo_and_vpoint_grammars_are_narrow() {
    assert_eq!(parse_viewgo_argument("Plan A"), Some("Plan A".into()));
    assert_eq!(parse_viewgo_argument(" Plan A "), Some("Plan A".into()));
    assert_eq!(parse_viewgo_argument("   "), None);
    assert_eq!(
        typed_command_argument("VIEWGO Plan A"),
        Some(("VIEWGO", "Plan A"))
    );
    assert_eq!(typed_command_argument("VIEWGO"), None);
    assert_eq!(command_name(CommandId::ViewGo), Some("VIEWGO"));

    assert_eq!(
        parse_vpoint_argument("TOP"),
        Some(Point3Input::Standard(cad_app::StandardView::Top))
    );
    assert_eq!(
        parse_vpoint_argument("back"),
        Some(Point3Input::Standard(cad_app::StandardView::Back))
    );
    assert_eq!(
        parse_vpoint_argument("1 -2.5 3"),
        Some(Point3Input::Vector([1.0, -2.5, 3.0]))
    );
    for refused in ["", "ISOMETRIC", "1 2", "1 2 3 4", "x 0 0", "1e3 0 0"] {
        assert_eq!(parse_vpoint_argument(refused), None, "{refused:?}");
    }
    assert_eq!(
        typed_command_argument("VPOINT 0 0 1"),
        Some(("VPOINT", "0 0 1"))
    );
    assert_eq!(typed_command_argument("VPOINT"), None);
    assert_eq!(command_name(CommandId::VPoint), Some("VPOINT"));
}

#[test]
fn viewsource_grammar_is_one_source_id() {
    assert_eq!(parse_viewsource_argument("30"), Some(30));
    assert_eq!(parse_viewsource_argument(" 30 "), Some(30));
    for refused in ["", "-1", "1.5", "abc", "1 2"] {
        assert_eq!(parse_viewsource_argument(refused), None, "{refused:?}");
    }
    assert_eq!(
        typed_command_argument("VIEWSOURCE 30"),
        Some(("VIEWSOURCE", "30"))
    );
    assert_eq!(typed_command_argument("VIEWSOURCE"), None);
    assert_eq!(command_name(CommandId::ViewSource), Some("VIEWSOURCE"));
}

#[test]
fn viewrange_grammar_updates_each_range_field_and_the_crop() {
    use crate::session::commands::ViewRangeOption;
    assert_eq!(
        parse_viewrange_argument("CUT 1.2"),
        Some(ViewRangeOption::Cut(1.2))
    );
    assert_eq!(
        parse_viewrange_argument("TOP 3"),
        Some(ViewRangeOption::Top(3.0))
    );
    assert_eq!(
        parse_viewrange_argument("BOTTOM 0"),
        Some(ViewRangeOption::Bottom(0.0))
    );
    assert_eq!(
        parse_viewrange_argument("DEPTH -1.5"),
        Some(ViewRangeOption::Depth(-1.5))
    );
    assert_eq!(
        parse_viewrange_argument("SET 3 1.2 0 -1.5"),
        Some(ViewRangeOption::Set {
            top: 3.0,
            cut: 1.2,
            bottom: 0.0,
            depth: -1.5,
        })
    );
    assert_eq!(
        parse_viewrange_argument("CROP 0 0 10 10"),
        Some(ViewRangeOption::Crop(Some(cad_domain::ViewCrop {
            min_x: 0.0,
            min_y: 0.0,
            max_x: 10.0,
            max_y: 10.0,
        })))
    );
    assert_eq!(
        parse_viewrange_argument("CROP OFF"),
        Some(ViewRangeOption::Crop(None))
    );
    assert_eq!(parse_viewrange_argument("OFF"), Some(ViewRangeOption::Off));
    for refused in ["", "CUT", "CUT NaN", "CUT 1 2", "CROP 0 0 1", "BOGUS 1"] {
        assert_eq!(parse_viewrange_argument(refused), None, "{refused:?}");
    }
}

#[test]
fn leveledit_grammar_is_name_then_action() {
    assert_eq!(
        parse_leveledit_argument("Level 1 ELEVATION 3.5"),
        Some(cad_app::LevelEditInput::Elevation {
            name: "Level 1".into(),
            elevation: 3.5,
        })
    );
    assert_eq!(
        parse_leveledit_argument("Level 1 NAME Ground Floor"),
        Some(cad_app::LevelEditInput::Rename {
            name: "Level 1".into(),
            new_name: "Ground Floor".into(),
        })
    );
    assert_eq!(
        parse_leveledit_argument("Level 1 DELETE"),
        Some(cad_app::LevelEditInput::Delete {
            name: "Level 1".into(),
        })
    );
    for refused in [
        "",
        "Level 1",
        "ELEVATION 3",
        "Level 1 ELEVATION",
        "Level 1 NAME",
        "DELETE",
    ] {
        assert_eq!(parse_leveledit_argument(refused), None, "{refused:?}");
    }
    assert_eq!(command_name(CommandId::LevelEdit), Some("LEVELEDIT"));
}

#[test]
fn named_view_round_trips_through_the_session() {
    let session = fresh_session();
    let saved = camera(&session);

    session
        .command("VIEW SAVE Start")
        .expect("VIEW SAVE is admitted");
    {
        let c = session.core.controller.borrow();
        assert!(
            c.application.can_undo(&c.document_id),
            "VIEW SAVE writes the persisted view table as one undo step"
        );
        assert!(!c.application.can_redo(&c.document_id));
    }
    session.command("ZOOM 2").expect("ZOOM 2 is admitted");
    assert_ne!(camera(&session), saved);

    session
        .command("VIEWGO start")
        .expect("VIEWGO resolves names case-insensitively");
    assert_eq!(camera(&session), saved);
    {
        let c = session.core.controller.borrow();
        assert!(
            c.application.can_undo(&c.document_id),
            "the save step is still the only retained write"
        );
        assert!(
            !c.application.can_redo(&c.document_id),
            "VIEW RESTORE records no new step"
        );
    }

    session.command("ZOOM 3").expect("ZOOM 3 is admitted");
    // The `-VIEW` alias reaches the same restore path.
    session
        .command("-VIEW RESTORE Start")
        .expect("-VIEW is the same command");
    assert_eq!(camera(&session), saved);
    {
        let c = session.core.controller.borrow();
        assert!(!c.application.can_redo(&c.document_id));
    }
}

#[test]
fn quoted_view_names_round_trip_with_spaces_and_case() {
    let session = fresh_session();
    session
        .command("VIEW SAVE \"Plan A\"")
        .expect("the quoted SAVE form is admitted");
    {
        let c = session.core.controller.borrow();
        let stored = c.application.workspace.documents[&c.document_id]
            .drawing
            .named_views()
            .resolve("Plan A")
            .expect("the quoted name is stored unquoted");
        assert_eq!(stored.name, "Plan A");
    }
    session
        .command("VIEW RESTORE \"Plan A\"")
        .expect("the quoted RESTORE form is admitted");
    session
        .command("VIEW DELETE \"Plan A\"")
        .expect("the quoted DELETE form is admitted");
    let error = session.command("VIEW RESTORE \"Plan A\"").unwrap_err();
    assert!(error.contains("view.unknown"), "{error}");
}

#[test]
fn unknown_named_view_is_refused_by_name() {
    let session = fresh_session();
    let error = session.command("VIEWGO missing").unwrap_err();
    assert!(error.contains("view.unknown"), "{error}");
    let error = session.command("VIEW DELETE missing").unwrap_err();
    assert!(error.contains("view.unknown"), "{error}");
}

#[test]
fn newview_grammar_accepts_a_name_and_a_window() {
    assert_eq!(
        parse_newview_argument("Plan A"),
        Some(NewViewArgument::Current("Plan A".into()))
    );
    assert_eq!(
        parse_newview_argument("window Plan B 0 0 400 300"),
        Some(NewViewArgument::Window {
            name: "Plan B".into(),
            rect: [0.0, 0.0, 400.0, 300.0],
        })
    );
    // The name may have spaces; the four trailing tokens are the rectangle.
    assert_eq!(
        parse_newview_argument("WINDOW Level 2 Plan -10 -20 30 40"),
        Some(NewViewArgument::Window {
            name: "Level 2 Plan".into(),
            rect: [-10.0, -20.0, 30.0, 40.0],
        })
    );
    for refused in [
        "",
        "WINDOW",
        "WINDOW A",
        "WINDOW A 1 2 3",
        "WINDOW A 1 2 3 x",
    ] {
        assert_eq!(parse_newview_argument(refused), None, "{refused:?}");
    }
    assert_eq!(
        typed_command_argument("NEWVIEW Window Plan B 0 0 400 300"),
        Some(("NEWVIEW", "Window Plan B 0 0 400 300"))
    );
}

#[test]
fn newview_window_and_current_forms_store_named_views() {
    let session = fresh_session();
    session
        .command("NEWVIEW Current")
        .expect("the current-view form is admitted");
    {
        let c = session.core.controller.borrow();
        assert!(c.application.can_undo(&c.document_id));
        assert!(c.application.workspace.documents[&c.document_id]
            .drawing
            .named_views()
            .resolve("Current")
            .is_some());
    }

    session
        .command("NEWVIEW Window Win 0 0 400 300")
        .expect("the window form is admitted");
    let c = session.core.controller.borrow();
    let stored = c.application.workspace.documents[&c.document_id]
        .drawing
        .named_views()
        .resolve("Win")
        .expect("the window view is stored");
    assert_eq!(stored.camera.target.x, 200.0);
    assert_eq!(stored.camera.target.y, 150.0);

    let error = session.command("NEWVIEW WINDOW Bad 0 0").unwrap_err();
    assert!(error.contains("NEWVIEW needs"), "{error}");
}

#[test]
fn viewback_and_viewforward_empty_stacks_are_named_no_ops() {
    let session = fresh_session();
    // A fresh session has an empty view history on its viewport: both are named
    // no-op diagnostics, never an error.
    session
        .command("VIEWBACK")
        .expect("an empty back stack is not an error");
    session
        .command("VIEWFORWARD")
        .expect("an empty forward stack is not an error");
}

#[test]
fn vpoint_zero_vector_is_refused_before_any_camera_change() {
    let session = fresh_session();
    let before = camera(&session);
    let error = session.command("VPOINT 0 0 0").unwrap_err();
    assert!(error.contains("vpoint.invalid_vector"), "{error}");
    assert_eq!(camera(&session), before);
    assert_no_history(&session);

    session
        .command("VPOINT 0 0 1")
        .expect("a non-zero vector is admitted");
    let error = session.command("VPOINT 1 2").unwrap_err();
    assert!(!error.is_empty());
}
