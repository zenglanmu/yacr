//! `SELECTIONCYCLING` at the `cad-app` command layer: the modelled read, the
//! `SYSVDLG` apply and the closed-set membership.
//!
//! The typed `SETVAR` write and the status projection are pinned in
//! `cad-ui-core`; the host's candidate step is pinned in `cad-host`.

#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn selection_cycling_is_modelled_once_and_reports_its_stored_value() {
    let (mut app, mut session) = app_with_purge_fixture();
    assert_eq!(
        MODELLED_SYSTEM_VARIABLES
            .iter()
            .filter(|name| **name == "SELECTIONCYCLING")
            .count(),
        1,
        "the variable appears exactly once in the closed set"
    );
    let before = revision(&app);

    // The documented initial value is 0 and the report names its kind.
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::SetVar,
        CommandPayload::SetVar("SELECTIONCYCLING".into()),
    )
    .expect("a modelled variable reports");
    let report = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "setvar.value")
        .expect("setvar.value diagnostic");
    assert!(
        report.message.contains("SELECTIONCYCLING = 0"),
        "{}",
        report.message
    );
    assert!(report.message.contains("integer"), "{}", report.message);

    // The command-layer setter stores the value verbatim (a negative value is the
    // documented remembered-off state) and never touches the drawing.
    session.set_selection_cycling(-2).expect("in-domain value");
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::SetVar,
        CommandPayload::SetVar("SELECTIONCYCLING".into()),
    )
    .expect("the stored value reports");
    let report = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "setvar.value")
        .expect("setvar.value diagnostic");
    assert!(
        report.message.contains("SELECTIONCYCLING = -2"),
        "the negative value is never normalised: {}",
        report.message
    );
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
}

#[test]
pub(crate) fn sysvdlg_applies_selection_cycling_through_the_session_setter() {
    let (mut app, mut session) = app_with_purge_fixture();
    let before = revision(&app);
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::SysVarDialog),
        CommandPayload::SysVarDialog(SysVarDialogCommand::Apply(vec![SysVarAssignment {
            name: "SELECTIONCYCLING".into(),
            value: "1".into(),
        }])),
    )
    .expect("a valid assignment applies");
    assert_eq!(session.selection_cycling(), 1);
    assert_eq!(revision(&app), before, "session-only: no drawing revision");

    // An out-of-domain value is refused before any write, leaving the stored
    // value untouched.
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::SysVarDialog),
        CommandPayload::SysVarDialog(SysVarDialogCommand::Apply(vec![SysVarAssignment {
            name: "SELECTIONCYCLING".into(),
            value: "3".into(),
        }])),
    )
    .expect_err("3 is outside the documented domain");
    assert!(
        error.to_string().contains("sysvdlg.invalid_value"),
        "the apply layer names the refused variable: {error}"
    );
    assert_eq!(session.selection_cycling(), 1);
    assert_eq!(revision(&app), before);
}
