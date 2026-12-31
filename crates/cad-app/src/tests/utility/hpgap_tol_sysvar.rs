//! `HPGAPTOL` at the `cad-app` command layer: the closed modelled set (64),
//! default `0.0`, the strict plain-decimal grammar, the `0`/`0.5`/`10` render
//! without meaningless trailing zeros, `SETVAR`/`SYSVDLG` read/write and the
//! session-only nature (no drawing revision, no undo). The persisted root
//! `hpgapTol` preference write and the session seeding are pinned in
//! `cad-host`/`cad-ui-core`.

#![allow(unused_imports, unused_macros)]
use super::*;

fn apply(assignments: &[(&str, &str)]) -> Vec<SysVarAssignment> {
    assignments
        .iter()
        .map(|(name, value)| SysVarAssignment {
            name: (*name).to_string(),
            value: (*value).to_string(),
        })
        .collect()
}

fn execute_apply(
    app: &mut Application,
    session: &mut SessionState,
    assignments: &[SysVarAssignment],
) -> CadResult<CommandOutcome> {
    execute(
        app,
        session,
        CommandId::Extended(ExtendedCommandId::SysVarDialog),
        CommandPayload::SysVarDialog(SysVarDialogCommand::Apply(assignments.to_vec())),
    )
}

#[test]
pub(crate) fn hpgaptol_is_modelled_once_with_default_zero_as_a_real() {
    let (mut app, mut session) = app_with_purge_fixture();
    let before = revision(&app);
    assert_eq!(
        MODELLED_SYSTEM_VARIABLES
            .iter()
            .filter(|candidate| **candidate == "HPGAPTOL")
            .count(),
        1,
        "HPGAPTOL appears exactly once in the closed set"
    );
    assert_eq!(
        MODELLED_SYSTEM_VARIABLES.len(),
        64,
        "HPGAPTOL extends the closed modelled set to 64 variables"
    );
    assert_eq!(session.hpgap_tol(), 0.0, "the documented default is 0.0");

    // Default renders `0` (not `0.0000`), kind `real`.
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::SetVar,
        CommandPayload::SetVar("HPGAPTOL".into()),
    )
    .expect("a modelled variable reports");
    let report = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "setvar.value")
        .expect("setvar.value diagnostic");
    assert!(
        report.message.contains("SETVAR HPGAPTOL = 0 (real)"),
        "{}",
        report.message
    );

    // 0.50 is the same tolerance as 0.5 and renders without trailing zeros.
    session.set_hpgap_tol(0.50).expect("0.5 is valid");
    assert_eq!(session.hpgap_tol(), 0.5);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::SetVar,
        CommandPayload::SetVar("HPGAPTOL".into()),
    )
    .expect("report");
    let report = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "setvar.value")
        .expect("setvar.value diagnostic");
    assert!(
        report.message.contains("SETVAR HPGAPTOL = 0.5 (real)"),
        "{}",
        report.message
    );

    // `10.0` renders as `10`.
    session.set_hpgap_tol(10.0).expect("10 is valid");
    assert_eq!(SessionState::format_hpgap_tol(10.0), "10");
    assert_eq!(SessionState::format_hpgap_tol(0.0), "0");
    assert_eq!(SessionState::format_hpgap_tol(0.5), "0.5");
    assert_eq!(SessionState::format_hpgap_tol(-0.0), "0");

    assert_eq!(revision(&app), before, "reporting writes nothing");
    assert!(!app.can_undo(&DocumentId(1)));
}

#[test]
pub(crate) fn sysvdlg_applies_hpgaptol_and_refuses_out_of_grammar_values() {
    let (mut app, mut session) = app_with_purge_fixture();
    let before = revision(&app);
    for (text, expected) in [("0", 0.0), ("0.5", 0.5), ("0.50", 0.5), ("2.25", 2.25)] {
        let outcome =
            execute_apply(&mut app, &mut session, &apply(&[("HPGAPTOL", text)])).expect("applies");
        assert_eq!(session.hpgap_tol(), expected, "{text}");
        assert!(
            outcome
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "sysvdlg.applied"
                    && diagnostic.message.contains(&format!("HPGAPTOL = {text}"))),
            "{text}: {:?}",
            outcome.diagnostics
        );
    }
    assert_eq!(revision(&app), before, "session-only: no drawing revision");

    // A multi-assignment apply updates HPGAPTOL with the other session mirrors.
    execute_apply(
        &mut app,
        &mut session,
        &apply(&[("HPGAPTOL", "0.75"), ("HPASSOC", "1")]),
    )
    .expect("multi-assignment apply");
    assert_eq!(session.hpgap_tol(), 0.75);
    assert!(session.hatch_assoc());

    // Refusals: sign, exponent, bare/trailing point, ON, empty, embedded space,
    // non-finite words and overflow are all outside the plain-decimal grammar.
    for bad in [
        "-0.5", "+0.5", ".5", "5.", "1e-3", "ON", "OFF", "", "0.5 1", "NaN", "inf", "1e999", "-0",
        "1.2.3",
    ] {
        let error = execute_apply(&mut app, &mut session, &apply(&[("HPGAPTOL", bad)]))
            .expect_err("an invalid HPGAPTOL is refused");
        let text = error.to_string();
        assert!(text.contains("sysvdlg.invalid_value"), "{bad}: {text}");
        assert!(text.contains("HPGAPTOL"), "{bad}: {text}");
    }
    assert_eq!(session.hpgap_tol(), 0.75, "refusals changed nothing");
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
}

#[test]
pub(crate) fn hpgaptol_parser_and_setter_are_strict_and_never_clamp() {
    for (text, expected) in [
        ("0", 0.0),
        ("0.0", 0.0),
        ("0.50", 0.5),
        (" 0.5 ", 0.5),
        ("10", 10.0),
        ("0.000001", 1e-6),
    ] {
        assert_eq!(
            SessionState::parse_hpgap_tol(text),
            Some(expected),
            "{text:?}"
        );
    }
    for bad in [
        "", " ", "-0.5", "+0.5", ".5", "5.", "1e-3", "1E3", "ON", "0.5 1", "NaN", "inf", "abc",
        "1e999", "0x10",
    ] {
        assert_eq!(SessionState::parse_hpgap_tol(bad), None, "{bad:?}");
    }

    let mut state = SessionState::new(DocumentId(1), AppMode::Work);
    assert_eq!(state.hpgap_tol(), 0.0);
    for value in [0.0, 0.5, 10.0] {
        state.set_hpgap_tol(value).expect("valid value");
        assert_eq!(state.hpgap_tol(), value);
    }
    // `-0.0` is accepted and normalised to `0.0`.
    state.set_hpgap_tol(-0.0).expect("-0.0 is zero");
    assert_eq!(state.hpgap_tol(), 0.0);
    assert!(
        state.hpgap_tol().is_sign_positive(),
        "negative zero normalised"
    );
    state.set_hpgap_tol(0.25).expect("valid");
    for bad in [-0.5, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(state.set_hpgap_tol(bad).is_err(), "{bad}");
        assert_eq!(state.hpgap_tol(), 0.25, "a refused setter keeps the value");
    }
}

#[test]
pub(crate) fn sysvar_monitor_can_watch_hpgaptol_through_the_closed_set() {
    let (mut app, mut session) = app_with_purge_fixture();
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::SysVarMonitor),
        CommandPayload::SysVarMonitor(SysVarMonitorAction::Add("HPGAPTOL".into())),
    )
    .expect("HPGAPTOL is in the watchable closed set");
    session.set_hpgap_tol(0.5).expect("valid tolerance");
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::SysVarMonitor),
        CommandPayload::SysVarMonitor(SysVarMonitorAction::List(Some("HPGAPTOL".into()))),
    )
    .expect("SYSVARMONITOR LIST reports HPGAPTOL");
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::SysVarMonitor),
        CommandPayload::SysVarMonitor(SysVarMonitorAction::Remove("HPGAPTOL".into())),
    )
    .expect("SYSVARMONITOR REMOVE stops watching");
}
