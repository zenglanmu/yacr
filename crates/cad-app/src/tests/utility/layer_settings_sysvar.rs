//! Layer Settings at the `cad-app` command layer: the six modelled system
//! variables, their documented defaults, the strict value grammars, the typed
//! `LayerSettings` drawing write, SYSVDLG multi-assignments and the Viewer
//! refusal. `VISRETAIN` is consumed by the xref attach/reload merge;
//! `LAYEREVAL`/`LAYERNOTIFY`/`XREFOVERRIDE` stay stored-only (no evaluation,
//! notification or ByLayer behavior). The durable host round trip is pinned
//! in `cad-host`.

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

fn report_value(app: &mut Application, session: &mut SessionState, name: &str) -> String {
    let outcome = execute(
        app,
        session,
        CommandId::SetVar,
        CommandPayload::SetVar(name.into()),
    )
    .expect("a modelled variable reports");
    outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "setvar.value")
        .map(|diagnostic| diagnostic.message.clone())
        .expect("setvar.value diagnostic")
}

#[test]
pub(crate) fn layer_settings_are_modelled_once_and_report_their_defaults() {
    let (mut app, mut session) = app_with_purge_fixture();
    let before = revision(&app);
    assert_eq!(
        MODELLED_SYSTEM_VARIABLES.len(),
        53,
        "the seven Layer Settings variables are appended to the closed set"
    );
    for name in [
        "LAYEREVAL",
        "LAYERNOTIFY",
        "VISRETAIN",
        "XREFOVERRIDE",
        "LAYEREVALCTL",
        "SHOWLAYERUSAGE",
        "VISRETAINMODE",
    ] {
        assert_eq!(
            MODELLED_SYSTEM_VARIABLES
                .iter()
                .filter(|candidate| **candidate == name)
                .count(),
            1,
            "{name} appears exactly once in the closed set"
        );
    }

    assert_eq!(session.layereval(), 0);
    assert_eq!(session.layernotify(), 0);
    assert!(session.visretain(), "VISRETAIN defaults to 1");
    assert!(!session.xrefoverride());
    assert!(session.layer_eval_ctl(), "LAYEREVALCTL defaults to 1");
    assert!(!session.show_layer_usage());
    assert_eq!(
        session.vis_retain_mode(),
        0,
        "VISRETAINMODE defaults to 0 (no property reloaded)"
    );

    for (name, expected) in [
        ("LAYEREVAL", "LAYEREVAL = 0"),
        ("LAYERNOTIFY", "LAYERNOTIFY = 0"),
        ("VISRETAIN", "VISRETAIN = 1"),
        ("XREFOVERRIDE", "XREFOVERRIDE = 0"),
        ("LAYEREVALCTL", "LAYEREVALCTL = 1"),
        ("SHOWLAYERUSAGE", "SHOWLAYERUSAGE = 0"),
        ("VISRETAINMODE", "VISRETAINMODE = 0"),
    ] {
        let message = report_value(&mut app, &mut session, name);
        assert!(message.contains(expected), "{name}: {message}");
        assert!(message.contains("integer"), "{name}: {message}");
    }
    assert_eq!(revision(&app), before, "reporting writes nothing");
    assert!(!app.can_undo(&DocumentId(1)));
}

#[test]
pub(crate) fn sysvdlg_applies_drawing_layer_settings_and_refuses_bad_values_without_writing() {
    let (mut app, mut session) = app_with_purge_fixture();
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::SysVarDialog),
        CommandPayload::SysVarDialog(SysVarDialogCommand::Apply(apply(&[
            ("LAYEREVAL", "2"),
            ("LAYERNOTIFY", "63"),
            ("VISRETAIN", "0"),
            ("XREFOVERRIDE", "1"),
        ]))),
    )
    .expect("Layer Settings apply");
    assert_eq!(session.layereval(), 2);
    assert_eq!(session.layernotify(), 63);
    assert!(!session.visretain());
    assert!(session.xrefoverride());
    for name in ["LAYEREVAL", "LAYERNOTIFY", "VISRETAIN", "XREFOVERRIDE"] {
        assert!(
            outcome
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "sysvdlg.applied"
                    && diagnostic.message.contains(name)),
            "{name}: {:?}",
            outcome.diagnostics
        );
    }
    assert_eq!(
        revision(&app),
        before,
        "the stored values are session-owned until the host file-settings sync"
    );
    assert!(!app.can_undo(&DocumentId(1)));

    assert!(report_value(&mut app, &mut session, "LAYEREVAL").contains("LAYEREVAL = 2"));
    assert!(report_value(&mut app, &mut session, "LAYERNOTIFY").contains("LAYERNOTIFY = 63"));
    assert!(report_value(&mut app, &mut session, "VISRETAIN").contains("VISRETAIN = 0"));
    assert!(report_value(&mut app, &mut session, "XREFOVERRIDE").contains("XREFOVERRIDE = 1"));

    for (name, bad) in [
        ("LAYEREVAL", "3"),
        ("LAYEREVAL", "-1"),
        ("LAYEREVAL", "1.0"),
        ("LAYERNOTIFY", "64"),
        ("LAYERNOTIFY", "-1"),
        ("VISRETAIN", "2"),
        ("VISRETAIN", "ON"),
        ("XREFOVERRIDE", "-1"),
        ("XREFOVERRIDE", "1 0"),
    ] {
        let error = execute(
            &mut app,
            &mut session,
            CommandId::Extended(ExtendedCommandId::SysVarDialog),
            CommandPayload::SysVarDialog(SysVarDialogCommand::Apply(apply(&[(name, bad)]))),
        )
        .expect_err("an out-of-domain Layer Settings value is refused");
        let text = error.to_string();
        assert!(
            text.contains("sysvdlg.invalid_value"),
            "{name}={bad}: {text}"
        );
    }
    // Nothing changed and nothing was written by the refused values.
    assert_eq!(session.layereval(), 2);
    assert_eq!(session.layernotify(), 63);
    assert!(!session.visretain());
    assert!(session.xrefoverride());
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
}

#[test]
pub(crate) fn sysvdlg_applies_layer_preference_mirrors_and_refuses_bad_values() {
    let (mut app, mut session) = app_with_purge_fixture();
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::SysVarDialog),
        CommandPayload::SysVarDialog(SysVarDialogCommand::Apply(apply(&[
            ("LAYEREVALCTL", "0"),
            ("SHOWLAYERUSAGE", "1"),
            ("VISRETAINMODE", "2047"),
        ]))),
    )
    .expect("Layer Settings preferences apply");
    assert!(!session.layer_eval_ctl());
    assert!(session.show_layer_usage());
    assert_eq!(
        session.vis_retain_mode(),
        2047,
        "VISRETAINMODE accepts every defined bit"
    );
    for name in ["LAYEREVALCTL", "SHOWLAYERUSAGE", "VISRETAINMODE"] {
        assert!(
            outcome
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "sysvdlg.applied"
                    && diagnostic.message.contains(name)),
            "{name}: {:?}",
            outcome.diagnostics
        );
    }
    assert_eq!(
        revision(&app),
        before,
        "preferences leave the drawing untouched"
    );
    assert!(!app.can_undo(&DocumentId(1)));

    for (name, bad) in [
        ("LAYEREVALCTL", "2"),
        ("LAYEREVALCTL", "ON"),
        ("SHOWLAYERUSAGE", "-1"),
        ("SHOWLAYERUSAGE", "1.0"),
        ("VISRETAINMODE", "2048"),
        ("VISRETAINMODE", "-1"),
        ("VISRETAINMODE", "1.0"),
        ("VISRETAINMODE", "ON"),
        ("VISRETAINMODE", "16 32"),
    ] {
        let error = execute(
            &mut app,
            &mut session,
            CommandId::Extended(ExtendedCommandId::SysVarDialog),
            CommandPayload::SysVarDialog(SysVarDialogCommand::Apply(apply(&[(name, bad)]))),
        )
        .expect_err("an out-of-domain preference value is refused");
        assert!(
            error.to_string().contains("sysvdlg.invalid_value"),
            "{name}={bad}: {error}"
        );
    }
    assert!(!session.layer_eval_ctl());
    assert!(session.show_layer_usage());
    assert_eq!(session.vis_retain_mode(), 2047);

    // Viewer mode may report VISRETAINMODE but not set it.
    session.switch_mode(AppMode::Viewer).expect("Viewer mode");
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::SysVarDialog),
        CommandPayload::SysVarDialog(SysVarDialogCommand::Apply(apply(&[(
            "VISRETAINMODE",
            "16",
        )]))),
    )
    .expect_err("Viewer mode may not set VISRETAINMODE");
    assert!(matches!(error, CadError::PermissionDenied), "{error:?}");
    assert_eq!(
        session.vis_retain_mode(),
        2047,
        "the refused Viewer write changed nothing"
    );
}

#[test]
pub(crate) fn typed_layer_settings_payload_validates_and_viewer_writes_are_refused() {
    let (mut app, mut session) = app_with_purge_fixture();
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::SetVar,
        CommandPayload::LayerSettings(LayerSettingsWrite::LayerEval(2)),
    )
    .expect("LAYEREVAL 2 writes the session mirror");
    assert_eq!(session.layereval(), 2);
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "layer.settings.value"
                && diagnostic.message.contains("SETVAR LAYEREVAL = 2")
                && diagnostic.message.contains("integer")),
        "{:?}",
        outcome.diagnostics
    );
    assert_eq!(
        revision(&app),
        before,
        "the payload writes the session; the host header sync advances the document"
    );

    for (write, code) in [
        (LayerSettingsWrite::LayerEval(3), "layer.layereval_invalid"),
        (
            LayerSettingsWrite::LayerNotify(64),
            "layer.layernotify_invalid",
        ),
    ] {
        let error = execute(
            &mut app,
            &mut session,
            CommandId::SetVar,
            CommandPayload::LayerSettings(write),
        )
        .expect_err("an out-of-domain payload is refused");
        assert!(error.to_string().contains(code), "{code}: {error}");
    }
    assert_eq!(session.layereval(), 2);
    assert_eq!(session.layernotify(), 0);

    session.switch_mode(AppMode::Viewer).expect("Viewer mode");
    let error = execute(
        &mut app,
        &mut session,
        CommandId::SetVar,
        CommandPayload::LayerSettings(LayerSettingsWrite::Visretain(false)),
    )
    .expect_err("Viewer mode may not write the stored value");
    assert!(matches!(error, CadError::PermissionDenied), "{error:?}");
    assert!(
        session.visretain(),
        "the refused Viewer write changed nothing"
    );
}
