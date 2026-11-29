#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn the_current_selection_ignores_parameters() {
    let without = value_of(call(
        Some(&snapshot()),
        API_CALL_EDITOR_NAMESPACE,
        API_CALL_CURRENT_SELECTION,
    ));
    for parameters in [json!({}), json!({ "database": "7", "unused": [1, 2] })] {
        let with = value_of(dispatch_api_call(
            Some(&snapshot()),
            API_CALL_EDITOR_NAMESPACE,
            API_CALL_CURRENT_SELECTION,
            Some(&parameters),
        ));
        assert_eq!(with, without, "this read takes no arguments");
    }
}
#[test]
pub(crate) fn no_snapshot_is_cad_waiting_for_every_served_operation() {
    for (namespace, operation) in [
        (API_CALL_NAMESPACE, API_CALL_MDI_ACTIVE_DOCUMENT),
        (API_CALL_NAMESPACE, API_CALL_DOCUMENTS),
        (API_CALL_DATABASE_NAMESPACE, API_CALL_REVISION),
        (API_CALL_DATABASE_NAMESPACE, API_CALL_SYMBOL_TABLES),
        (API_CALL_EDITOR_NAMESPACE, API_CALL_CURRENT_SELECTION),
    ] {
        let outcome = call(None, namespace, operation);
        assert_eq!(error_of(outcome), CAD_WAITING, "{namespace}.{operation}");
    }
}
#[test]
pub(crate) fn an_unknown_operation_is_the_stable_refusal() {
    for (namespace, operation) in [
        (API_CALL_NAMESPACE, "documentManager.other"),
        (API_CALL_DATABASE_NAMESPACE, API_CALL_MDI_ACTIVE_DOCUMENT),
        (API_CALL_NAMESPACE, API_CALL_REVISION),
        (API_CALL_DATABASE_NAMESPACE, API_CALL_DOCUMENTS),
        (API_CALL_NAMESPACE, API_CALL_SYMBOL_TABLES),
        (API_CALL_EDITOR_NAMESPACE, "editor.other"),
        (API_CALL_EDITOR_NAMESPACE, API_CALL_MDI_ACTIVE_DOCUMENT),
        (API_CALL_NAMESPACE, API_CALL_CURRENT_SELECTION),
        (API_CALL_DATABASE_NAMESPACE, API_CALL_CURRENT_SELECTION),
        ("", ""),
        ("", API_CALL_MDI_ACTIVE_DOCUMENT),
    ] {
        let outcome = call(Some(&snapshot()), namespace, operation);
        assert_eq!(
            error_of(outcome),
            api_call_unknown(namespace, operation),
            "{namespace}.{operation} is not served"
        );
        assert_eq!(
            error_of(call(Some(&snapshot()), namespace, operation)),
            format!("unsupported-runtime: cad_api.{namespace}.{operation}")
        );
    }
}
#[test]
pub(crate) fn an_unknown_operation_is_refused_before_snapshot_and_arguments() {
    let parameters = json!({ "database": "nope" });
    let outcome = dispatch_api_call(None, "EditorInput", "getPoint", Some(&parameters));
    assert_eq!(
        error_of(outcome),
        "unsupported-runtime: cad_api.EditorInput.getPoint",
        "cad_waiting/argument refusals would promise a later success"
    );
}
#[test]
pub(crate) fn the_active_document_ignores_parameters() {
    let without = value_of(call(
        Some(&snapshot()),
        API_CALL_NAMESPACE,
        API_CALL_MDI_ACTIVE_DOCUMENT,
    ));
    for parameters in [json!({}), json!({ "database": "7", "unused": [1, 2] })] {
        let with = value_of(dispatch_api_call(
            Some(&snapshot()),
            API_CALL_NAMESPACE,
            API_CALL_MDI_ACTIVE_DOCUMENT,
            Some(&parameters),
        ));
        assert_eq!(with, without, "this read takes no arguments");
    }
}
#[test]
pub(crate) fn no_document_answers_a_null_document() {
    // A snapshot that exists without a document is a fact, answered as such
    // (never `cad_waiting`, which would claim the host has nothing to say).
    let outcome = call(
        Some(&no_document_snapshot()),
        API_CALL_NAMESPACE,
        API_CALL_MDI_ACTIVE_DOCUMENT,
    );
    assert!(outcome.ok);
    assert_eq!(outcome.error, None);
    assert_eq!(value_of(outcome), json!({ "document": null }));
    assert_eq!(
        api_call_document(None).value.expect("a value"),
        json!({ "document": null })
    );
}
#[test]
pub(crate) fn the_snapshot_serializes_as_the_frozen_wire_shape() {
    let serialized = serde_json::to_value(snapshot()).expect("serializes");
    assert_eq!(
        serialized,
        json!({
            "document": {
                "id": "1",
                "name": "plan.dwg",
                "isReadOnly": false,
                "database": { "id": "7", "version": "12" },
            }
        })
    );
    assert!(
        serialized.get("selection").is_none(),
        "the selection projection is served by editor.currentSelection, not the document envelope"
    );
    assert_eq!(
        serde_json::to_value(no_document_snapshot()).expect("serializes"),
        json!({ "document": null })
    );
}
#[test]
pub(crate) fn the_read_only_flag_travels_unchanged() {
    let mut document = document();
    document.is_read_only = true;
    let outcome = call(
        Some(&CadApiSnapshot {
            document: Some(document),
            ..snapshot()
        }),
        API_CALL_NAMESPACE,
        API_CALL_MDI_ACTIVE_DOCUMENT,
    );
    let value = value_of(outcome);
    assert_eq!(value["document"]["isReadOnly"], json!(true));
}
#[test]
pub(crate) fn the_reply_omits_the_absent_half() {
    let ok = serde_json::to_value(api_call_document(Some(document()))).expect("serializes");
    assert_eq!(ok["ok"], json!(true));
    assert!(ok.get("error").is_none(), "the refusal half is omitted");
    let refused = serde_json::to_value(CadApiOutcome::refusal("x")).expect("serializes");
    assert_eq!(refused["ok"], json!(false));
    assert!(refused.get("value").is_none(), "the value half is omitted");
}
