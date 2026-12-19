//! `MEASURE <distance>`: the drawing command's typed interval form.
//!
//! The command's geometry (one POINT per interval, the named refusals, one undo
//! step) is pinned in `cad-app`; this file pins what the **session** decides:
//! which line is admitted, which payload it produces, which selector name is
//! recorded, and that the name no longer starts a measurement tool.

use super::super::super::*;
use super::super::test_support::*;

use crate::session::commands::{
    invalid_measure_argument_reason, parse_measure_argument, typed_command_argument,
    ARGUMENT_SELECTORS, MEASURE_SELECTOR,
};

fn fresh_session() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}

#[test]
fn the_measure_grammar_is_one_positive_decimal() {
    assert_eq!(parse_measure_argument("5"), Some(5.0));
    assert_eq!(parse_measure_argument("0.5"), Some(0.5));
    assert_eq!(parse_measure_argument(" 2.25 "), Some(2.25));
    // Outside the grammar: no argument, zero, a sign, an exponent, a second
    // token, a block word, a dangling/incomplete decimal, or non-digits. Nothing
    // is clamped, defaulted, rounded or guessed.
    for refused in [
        "", "0", "0.0", "-1", "+3", "1e3", "B", "BLOCK", "5 5", "5.", ".5", "1.2.3", "abc", "  ",
    ] {
        assert_eq!(parse_measure_argument(refused), None, "{refused:?}");
    }
    // The refusal sentence names the accepted form and the block boundary, and it
    // is ASCII chrome copy (no CJK debt).
    let reason = invalid_measure_argument_reason("MEASURE B");
    assert!(reason.contains("MEASURE"), "{reason}");
    assert!(reason.contains("positive segment length"), "{reason}");
    assert!(reason.contains("DIVIDE"), "{reason}");
    assert!(reason.is_ascii(), "{reason}");
}

#[test]
fn measure_is_an_argument_selector_of_the_drawing_command() {
    // One canonical row: `MEASURE` is the drawing command and its length is a
    // typed argument (never a second command id, never a measurement selector).
    assert_eq!(normalize_command("MEASURE"), Some(CommandId::MeasurePoints));
    assert_eq!(measurement_selector_kind("MEASURE"), None);
    assert!(ARGUMENT_SELECTORS.contains(&MEASURE_SELECTOR));
    assert_eq!(
        typed_command_argument("MEASURE 5"),
        Some((MEASURE_SELECTOR, "5"))
    );
    assert_eq!(
        typed_command_argument("measure 0.5"),
        Some((MEASURE_SELECTOR, "0.5"))
    );
    // A bare name is still a whole selector, never a `name + argument` split.
    assert_eq!(typed_command_argument("MEASURE"), None);
    // The distance measurement kept its own official name.
    assert_eq!(normalize_command("DIST"), Some(CommandId::Measure));
    assert_eq!(measurement_selector_kind("DIST"), None);
}

#[test]
fn a_malformed_measure_argument_is_refused_before_ipc() {
    let session = fresh_session();
    let error = session
        .command("MEASURE B")
        .expect_err("an argument outside the grammar is refused");
    assert!(error.contains("positive segment length"), "{error}");
    // Nothing was dispatched: the refusal is the only state change (it is what
    // the command line reports), the log stays empty and no tool was started.
    let snapshot = session.snapshot(None, None, 0);
    assert_eq!(snapshot.error.as_deref(), Some(error.as_str()));
    assert!(
        snapshot.command_log.is_empty(),
        "{:?}",
        snapshot.command_log
    );
    assert_eq!(snapshot.tool, None);
}

#[test]
fn a_typed_measure_reaches_the_command_and_never_starts_a_measurement_tool() {
    let session = fresh_session();
    // With no selection the command itself answers `measure.needs_one`, which
    // proves the typed line was admitted, parsed and dispatched as the drawing
    // command (a measurement tool would have started instead).
    let error = session
        .command("MEASURE 5")
        .expect_err("MEASURE with no selection is refused by the command");
    assert!(error.contains("measure.needs_one"), "{error}");
    let snapshot = session.snapshot(None, None, 0);
    assert_eq!(snapshot.tool, None, "MEASURE starts no capture");
    // The command log echoes the stable selector the router dispatched.
    assert!(
        snapshot
            .command_log
            .iter()
            .any(|entry| entry.command.as_deref() == Some("MEASURE")),
        "the log records the MEASURE selector: {:?}",
        snapshot.command_log
    );
}
