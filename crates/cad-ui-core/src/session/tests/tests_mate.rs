//! `MATE COINCIDENT|PARALLEL|PERPENDICULAR|LOCK|LOCKROTATION|CONCENTRIC|TANGENT|SYMMETRIC`,
//! `MATE DISTANCE <v>` and `MATE ANGLE <degrees>` typed grammar and dispatch.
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
        "MATE LOCKROTATION",
        "MATE lockrotation",
        "MATE CONCENTRIC",
        "MATE concentric",
        "MATE TANGENT",
        "MATE tangent",
        "MATE SYMMETRIC",
        "MATE symmetric",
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
                || error.contains("assembly.mate.missing")
                // A symmetric mate validates its three planar-face references
                // before the document lookup, so its no-document refusal names
                // the reference requirement.
                || (text.eq_ignore_ascii_case("MATE SYMMETRIC")
                    && error.contains("assembly.mate.symmetric_reference")),
            "{text}: {error}"
        );
    }
    for text in [
        "MATE PERPENDICULAR 90",
        "MATE LOCK 1",
        "MATE LOCKROTATION 45",
        "MATE CONCENTRIC 30",
        "MATE TANGENT 30",
        "MATE SYMMETRIC 30",
    ] {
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

#[test]
fn mateflip_is_a_work_only_command_with_an_optional_mate_index() {
    use crate::session::assembly_arguments::parse_mateflip_argument;

    assert_eq!(normalize_command("MATEFLIP"), Some(CommandId::MateFlip));
    assert_eq!(normalize_command("mateflip"), Some(CommandId::MateFlip));
    assert_eq!(canonical_command_name("MATEFLIP"), Some("MATEFLIP"));
    assert!(CommandId::MateFlip.requires_work_mode());
    assert!(ARGUMENT_SELECTORS.contains(&"MATEFLIP"));
    assert_eq!(typed_command_argument("MATEFLIP"), None);
    assert_eq!(
        typed_command_argument("MATEFLIP 2"),
        Some(("MATEFLIP", "2"))
    );
    assert_eq!(
        typed_command_argument("  mateflip\t1 "),
        Some(("MATEFLIP", "1"))
    );
    for token in ["1", "2", " 7 ", "01"] {
        assert!(parse_mateflip_argument(token).is_ok(), "{token:?}");
    }
    for refused in ["", "0", "-1", "+1", "1.5", "abc", "1 2", "4294967296"] {
        let reason = parse_mateflip_argument(refused).expect_err(refused);
        assert!(
            reason.starts_with(
                "mateflip.argument: MATEFLIP takes no argument or one mate number starting at 1"
            ),
            "{refused:?}: {reason}"
        );
    }

    // The typed form takes one 1-based mate number; every other tail is refused
    // by the argument parser before any dispatch.
    let session = fresh_session();
    for refused in [
        "MATEFLIP NOW",
        "MATEFLIP 0",
        "MATEFLIP -1",
        "MATEFLIP abc",
        "MATEFLIP 1 2",
    ] {
        let text = match session.command(refused) {
            Err(text) => text,
            Ok(()) => panic!("{refused} must be refused"),
        };
        assert!(
            text.starts_with(
                "mateflip.argument: MATEFLIP takes no argument or one mate number starting at 1"
            ),
            "{refused}: {text}"
        );
        assert!(
            text.ends_with(&format!("got {refused}")),
            "{refused}: {text}"
        );
    }
    // The bare line and the indexed line both reach the host, which refuses on
    // the empty session.
    for (line, code) in [
        ("MATEFLIP", "mateflip.no_mate"),
        ("MATEFLIP 1", "mateflip.unknown_mate"),
    ] {
        let text = match session.command(line) {
            Err(text) => text,
            Ok(()) => panic!("no document should refuse {line}"),
        };
        assert!(
            text.contains("document not open") || text.contains(code),
            "{line}: {text}"
        );
        assert!(!text.contains("unsupported CAD command"), "{line}: {text}");
    }
    // With a real (blank) document the indexed line reaches the mate table:
    // no mate exists yet, so the stable unknown-mate refusal names the target.
    session.command("NEW").expect("NEW is admitted");
    let text = session
        .command("MATEFLIP 2")
        .expect_err("the blank document has no mate 2");
    assert!(
        text.contains("mateflip.unknown_mate: MATEFLIP has no mate 2 (the session has 0 mate(s))"),
        "{text}"
    );
    let text = session
        .command("MATEFLIP")
        .expect_err("the blank document has no mate");
    assert!(text.contains("mateflip.no_mate"), "{text}");
}
