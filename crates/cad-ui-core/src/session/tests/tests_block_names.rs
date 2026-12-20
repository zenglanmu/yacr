//! `INSERT <name>` / `BLOCK <name>` typed lines.
//!
//! The typed form supplies the block name and starts the same point-then-name
//! capture the bare selector starts; the capture applies the name after its
//! point. Contract level: no GUI, no GPU.

use super::super::*;
use super::test_support::*;
use crate::session::commands::{parse_block_name_argument, parse_dash_insert_argument};

fn fresh_session() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}

#[test]
fn the_block_name_grammar_is_one_trimmed_single_line_name() {
    assert_eq!(parse_block_name_argument("Widget"), Some("Widget".into()));
    assert_eq!(parse_block_name_argument("  Cabin  "), Some("Cabin".into()));
    for refused in ["", "   ", "A\nB", "A\rB"] {
        assert_eq!(parse_block_name_argument(refused), None, "{refused:?}");
    }
    assert_eq!(
        typed_command_argument("INSERT Widget"),
        Some(("INSERT", "Widget"))
    );
    assert_eq!(
        typed_command_argument("BLOCK Cabin"),
        Some(("BLOCK", "Cabin"))
    );
}

#[test]
fn insert_with_a_name_starts_the_insert_capture() {
    let session = fresh_session();
    session
        .command("INSERT Widget")
        .expect("INSERT <name> is admitted");
    let tool = session.snapshot(None, None, 0).tool.expect("a tool");
    assert_eq!(tool.key, "draw.insertblock");
    assert_eq!(tool.points, 0);
    assert!(!tool.ready);
}

#[test]
fn block_with_a_name_reaches_the_define_capture_and_names_its_selection_rule() {
    let session = fresh_session();
    // The typed line starts the same base-point capture the bare selector does;
    // the selection requirement is re-validated when the capture confirms (the
    // create command's own refusal).
    session
        .command("BLOCK Cabin")
        .expect("BLOCK <name> is admitted");
    let tool = session.snapshot(None, None, 0).tool.expect("a tool");
    assert_eq!(tool.key, "draw.blockdefine");
    // A trailing-space line is the bare selector (name-only funnel), not a
    // blank argument: it starts the same capture and the name is typed later.
    assert_eq!(typed_command_argument("INSERT   "), None);
    session
        .command("INSERT   ")
        .expect("the bare selector is admitted");
    assert_eq!(
        session.snapshot(None, None, 0).tool.expect("a tool").key,
        "draw.insertblock"
    );
}

#[test]
fn dash_insert_grammar_parses_name_xy_and_bounded_options() {
    assert_eq!(
        typed_command_argument("-INSERT Widget 1 2 SCALE 2 ROTATE 90"),
        Some(("-INSERT", "Widget 1 2 SCALE 2 ROTATE 90"))
    );
    let defaults = parse_dash_insert_argument("  Widget  1.5  -2  ").expect("defaults");
    assert_eq!(defaults.name, "Widget");
    assert_eq!((defaults.x, defaults.y), (1.5, -2.0));
    assert_eq!(defaults.scale, [1.0, 1.0, 1.0]);
    assert_eq!(defaults.rotation_deg, 0.0);
    let ordered = parse_dash_insert_argument("b 0 0 ROTATE -45 SCALE 2.5").expect("reordered");
    assert_eq!(ordered.name, "b");
    assert_eq!(ordered.scale, [2.5, 2.5, 2.5]);
    assert_eq!(ordered.rotation_deg, -45.0);
    // Numeric tokens are parsed even when non-finite: the command layer owns the
    // stable `insert.invalid_*` refusal for those.
    let non_finite = parse_dash_insert_argument("b 0 0 SCALE NaN ROTATE inf").expect("numeric");
    assert!(non_finite.scale[0].is_nan());
    assert!(non_finite.rotation_deg.is_infinite());

    for refused in [
        "",
        "Widget",
        "Widget 1",
        "Widget 1 nope",
        "Widget 1 2 EXTRA",
        "Widget 1 2 SCALE",
        "Widget 1 2 SCALE 2 SCALE 3",
        "Widget 1 2 ROTATE 10 ROTATE 20",
        "Widget 1 2 SCALE 2 EXTRA",
        "My Block 1 2",
        "Widget 1\n2",
    ] {
        assert_eq!(parse_dash_insert_argument(refused), None, "{refused:?}");
    }
}

#[test]
fn dash_insert_dispatch_reaches_the_one_insert_handler() {
    let session = fresh_session();
    // A well-formed line reaches the command layer, which resolves the block by
    // name and refuses the unknown one with its own stable code.
    let error = session
        .command("-INSERT Nope 1 2 SCALE 2 ROTATE 90")
        .expect_err("unknown block reaches the insert handler");
    assert!(error.contains("insert.unknown_block"), "{error}");
    // The same line with a zero scale is refused by the handler, proving the
    // SCALE token really rode the payload instead of a local default.
    let error = session
        .command("-INSERT Nope 1 2 SCALE 0")
        .expect_err("zero scale is a named refusal");
    assert!(error.contains("insert.invalid_scale"), "{error}");
    // A malformed line is refused by the session grammar before IPC.
    let error = session
        .command("-INSERT Nope 1")
        .expect_err("missing y is outside the grammar");
    assert!(error.contains("unsupported CAD command"), "{error}");
    // Bare INSERT stays the existing point-then-name capture.
    session.command("INSERT").expect("bare INSERT still starts");
    assert_eq!(
        session.snapshot(None, None, 0).tool.expect("a tool").key,
        "draw.insertblock"
    );
}
