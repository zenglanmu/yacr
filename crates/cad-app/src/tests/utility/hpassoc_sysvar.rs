//! `HPASSOC` at the `cad-app` command layer: the closed modelled set, the
//! default `1`, the strict 0/1 grammar and the session-only nature (no drawing
//! revision, no undo). The persisted preference write and the session seeding
//! are pinned in `cad-host`/`cad-ui-core`.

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
pub(crate) fn hpassoc_is_modelled_once_with_default_one_and_reports_without_writing() {
    let (mut app, mut session) = app_with_purge_fixture();
    let before = revision(&app);
    assert_eq!(
        MODELLED_SYSTEM_VARIABLES
            .iter()
            .filter(|candidate| **candidate == "HPASSOC")
            .count(),
        1,
        "HPASSOC appears exactly once in the closed set"
    );
    assert!(session.hatch_assoc(), "the documented default is 1");
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::SetVar,
        CommandPayload::SetVar("HPASSOC".into()),
    )
    .expect("a modelled variable reports");
    let report = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "setvar.value")
        .expect("setvar.value diagnostic");
    assert!(report.message.contains("HPASSOC = 1"), "{}", report.message);
    assert!(report.message.contains("integer"), "{}", report.message);
    assert_eq!(revision(&app), before, "reporting writes nothing");
    assert!(!app.can_undo(&DocumentId(1)));
}

#[test]
pub(crate) fn sysvdlg_applies_hpassoc_and_refuses_bad_values_without_writing() {
    let (mut app, mut session) = app_with_purge_fixture();
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::SysVarDialog),
        CommandPayload::SysVarDialog(SysVarDialogCommand::Apply(vec![SysVarAssignment {
            name: "HPASSOC".into(),
            value: "0".into(),
        }])),
    )
    .expect("HPASSOC 0 applies");
    assert!(!session.hatch_assoc());
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "sysvdlg.applied"
                && diagnostic.message.contains("HPASSOC = 0")),
        "{:?}",
        outcome.diagnostics
    );
    assert_eq!(revision(&app), before, "session-only: no drawing revision");

    for bad in ["2", "-1", "1.0", "ON", "", "1 0"] {
        let error = execute(
            &mut app,
            &mut session,
            CommandId::Extended(ExtendedCommandId::SysVarDialog),
            CommandPayload::SysVarDialog(SysVarDialogCommand::Apply(apply(&[("HPASSOC", bad)]))),
        )
        .expect_err("an out-of-domain HPASSOC value is refused");
        assert!(
            error.to_string().contains("sysvdlg.invalid_value"),
            "HPASSOC={bad}: {error}"
        );
    }
    assert!(!session.hatch_assoc(), "refusals changed nothing");
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
}
