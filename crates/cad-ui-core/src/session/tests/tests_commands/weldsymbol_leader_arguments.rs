//! The typed `WELDSYMBOL <kind> <length> <angle> [LEADER <x> <y>]` line:
//! admission and the 3/6-token grammar with its optional leader target.
//!
//! These pin only the **session** side parse. A well-formed line reaches the
//! host, whose selection gate (`weldment.symbol_selection` in a blank session)
//! is a different code; every malformed leader operand is refused before
//! dispatch with the stable `weldment.payload` code and a message that names
//! the extended syntax.

use std::cell::RefCell;
use std::rc::Rc;

use super::super::super::*;
use super::super::test_support::*;

fn blank_session() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}

/// A valid line must not be refused by the session-side grammar. A blank
/// session has no selected weld bead, so the host still refuses it; that
/// refusal is not one of the parse codes.
fn assert_parsed(result: Result<(), String>) {
    if let Err(error) = result {
        for code in [
            "weldment.payload",
            "weldment.symbol_length",
            "weldment.symbol_angle",
        ] {
            assert!(
                !error.contains(code),
                "a valid WELDSYMBOL form was refused with {code}: {error}"
            );
        }
    }
}

#[test]
fn weldsymbol_is_an_admitted_typed_argument_with_a_leader_form() {
    assert_eq!(normalize_command("WELDSYMBOL"), Some(CommandId::WeldSymbol));
    assert_eq!(normalize_command("weldsymbol"), Some(CommandId::WeldSymbol));
    assert!(ARGUMENT_SELECTORS.contains(&"WELDSYMBOL"));
    assert_eq!(
        typed_command_argument("WELDSYMBOL FILLET 40 45"),
        Some(("WELDSYMBOL", "FILLET 40 45"))
    );
    assert_eq!(
        typed_command_argument("WELDSYMBOL FILLET 40 45 LEADER 80 220"),
        Some(("WELDSYMBOL", "FILLET 40 45 LEADER 80 220"))
    );
}

#[test]
fn weldsymbol_keeps_the_three_token_form() {
    let session = blank_session();
    for argument in ["FILLET 40 45", "square 20 0", "V 010.50 045", "BEVEL .5 90"] {
        assert_parsed(session.weldsymbol_argument(argument, &format!("WELDSYMBOL {argument}")));
    }
}

#[test]
fn weldsymbol_leader_form_reads_two_finite_targets() {
    let session = blank_session();
    for argument in [
        "FILLET 40 45 LEADER 80 220",
        "FILLET 40 45 leader 80 220",
        "FILLET 40 45 Leader 80.5 -220",
        "U 1000 90 LEADER -10.25 0",
    ] {
        assert_parsed(session.weldsymbol_argument(argument, &format!("WELDSYMBOL {argument}")));
    }
}

#[test]
fn weldsymbol_parse_refusals_keep_their_stable_codes_and_show_the_new_syntax() {
    let session = blank_session();
    for (argument, code) in [
        ("", "weldment.payload"),
        ("FILLET", "weldment.payload"),
        ("FILLET 40", "weldment.payload"),
        ("FILLET 40 45 LEADER", "weldment.payload"),
        ("FILLET 40 45 LEADER 80", "weldment.payload"),
        ("FILLET 40 45 LEADER 80 220 3", "weldment.payload"),
        ("FILLET 40 45 TRAILER 80 220", "weldment.payload"),
        ("FILLET 40 45 LEADER x 220", "weldment.payload"),
        ("FILLET 40 45 LEADER 80 y", "weldment.payload"),
        ("FILLET 40 45 LEADER 80 NaN", "weldment.payload"),
        ("FILLET 40 45 LEADER 80 inf", "weldment.payload"),
        ("FILLET 40 45 LEADER -inf 220", "weldment.payload"),
        ("FILLET x 45", "weldment.symbol_length"),
        ("FILLET 40 y", "weldment.symbol_angle"),
    ] {
        let error = session
            .weldsymbol_argument(argument, &format!("WELDSYMBOL {argument}"))
            .expect_err("refused");
        assert!(error.contains(code), "{argument:?}: {error}");
    }
    for argument in [
        "FILLET 40",
        "FILLET 40 45 LEADER 80",
        "FILLET 40 45 TRAILER 80 220",
    ] {
        let error = session
            .weldsymbol_argument(argument, &format!("WELDSYMBOL {argument}"))
            .expect_err("refused");
        assert!(
            error.contains("WELDSYMBOL takes <kind> <length> <angle> [LEADER <x> <y>]"),
            "the weldment.payload message names the new syntax: {error}"
        );
    }
}
