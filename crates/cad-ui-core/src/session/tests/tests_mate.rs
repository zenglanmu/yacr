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
fn mateflip_is_a_work_only_bare_command() {
    assert_eq!(normalize_command("MATEFLIP"), Some(CommandId::MateFlip));
    assert_eq!(normalize_command("mateflip"), Some(CommandId::MateFlip));
    assert_eq!(canonical_command_name("MATEFLIP"), Some("MATEFLIP"));
    assert!(CommandId::MateFlip.requires_work_mode());
    assert_eq!(typed_command_argument("MATEFLIP"), None);

    // A bare command has no local argument grammar: trailing text is not a
    // typed form of MATEFLIP.
    let session = fresh_session();
    let text = match session.command("MATEFLIP NOW") {
        Err(text) => text,
        Ok(()) => panic!("MATEFLIP takes no argument"),
    };
    assert!(
        text.contains("unknown") || text.contains("unsupported") || text.contains("mateflip."),
        "{text}"
    );
    // The bare line reaches the host (which refuses on the empty session), so
    // the selector itself is admitted.
    let text = match session.command("MATEFLIP") {
        Err(text) => text,
        Ok(()) => panic!("no document should refuse MATEFLIP"),
    };
    assert!(
        text.contains("document not open")
            || text.contains("mateflip.no_mate")
            || text.contains("mateflip."),
        "{text}"
    );
}
