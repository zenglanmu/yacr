//! `ZOOMWHEEL` at the `cad-app` command layer: the closed modelled set, the
//! default `0` report, the strict `0|1` grammar, and the session mirror the host
//! persists after `SYSVDLG`.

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

#[test]
pub(crate) fn zoom_wheel_is_modelled_once_and_is_writable() {
    assert_eq!(
        MODELLED_SYSTEM_VARIABLES
            .iter()
            .filter(|candidate| **candidate == "ZOOMWHEEL")
            .count(),
        1,
        "ZOOMWHEEL appears exactly once in the closed set"
    );
    assert!(!is_read_only_system_variable("ZOOMWHEEL"));
}

#[test]
pub(crate) fn zoom_wheel_defaults_to_zero_and_applies_through_sysvdlg() {
    let (mut app, mut session) = app_with_purge_fixture();
    let before = revision(&app);
    assert!(!session.zoom_wheel_reversed(), "documented default is 0");
    let report = execute(
        &mut app,
        &mut session,
        CommandId::SetVar,
        CommandPayload::SetVar("ZOOMWHEEL".into()),
    )
    .expect("the direction reports");
    assert!(
        report
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.message.contains("ZOOMWHEEL = 0")),
        "{:?}",
        report.diagnostics
    );
    assert!(
        report
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.message.contains("integer")),
        "{:?}",
        report.diagnostics
    );

    // Single assignment: the app layer parses and updates the session mirror.
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::SysVarDialog),
        CommandPayload::SysVarDialog(SysVarDialogCommand::Apply(apply(&[("ZOOMWHEEL", "1")]))),
    )
    .expect("ZOOMWHEEL 1 applies");
    assert!(session.zoom_wheel_reversed());
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "sysvdlg.applied"
                && diagnostic.message.contains("ZOOMWHEEL = 1")),
        "{:?}",
        outcome.diagnostics
    );
    assert_eq!(revision(&app), before, "session-only: no drawing revision");
    assert!(!app.can_undo(&DocumentId(1)));

    // A multi-assignment restore reaches the same parser/mirror path.
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::SysVarDialog),
        CommandPayload::SysVarDialog(SysVarDialogCommand::Apply(apply(&[
            ("ZOOMWHEEL", "0"),
            ("PICKADD", "1"),
        ]))),
    )
    .expect("multi-assignment apply");
    assert!(!session.zoom_wheel_reversed());
    assert_eq!(session.pickadd(), 1);
    assert_eq!(revision(&app), before);
}

#[test]
pub(crate) fn invalid_zoom_wheel_values_are_refused_without_changing_the_mirror() {
    let (mut app, mut session) = app_with_purge_fixture();
    let before = revision(&app);
    assert!(!session.zoom_wheel_reversed());
    for bad in ["2", "-1", "1.0", "ON", "", "1 0"] {
        let error = execute(
            &mut app,
            &mut session,
            CommandId::Extended(ExtendedCommandId::SysVarDialog),
            CommandPayload::SysVarDialog(SysVarDialogCommand::Apply(apply(&[("ZOOMWHEEL", bad)]))),
        )
        .expect_err("an out-of-domain direction value is refused");
        assert!(
            error.to_string().contains("sysvdlg.invalid_value"),
            "ZOOMWHEEL={bad}: {error}"
        );
    }
    assert!(!session.zoom_wheel_reversed(), "refusals changed nothing");
    assert_eq!(revision(&app), before);
}
