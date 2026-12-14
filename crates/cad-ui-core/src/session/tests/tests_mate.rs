//! `MATE COINCIDENT|PARALLEL|PERPENDICULAR|LOCK`, `MATE DISTANCE <v>` and
//! `MATE ANGLE <degrees>` typed grammar and dispatch.
//!
//! The app owns the solve; this contract pins the value-less kinds, the two
//! numeric spellings, their `[0, 180]` angle bound, and that a well-formed line
//! reaches `CommandId::Mate`.

use super::super::*;
use super::test_support::*;

fn fresh_session() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}

#[test]
fn the_angle_grammar_takes_one_finite_degree_value_in_range() {
    let session = fresh_session();
    for refused in [
        "MATE ANGLE",
        "MATE ANGLE -1",
        "MATE ANGLE 181",
        "MATE ANGLE abc",
        "MATE ANGLE 45 90",
        "MATE BOGUS 45",
    ] {
        let text = match session.command(refused) {
            Err(text) => text,
            Ok(()) => panic!("{refused} must be refused"),
        };
        assert!(text.contains("assembly.mate."), "{refused}: {text}");
    }
}

#[test]
fn perpendicular_and_lock_are_value_less_typed_kinds() {
    let session = fresh_session();
    for text in [
        "MATE PERPENDICULAR",
        "MATE perpendicular",
        "MATE LOCK",
        "MATE lock",
    ] {
        let error = match session.command(text) {
            Err(error) => error,
            Ok(()) => panic!("{text} must not be accepted without a document"),
        };
        assert!(
            !error.contains("assembly.mate.unsupported"),
            "{text}: {error}"
        );
        assert!(
            error.contains("document not open")
                || error.contains("assembly.mate.needs_two_components")
                || error.contains("assembly.mate.missing"),
            "{text}: {error}"
        );
    }
    for text in ["MATE PERPENDICULAR 90", "MATE LOCK 1"] {
        let error = match session.command(text) {
            Err(error) => error,
            Ok(()) => panic!("{text} must be refused"),
        };
        assert!(error.contains("assembly.mate."), "{text}: {error}");
    }
}

#[test]
fn a_well_formed_angle_line_reaches_the_command_layer() {
    let session = fresh_session();
    // The synthetic session has no document, so the app's own refusal (not the
    // grammar) proves the typed line dispatched `CommandId::Mate`.
    let text = match session.command("MATE ANGLE 45") {
        Err(text) => text,
        Ok(()) => panic!("no document should refuse the mate"),
    };
    assert!(
        text.contains("document not open")
            || text.contains("assembly.mate.needs_two_components")
            || text.contains("assembly.mate.missing"),
        "{text}"
    );
    assert_eq!(normalize_command("MATE"), Some(CommandId::Mate));
    assert_eq!(canonical_command_name("MATE"), Some("MATE"));
}
