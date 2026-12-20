//! The seven dynamic-input preference tokens (`DYNPIVIS`, `DYNPICOORDS`,
//! `DYNPIFORMAT`, `DYNDIGRIP`, `DYNDIVIS`, `DYNTOOLTIPS`, `DYNINFOTIPS`) at the
//! `cad-app` command layer: the documented defaults, the closed domains, the
//! `SYSVDLG` apply/refusal path and the session-only nature (no revision, no
//! undo). The `SETVAR` write and the durable preference round-trip are pinned in
//! `cad-ui-core` and `cad-host`.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::{parse_dyn_input_setting, DynInputSetting};

const TOKENS: [(&str, DynInputSetting, u8, u8); 7] = [
    ("DYNPIVIS", DynInputSetting::PiVis, 1, 2),
    ("DYNPICOORDS", DynInputSetting::PiCoords, 0, 1),
    ("DYNPIFORMAT", DynInputSetting::PiFormat, 0, 1),
    ("DYNDIGRIP", DynInputSetting::DiGrip, 31, 31),
    ("DYNDIVIS", DynInputSetting::DiVis, 1, 2),
    ("DYNTOOLTIPS", DynInputSetting::Tooltips, 1, 1),
    ("DYNINFOTIPS", DynInputSetting::InfoTips, 1, 1),
];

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
pub(crate) fn dynamic_input_tokens_are_modelled_once_with_their_documented_defaults() {
    let (mut app, mut session) = app_with_purge_fixture();
    let before = revision(&app);
    for (name, setting, default, _max) in TOKENS {
        assert_eq!(
            MODELLED_SYSTEM_VARIABLES
                .iter()
                .filter(|candidate| **candidate == name)
                .count(),
            1,
            "{name} appears exactly once in the closed set"
        );
        // The fresh session holds the documented initial value.
        assert_eq!(session.dyn_input_setting(setting), default, "{name}");
        let outcome = execute(
            &mut app,
            &mut session,
            CommandId::SetVar,
            CommandPayload::SetVar(name.into()),
        )
        .expect("a modelled variable reports");
        let report = outcome
            .diagnostics
            .iter()
            .find(|diagnostic| diagnostic.code == "setvar.value")
            .expect("setvar.value diagnostic");
        assert!(
            report.message.contains(&format!("{name} = {default}")),
            "{}",
            report.message
        );
        assert!(report.message.contains("integer"), "{}", report.message);
    }
    assert_eq!(revision(&app), before, "reporting writes nothing");
    assert!(!app.can_undo(&DocumentId(1)));
}

#[test]
pub(crate) fn dynamic_input_tokens_strictly_parse_and_refuse_out_of_domain_values() {
    // Exact integers inside the closed range parse; every other shape is refused
    // (never clamped or truncated).
    for (name, setting, default, max) in TOKENS {
        assert_eq!(
            parse_dyn_input_setting(name, &default.to_string()),
            Some(default)
        );
        assert_eq!(parse_dyn_input_setting(name, &max.to_string()), Some(max));
        for bad in [
            format!("{}", u32::from(max) + 1),
            "-1".to_string(),
            "1.0".to_string(),
            "ON".to_string(),
            "1 2".to_string(),
            "".to_string(),
        ] {
            assert_eq!(
                parse_dyn_input_setting(name, &bad),
                None,
                "{name} must refuse {bad:?}"
            );
        }
        // The session setter applies the same domain.
        let mut session = SessionState::new(DocumentId(1), AppMode::Work);
        let refused = session
            .set_dyn_input_setting(setting, max.saturating_add(1))
            .expect_err("out-of-domain setter value is refused");
        assert!(
            refused.to_string().contains("dyn.input_value"),
            "{name}: {refused}"
        );
        assert_eq!(session.dyn_input_setting(setting), default);
    }
    assert_eq!(parse_dyn_input_setting("NOT_A_DYN", "1"), None);
}

#[test]
pub(crate) fn sysvdlg_applies_dynamic_input_tokens_and_refuses_bad_values_without_writing() {
    let (mut app, mut session) = app_with_purge_fixture();
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::SysVarDialog),
        CommandPayload::SysVarDialog(SysVarDialogCommand::Apply(apply(&[
            ("DYNPIVIS", "2"),
            ("DYNPICOORDS", "1"),
            ("DYNPIFORMAT", "1"),
            ("DYNDIGRIP", "0"),
            ("DYNDIVIS", "2"),
            ("DYNTOOLTIPS", "0"),
            ("DYNINFOTIPS", "0"),
        ]))),
    )
    .expect("valid assignments apply");
    for (setting, expected) in [
        (DynInputSetting::PiVis, 2),
        (DynInputSetting::PiCoords, 1),
        (DynInputSetting::PiFormat, 1),
        (DynInputSetting::DiGrip, 0),
        (DynInputSetting::DiVis, 2),
        (DynInputSetting::Tooltips, 0),
        (DynInputSetting::InfoTips, 0),
    ] {
        assert_eq!(session.dyn_input_setting(setting), expected);
    }
    assert!(
        outcome
            .diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.code == "sysvdlg.applied")
            .count()
            == 7
    );
    assert_eq!(revision(&app), before, "session-only: no drawing revision");

    // The read form reports the stored value through the one reader.
    let read = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::SysVarDialog),
        CommandPayload::SysVarDialog(SysVarDialogCommand::Read("dynpivis".into())),
    )
    .expect("SYSVDLG reads the token");
    assert!(
        read.diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "sysvdlg.value"
                && diagnostic.message.contains("DYNPIVIS = 2")),
        "{:?}",
        read.diagnostics
    );

    // Every out-of-domain value is refused before any write; the stored value
    // stays at the previously applied one.
    for (name, bad) in [
        ("DYNPIVIS", "3"),
        ("DYNPICOORDS", "2"),
        ("DYNPIFORMAT", "2"),
        ("DYNDIGRIP", "32"),
        ("DYNDIVIS", "3"),
        ("DYNTOOLTIPS", "2"),
        ("DYNINFOTIPS", "2"),
        ("DYNPIVIS", "ON"),
    ] {
        let error = execute(
            &mut app,
            &mut session,
            CommandId::Extended(ExtendedCommandId::SysVarDialog),
            CommandPayload::SysVarDialog(SysVarDialogCommand::Apply(apply(&[(name, bad)]))),
        )
        .expect_err("an invalid value is refused");
        assert!(
            error.to_string().contains("sysvdlg.invalid_value"),
            "{name}={bad}: {error}"
        );
    }
    assert_eq!(session.dyn_input_setting(DynInputSetting::PiVis), 2);
    assert_eq!(session.dyn_input_setting(DynInputSetting::PiCoords), 1);
    assert_eq!(session.dyn_input_setting(DynInputSetting::DiGrip), 0);
    assert_eq!(revision(&app), before);
}
