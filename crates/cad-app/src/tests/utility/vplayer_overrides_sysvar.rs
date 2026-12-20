//! `VPLAYEROVERRIDES` / `VPLAYEROVERRIDESMODE` at the `cad-app` command layer:
//! the closed modelled set, the model-space `0` read, the strict `0|1` grammar
//! of the persisted mode, and the read-only refusal of the live query.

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
pub(crate) fn vplayer_override_variables_are_modelled_once_in_the_closed_set() {
    for name in ["VPLAYEROVERRIDES", "VPLAYEROVERRIDESMODE"] {
        assert_eq!(
            MODELLED_SYSTEM_VARIABLES
                .iter()
                .filter(|candidate| **candidate == name)
                .count(),
            1,
            "{name} appears exactly once in the closed set"
        );
    }
    assert!(is_read_only_system_variable("VPLAYEROVERRIDES"));
    assert!(!is_read_only_system_variable("VPLAYEROVERRIDESMODE"));
}

#[test]
pub(crate) fn vplayer_overrides_reports_zero_in_model_space_without_writing() {
    let (mut app, mut session) = app_with_purge_fixture();
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::SetVar,
        CommandPayload::SetVar("VPLAYEROVERRIDES".into()),
    )
    .expect("a modelled variable reports");
    let report = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "setvar.value")
        .expect("setvar.value diagnostic");
    assert!(
        report.message.contains("VPLAYEROVERRIDES = 0"),
        "{}",
        report.message
    );
    assert!(report.message.contains("integer"), "{}", report.message);
    assert_eq!(revision(&app), before, "reporting writes nothing");
    assert!(!app.can_undo(&DocumentId(1)));
}

#[test]
pub(crate) fn vplayer_overrides_mode_defaults_to_one_and_applies_zero_through_sysvdlg() {
    let (mut app, mut session) = app_with_purge_fixture();
    let before = revision(&app);
    assert!(session.vplayer_overrides_mode(), "documented default is 1");
    let report = execute(
        &mut app,
        &mut session,
        CommandId::SetVar,
        CommandPayload::SetVar("VPLAYEROVERRIDESMODE".into()),
    )
    .expect("the mode reports");
    assert!(report
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.message.contains("VPLAYEROVERRIDESMODE = 1")));

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::SysVarDialog),
        CommandPayload::SysVarDialog(SysVarDialogCommand::Apply(apply(&[(
            "VPLAYEROVERRIDESMODE",
            "0",
        )]))),
    )
    .expect("VPLAYEROVERRIDESMODE 0 applies");
    assert!(!session.vplayer_overrides_mode());
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "sysvdlg.applied"
                && diagnostic.message.contains("VPLAYEROVERRIDESMODE = 0")),
        "{:?}",
        outcome.diagnostics
    );
    assert_eq!(revision(&app), before, "session-only: no drawing revision");
    assert!(!app.can_undo(&DocumentId(1)));

    for bad in ["2", "-1", "1.0", "ON", "", "1 0"] {
        let error = execute(
            &mut app,
            &mut session,
            CommandId::Extended(ExtendedCommandId::SysVarDialog),
            CommandPayload::SysVarDialog(SysVarDialogCommand::Apply(apply(&[(
                "VPLAYEROVERRIDESMODE",
                bad,
            )]))),
        )
        .expect_err("an out-of-domain mode value is refused");
        assert!(
            error.to_string().contains("sysvdlg.invalid_value"),
            "VPLAYEROVERRIDESMODE={bad}: {error}"
        );
    }
    assert!(
        !session.vplayer_overrides_mode(),
        "refusals changed nothing"
    );
    assert_eq!(revision(&app), before);
}

#[test]
pub(crate) fn vplayer_overrides_write_is_refused_by_name_as_read_only() {
    let (mut app, mut session) = app_with_purge_fixture();
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::SysVarDialog),
        CommandPayload::SysVarDialog(SysVarDialogCommand::Apply(apply(&[(
            "VPLAYEROVERRIDES",
            "1",
        )]))),
    )
    .expect_err("VPLAYEROVERRIDES is read-only");
    let text = error.to_string();
    assert!(text.contains("sysvdlg.read_only_variable"), "{text}");
    assert!(text.contains("VPLAYEROVERRIDES"), "{text}");
    assert_eq!(revision(&app), before);
}
