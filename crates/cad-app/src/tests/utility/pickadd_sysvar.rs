//! `PICKADD` at the `cad-app` command layer: the modelled read, the
//! `SYSVDLG` apply, the accepted domain and the closed-set membership.
//!
//! The typed `SETVAR` write, the click behaviour and the status projection are
//! pinned in `cad-ui-core`; the host controller delegate is exercised there too.

#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn pickadd_is_modelled_once_and_reports_its_default_two() {
    let (mut app, mut session) = app_with_purge_fixture();
    assert_eq!(
        MODELLED_SYSTEM_VARIABLES
            .iter()
            .filter(|name| **name == "PICKADD")
            .count(),
        1,
        "the variable appears exactly once in the closed set"
    );
    assert_eq!(
        session.pickadd(),
        SessionState::DEFAULT_PICKADD,
        "the documented initial value is 2"
    );
    assert_eq!(session.pickadd(), 2);
    assert!(session.pickadd_adds(), "2 is add mode");
    let before = revision(&app);

    // The report names the value and its kind.
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::SetVar,
        CommandPayload::SetVar("PICKADD".into()),
    )
    .expect("a modelled variable reports");
    let report = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "setvar.value")
        .expect("setvar.value diagnostic");
    assert!(
        report.message.contains("PICKADD = 2"),
        "{}",
        report.message
    );
    assert!(report.message.contains("integer"), "{}", report.message);
    assert_eq!(revision(&app), before, "a report writes nothing");
    assert!(!app.can_undo(&DocumentId(1)));
}

#[test]
pub(crate) fn pickadd_accepts_zero_through_three_and_refuses_everything_else() {
    let (mut app, mut session) = app_with_purge_fixture();
    let before = revision(&app);
    for value in 0..=3 {
        session
            .set_pickadd(value)
            .unwrap_or_else(|error| panic!("{value} is in domain: {error}"));
        assert_eq!(session.pickadd(), value as i16);
        assert_eq!(
            session.pickadd_adds(),
            value == 1 || value == 2,
            "{value}: only 1 and 2 are add mode"
        );
        let outcome = execute(
            &mut app,
            &mut session,
            CommandId::SetVar,
            CommandPayload::SetVar("PICKADD".into()),
        )
        .expect("the stored value reports");
        let report = outcome
            .diagnostics
            .iter()
            .find(|diagnostic| diagnostic.code == "setvar.value")
            .expect("setvar.value diagnostic");
        assert!(
            report.message.contains(&format!("PICKADD = {value}")),
            "{value}: {}",
            report.message
        );
        assert_eq!(revision(&app), before, "{value}: session-only");
    }

    session.set_pickadd(2).expect("reset");
    for bad in [-1, 4, 10, i32::MAX] {
        let error = session
            .set_pickadd(bad)
            .expect_err("an out-of-domain value is refused by name");
        assert!(
            error.to_string().contains("pickadd.invalid_value"),
            "{bad}: {error}"
        );
        assert_eq!(
            session.pickadd(),
            2,
            "{bad}: the refused write must not mutate the stored value"
        );
    }
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
}

#[test]
pub(crate) fn sysvdlg_applies_pickadd_through_the_session_setter() {
    let (mut app, mut session) = app_with_purge_fixture();
    let before = revision(&app);
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::SysVarDialog),
        CommandPayload::SysVarDialog(SysVarDialogCommand::Apply(vec![SysVarAssignment {
            name: "PICKADD".into(),
            value: "3".into(),
        }])),
    )
    .expect("a valid assignment applies");
    assert_eq!(session.pickadd(), 3);
    assert!(!session.pickadd_adds(), "3 is replace mode");
    assert_eq!(revision(&app), before, "session-only: no drawing revision");
    assert!(!app.can_undo(&DocumentId(1)));

    // An out-of-domain value is refused before any write, leaving the stored
    // value untouched.
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::SysVarDialog),
        CommandPayload::SysVarDialog(SysVarDialogCommand::Apply(vec![SysVarAssignment {
            name: "PICKADD".into(),
            value: "4".into(),
        }])),
    )
    .expect_err("4 is outside the documented domain");
    assert!(
        error.to_string().contains("sysvdlg.invalid_value"),
        "the apply layer names the refused variable: {error}"
    );
    assert_eq!(session.pickadd(), 3);
    assert_eq!(revision(&app), before);
}

#[test]
pub(crate) fn pickadd_parser_is_a_strict_integer_domain() {
    for (text, expected) in [("0", 0), ("1", 1), ("2", 2), ("3", 3), (" 2 ", 2)] {
        assert_eq!(
            SessionState::parse_pickadd(text),
            Some(expected),
            "{text:?}"
        );
    }
    for bad in ["", " ", "-1", "+1", "4", "10", "1.0", "1e0", "on", "true", "2x"] {
        assert_eq!(SessionState::parse_pickadd(bad), None, "{bad:?}");
    }
}
