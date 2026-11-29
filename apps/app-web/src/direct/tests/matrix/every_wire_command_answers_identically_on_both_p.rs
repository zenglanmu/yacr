#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn every_wire_command_answers_identically_on_both_paths() {
    let cases: &[(&str, &str, &str, (bool, bool))] = &[
        // ---- cad_command -------------------------------------------------
        (
            "command/valid",
            "cad_command",
            r#"{"command":"LINE"}"#,
            LIVE,
        ),
        ("command/alias", "cad_command", r#"{"command":"l"}"#, LIVE),
        (
            "command/argument",
            "cad_command",
            r#"{"command":"snapunit 5"}"#,
            LIVE,
        ),
        (
            "command/malformed",
            "cad_command",
            r#"{"command":"FLOOPY"}"#,
            LIVE,
        ),
        ("command/missing-arg", "cad_command", r#"{}"#, LIVE),
        (
            "command/wrong-type",
            "cad_command",
            r#"{"command":7}"#,
            LIVE,
        ),
        (
            "command/probe-mode",
            "cad_command",
            r#"{"command":"LINE"}"#,
            PROBE,
        ),
        (
            "command/modal",
            "cad_command",
            r#"{"command":"LINE"}"#,
            MODAL,
        ),
        // ---- cad_set_tool_parameter --------------------------------------
        (
            "tool-parameter/valid",
            "cad_set_tool_parameter",
            r#"{"parameter":"polygonSides","number":4}"#,
            LIVE,
        ),
        (
            "tool-parameter/flag",
            "cad_set_tool_parameter",
            r#"{"parameter":"alignScale","flag":true}"#,
            LIVE,
        ),
        (
            "tool-parameter/unknown-key",
            "cad_set_tool_parameter",
            r#"{"parameter":"nope","number":1}"#,
            LIVE,
        ),
        (
            "tool-parameter/no-value",
            "cad_set_tool_parameter",
            r#"{"parameter":"polygonSides"}"#,
            LIVE,
        ),
        (
            "tool-parameter/both-values",
            "cad_set_tool_parameter",
            r#"{"parameter":"polygonSides","number":1,"flag":true}"#,
            LIVE,
        ),
        // ---- cad_set_tool_text -------------------------------------------
        (
            "tool-text/valid",
            "cad_set_tool_text",
            r#"{"text":"hello"}"#,
            LIVE,
        ),
        (
            "tool-text/empty",
            "cad_set_tool_text",
            r#"{"text":"   "}"#,
            LIVE,
        ),
        ("tool-text/missing", "cad_set_tool_text", r#"{}"#, LIVE),
        // ---- cad_set_selected_text ---------------------------------------
        (
            "selected-text/valid",
            "cad_set_selected_text",
            r#"{"text":"hello"}"#,
            LIVE,
        ),
        (
            "selected-text/empty",
            "cad_set_selected_text",
            r#"{"text":""}"#,
            LIVE,
        ),
        // ---- cad_set_selected_property -----------------------------------
        (
            "selected-property/valid",
            "cad_set_selected_property",
            r#"{"key":"layer","value":"0"}"#,
            LIVE,
        ),
        (
            "selected-property/unknown-key",
            "cad_set_selected_property",
            r#"{"key":"bogus","value":"x"}"#,
            LIVE,
        ),
        (
            "selected-property/modal",
            "cad_set_selected_property",
            r#"{"key":"layer","value":"0"}"#,
            MODAL,
        ),
        // ---- cad_standard_view -------------------------------------------
        (
            "standard-view/valid",
            "cad_standard_view",
            r#"{"view":"isometric"}"#,
            LIVE,
        ),
        (
            "standard-view/case",
            "cad_standard_view",
            r#"{"view":"TOP"}"#,
            LIVE,
        ),
        (
            "standard-view/unknown",
            "cad_standard_view",
            r#"{"view":"nope"}"#,
            LIVE,
        ),
        (
            "standard-view/empty",
            "cad_standard_view",
            r#"{"view":""}"#,
            LIVE,
        ),
        (
            "standard-view/modal",
            "cad_standard_view",
            r#"{"view":"top"}"#,
            MODAL,
        ),
        // ---- cad_set_setting ---------------------------------------------
        (
            "setting/valid",
            "cad_set_setting",
            r#"{"key":"grid","value":false}"#,
            LIVE,
        ),
        (
            "setting/real",
            "cad_set_setting",
            r#"{"key":"snapSpacing","value":2.5}"#,
            LIVE,
        ),
        (
            "setting/unknown-key",
            "cad_set_setting",
            r#"{"key":"notAKey","value":true}"#,
            LIVE,
        ),
        (
            "setting/invalid-value",
            "cad_set_setting",
            r#"{"key":"grid","value":2.5}"#,
            LIVE,
        ),
        (
            "setting/probe-mode",
            "cad_set_setting",
            r#"{"key":"grid","value":false}"#,
            PROBE,
        ),
        // ---- layer writes -------------------------------------------------
        (
            "layer-visible/valid",
            "cad_set_layer_visible",
            r#"{"name":"0","visible":false}"#,
            LIVE,
        ),
        (
            "layer-visible/unknown-layer",
            "cad_set_layer_visible",
            r#"{"name":"NOPE","visible":true}"#,
            LIVE,
        ),
        (
            "layer-visible/missing-arg",
            "cad_set_layer_visible",
            r#"{"name":"0"}"#,
            LIVE,
        ),
        (
            "layer-visible/modal",
            "cad_set_layer_visible",
            r#"{"name":"0","visible":true}"#,
            MODAL,
        ),
        ("restore-layers/valid", "cad_restore_layers", "{}", LIVE),
        ("restore-layers/modal", "cad_restore_layers", "{}", MODAL),
        (
            "active-layer/valid",
            "cad_set_active_layer",
            r#"{"name":"0"}"#,
            LIVE,
        ),
        (
            "active-layer/unknown",
            "cad_set_active_layer",
            r#"{"name":"NOPE"}"#,
            LIVE,
        ),
        (
            "create-layer/valid",
            "cad_create_layer",
            r#"{"name":"DOORS"}"#,
            LIVE,
        ),
        (
            "create-layer/empty-name",
            "cad_create_layer",
            r#"{"name":"   "}"#,
            LIVE,
        ),
        (
            "create-layer/duplicate",
            "cad_create_layer",
            r#"{"name":"0"}"#,
            LIVE,
        ),
        (
            "rename-layer/valid",
            "cad_rename_layer",
            r#"{"layer":"0","name":"BASE"}"#,
            LIVE,
        ),
        (
            "rename-layer/unknown",
            "cad_rename_layer",
            r#"{"layer":"NOPE","name":"X"}"#,
            LIVE,
        ),
        (
            "delete-layer/default",
            "cad_delete_layer",
            r#"{"layer":"0"}"#,
            LIVE,
        ),
        (
            "delete-layer/unknown",
            "cad_delete_layer",
            r#"{"layer":"NOPE"}"#,
            LIVE,
        ),
        (
            "layer-property/valid",
            "cad_set_layer_property",
            r#"{"layer":"0","key":"color","value":"aci:1"}"#,
            LIVE,
        ),
        (
            "layer-property/unsupported-key",
            "cad_set_layer_property",
            r#"{"layer":"0","key":"plotstyle","value":"Normal"}"#,
            LIVE,
        ),
        (
            "layer-property/unknown-layer",
            "cad_set_layer_property",
            r#"{"layer":"NOPE","key":"color","value":"aci:1"}"#,
            LIVE,
        ),
        // ---- popups -------------------------------------------------------
        (
            "open-popup/no-host",
            "cad_open_popup",
            r#"{"kind":"about"}"#,
            LIVE,
        ),
        ("close-popup/no-host", "cad_close_popup", "{}", LIVE),
        // ---- cad_api_call (the first reflected plugin-API read) -----------
        (
            "api-call/document",
            "cad_api_call",
            r#"{"namespace":"ApplicationServices","operation":"documentManager.mdiActiveDocument"}"#,
            LIVE,
        ),
        (
            "api-call/parameters-ignored",
            "cad_api_call",
            r#"{"namespace":"ApplicationServices","operation":"documentManager.mdiActiveDocument","parameters":{"unused":[1,2]}}"#,
            LIVE,
        ),
        (
            "api-call/documents",
            "cad_api_call",
            r#"{"namespace":"ApplicationServices","operation":"documentManager.documents"}"#,
            LIVE,
        ),
        (
            "api-call/revision",
            "cad_api_call",
            r#"{"namespace":"DatabaseServices","operation":"database.revision","parameters":{"database":"1"}}"#,
            LIVE,
        ),
        (
            "api-call/revision-mismatch",
            "cad_api_call",
            r#"{"namespace":"DatabaseServices","operation":"database.revision","parameters":{"database":"999"}}"#,
            LIVE,
        ),
        (
            "api-call/revision-missing-parameter",
            "cad_api_call",
            r#"{"namespace":"DatabaseServices","operation":"database.revision"}"#,
            LIVE,
        ),
        (
            "api-call/symbol-tables",
            "cad_api_call",
            r#"{"namespace":"DatabaseServices","operation":"database.symbolTables","parameters":{"database":"1"}}"#,
            LIVE,
        ),
        (
            "api-call/symbol-tables-mismatch",
            "cad_api_call",
            r#"{"namespace":"DatabaseServices","operation":"database.symbolTables","parameters":{"database":"999"}}"#,
            LIVE,
        ),
        (
            "api-call/symbol-tables-missing-parameter",
            "cad_api_call",
            r#"{"namespace":"DatabaseServices","operation":"database.symbolTables"}"#,
            LIVE,
        ),
        (
            "api-call/current-selection",
            "cad_api_call",
            r#"{"namespace":"EditorInput","operation":"editor.currentSelection"}"#,
            LIVE,
        ),
        (
            "api-call/current-selection-parameters-ignored",
            "cad_api_call",
            r#"{"namespace":"EditorInput","operation":"editor.currentSelection","parameters":{"unused":[1,2]}}"#,
            LIVE,
        ),
        (
            "api-call/editor-unknown-operation",
            "cad_api_call",
            r#"{"namespace":"EditorInput","operation":"editor.notAnOperation"}"#,
            LIVE,
        ),
        // ---- the mutating lane: submit acknowledges, poll answers -----------
        (
            "api-submit/accepted",
            "cad_api_submit",
            r#"{"requestId":"matrix-1","namespace":"DatabaseServices","operation":"transaction.commit"}"#,
            LIVE,
        ),
        (
            "api-submit/bad-id",
            "cad_api_submit",
            r#"{"requestId":"bad id","namespace":"DatabaseServices","operation":"transaction.commit"}"#,
            LIVE,
        ),
        (
            "api-submit/missing-id",
            "cad_api_submit",
            r#"{"namespace":"DatabaseServices","operation":"transaction.commit"}"#,
            LIVE,
        ),
        ("api-poll/empty", "cad_api_poll", "{}", LIVE),
        (
            "api-call/unknown-operation",
            "cad_api_call",
            r#"{"namespace":"ApplicationServices","operation":"documentManager.notAnOperation"}"#,
            LIVE,
        ),
        (
            "api-call/unknown-namespace",
            "cad_api_call",
            r#"{"namespace":"DatabaseServices","operation":"documentManager.mdiActiveDocument"}"#,
            LIVE,
        ),
        (
            "api-call/empty-namespace",
            "cad_api_call",
            r#"{"namespace":"","operation":"documentManager.mdiActiveDocument"}"#,
            LIVE,
        ),
        (
            "api-call/missing-arg",
            "cad_api_call",
            r#"{"namespace":"ApplicationServices"}"#,
            LIVE,
        ),
    ];

    let (mut gate_refused, mut applied_ok, mut session_refused) = (0, 0, 0);
    // The object-read cases live in the mutating lane's module so this file stays
    // under the physical-line gate; they are driven through the same harness.
    for (case, name, args, gates) in cases
        .iter()
        .chain(super::super::matrix_set_view::SET_VIEW_CASES.iter())
        .chain(super::super::selection::SELECTION_CASES.iter())
        .chain(api::OBJECT_READ_CASES.iter())
    {
        let (desktop, _canvas) = compare(case, name, args, *gates);
        match desktop.admission {
            Admission::Refused(_) => gate_refused += 1,
            Admission::Admitted => match desktop.applied {
                Ok(()) => applied_ok += 1,
                Err(_) => session_refused += 1,
            },
        }
    }

    // Coverage: the matrix must really exercise all three verdict shapes, or an
    // "everything is refused identically" suite would pass while proving nothing.
    assert!(gate_refused > 0, "no case was refused by the shared gate");
    assert!(applied_ok > 0, "no case was admitted and applied");
    assert!(
        session_refused > 0,
        "no case was admitted by the gate and refused by the session"
    );
}
