#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn document() -> CadApiDocument {
    CadApiDocument {
        id: "1".to_string(),
        name: "plan.dwg".to_string(),
        is_read_only: false,
        database_id: "7".to_string(),
        database_version: "12".to_string(),
    }
}
pub(crate) fn tables() -> CadApiSymbolTables {
    CadApiSymbolTables {
        blocks: vec![
            CadApiBlockRecord {
                name: "CHAIR".to_string(),
                origin: [1.0, 2.5, 0.0],
            },
            CadApiBlockRecord {
                name: "DOOR".to_string(),
                origin: [-3.0, 0.0, 1.5],
            },
        ],
        layers: vec![
            CadApiLayerRecord {
                name: "0".to_string(),
                aci: Some(7),
                rgb: "#ffffff".to_string(),
                visible: true,
                locked: false,
                frozen: false,
                linetype: "Continuous".to_string(),
            },
            CadApiLayerRecord {
                name: "WALLS".to_string(),
                // A true-colour layer: the ACI identity genuinely does not
                // exist, so the wire carries `null` (never a guessed index).
                aci: None,
                rgb: "#ff0000".to_string(),
                visible: false,
                locked: true,
                frozen: true,
                linetype: "DASHED".to_string(),
            },
        ],
        clayer: "0".to_string(),
    }
}
pub(crate) fn snapshot() -> CadApiSnapshot {
    CadApiSnapshot {
        document: Some(document()),
        symbol_tables: Some(Ok(tables())),
        selection: vec!["12".to_string(), "13".to_string()],
        camera: None,
    }
}
pub(crate) fn no_document_snapshot() -> CadApiSnapshot {
    CadApiSnapshot {
        document: None,
        symbol_tables: None,
        selection: Vec::new(),
        camera: None,
    }
}
/// One call without parameters (the active-document read's shape).
pub(crate) fn call(
    snapshot: Option<&CadApiSnapshot>,
    namespace: &str,
    operation: &str,
) -> CadApiOutcome {
    dispatch_api_call(snapshot, namespace, operation, None)
}
pub(crate) fn value_of(outcome: CadApiOutcome) -> Value {
    assert!(outcome.ok, "expected a value, got {outcome:?}");
    outcome.value.expect("a value")
}
pub(crate) fn error_of(outcome: CadApiOutcome) -> String {
    assert!(!outcome.ok, "expected a refusal, got {outcome:?}");
    assert_eq!(outcome.value, None, "a refusal carries no value");
    outcome.error.expect("a refusal marker")
}
#[test]
pub(crate) fn the_active_document_reports_the_nested_wire_shape() {
    let outcome = call(
        Some(&snapshot()),
        API_CALL_NAMESPACE,
        API_CALL_MDI_ACTIVE_DOCUMENT,
    );
    assert_eq!(outcome.error, None);
    assert_eq!(
        value_of(outcome),
        json!({
            "document": {
                "id": "1",
                "name": "plan.dwg",
                "isReadOnly": false,
                "database": { "id": "7", "version": "12" },
            }
        })
    );
}
#[test]
pub(crate) fn the_documents_list_reports_the_same_descriptor() {
    let listed = value_of(call(
        Some(&snapshot()),
        API_CALL_NAMESPACE,
        API_CALL_DOCUMENTS,
    ));
    let active = value_of(call(
        Some(&snapshot()),
        API_CALL_NAMESPACE,
        API_CALL_MDI_ACTIVE_DOCUMENT,
    ));
    let documents = listed["documents"].as_array().expect("an array");
    assert_eq!(documents.len(), 1, "this host holds one document");
    assert_eq!(
        documents[0], active["document"],
        "one descriptor shape for both reads"
    );
}
#[test]
pub(crate) fn no_document_reports_an_empty_document_list() {
    let outcome = call(
        Some(&no_document_snapshot()),
        API_CALL_NAMESPACE,
        API_CALL_DOCUMENTS,
    );
    assert!(outcome.ok, "no document is a fact, not a wait");
    assert_eq!(value_of(outcome), json!({ "documents": [] }));
}
#[test]
pub(crate) fn the_revision_matches_the_snapshot_database_id() {
    let parameters = json!({ "database": "7" });
    let outcome = dispatch_api_call(
        Some(&snapshot()),
        API_CALL_DATABASE_NAMESPACE,
        API_CALL_REVISION,
        Some(&parameters),
    );
    assert_eq!(outcome.error, None);
    assert_eq!(value_of(outcome), json!({ "revision": 12 }));
}
#[test]
pub(crate) fn the_revision_refuses_a_mismatched_database() {
    for parameters in [
        json!({ "database": "999" }),
        json!({ "database": "" }),
        json!({ "database": "07" }),
    ] {
        let outcome = dispatch_api_call(
            Some(&snapshot()),
            API_CALL_DATABASE_NAMESPACE,
            API_CALL_REVISION,
            Some(&parameters),
        );
        assert_eq!(
            error_of(outcome),
            API_CALL_INVALID_ARGUMENT_DATABASE,
            "parameters {parameters} must not resolve another database"
        );
    }
}
#[test]
pub(crate) fn the_revision_refuses_missing_or_non_string_arguments() {
    for parameters in [
        Value::Null,
        json!({}),
        json!({ "other": "7" }),
        json!({ "database": 7 }),
        json!({ "database": null }),
        json!(["7"]),
    ] {
        let outcome = dispatch_api_call(
            Some(&snapshot()),
            API_CALL_DATABASE_NAMESPACE,
            API_CALL_REVISION,
            Some(&parameters),
        );
        assert_eq!(
            error_of(outcome),
            API_CALL_INVALID_ARGUMENT_DATABASE,
            "parameters {parameters} must be refused by name"
        );
    }
    // An absent `parameters` object is the same refusal.
    assert_eq!(
        error_of(call(
            Some(&snapshot()),
            API_CALL_DATABASE_NAMESPACE,
            API_CALL_REVISION
        )),
        API_CALL_INVALID_ARGUMENT_DATABASE
    );
}
#[test]
pub(crate) fn the_revision_without_a_document_is_no_document() {
    // The no-document fact wins over argument validation: there is no
    // database to name, so every parameter set gets the same answer.
    for parameters in [None, Some(json!({ "database": "7" }))] {
        let outcome = dispatch_api_call(
            Some(&no_document_snapshot()),
            API_CALL_DATABASE_NAMESPACE,
            API_CALL_REVISION,
            parameters.as_ref(),
        );
        assert_eq!(error_of(outcome), API_CALL_NO_DOCUMENT);
    }
}
#[test]
pub(crate) fn the_revision_refuses_an_unparseable_snapshot_version() {
    // This build always renders the revision decimal; a violated invariant is
    // a named refusal, never a fabricated number.
    let broken = CadApiSnapshot {
        document: Some(CadApiDocument {
            database_version: "v12".to_string(),
            ..document()
        }),
        ..snapshot()
    };
    let parameters = json!({ "database": "7" });
    let outcome = dispatch_api_call(
        Some(&broken),
        API_CALL_DATABASE_NAMESPACE,
        API_CALL_REVISION,
        Some(&parameters),
    );
    assert_eq!(error_of(outcome), API_CALL_INVALID_SNAPSHOT);
}
pub(crate) fn symbol_tables_call(parameters: Option<&Value>) -> CadApiOutcome {
    dispatch_api_call(
        Some(&snapshot()),
        API_CALL_DATABASE_NAMESPACE,
        API_CALL_SYMBOL_TABLES,
        parameters,
    )
}
#[test]
pub(crate) fn the_symbol_tables_report_the_frozen_shape() {
    let parameters = json!({ "database": "7" });
    let outcome = symbol_tables_call(Some(&parameters));
    assert_eq!(outcome.error, None);
    assert_eq!(
        value_of(outcome),
        json!({
            "blockTable": {
                "name": "blocks",
                "records": [
                    { "name": "CHAIR", "isLayout": false, "origin": [1.0, 2.5, 0.0] },
                    { "name": "DOOR", "isLayout": false, "origin": [-3.0, 0.0, 1.5] },
                ],
            },
            "layerTable": {
                "name": "layers",
                "records": [
                    {
                        "name": "0",
                        "color": { "aci": 7, "rgb": "#ffffff" },
                        "visible": true,
                        "locked": false,
                        "frozen": false,
                        "linetype": "Continuous",
                    },
                    {
                        "name": "WALLS",
                        // A true-colour layer: `null` is the only honest ACI.
                        "color": { "aci": null, "rgb": "#ff0000" },
                        "visible": false,
                        "locked": true,
                        "frozen": true,
                        "linetype": "DASHED",
                    },
                ],
            },
            "clayer": "0",
        })
    );
}
#[test]
pub(crate) fn the_symbol_tables_refuse_an_unusable_database_argument() {
    for parameters in [
        None,
        Some(Value::Null),
        Some(json!({})),
        Some(json!({ "database": 7 })),
        Some(json!({ "database": "999" })),
        Some(json!({ "other": "7" })),
    ] {
        assert_eq!(
            error_of(symbol_tables_call(parameters.as_ref())),
            API_CALL_INVALID_ARGUMENT_DATABASE,
            "parameters {parameters:?} must be refused by name"
        );
    }
}
#[test]
pub(crate) fn the_symbol_tables_without_a_document_is_no_document() {
    for parameters in [None, Some(json!({ "database": "7" }))] {
        let outcome = dispatch_api_call(
            Some(&no_document_snapshot()),
            API_CALL_DATABASE_NAMESPACE,
            API_CALL_SYMBOL_TABLES,
            parameters.as_ref(),
        );
        assert_eq!(error_of(outcome), API_CALL_NO_DOCUMENT);
    }
}
#[test]
pub(crate) fn the_symbol_tables_relay_a_failed_layer_projection() {
    let refused = CadApiSnapshot {
        document: Some(document()),
        symbol_tables: Some(Err("layer.projection_failed: boom".to_string())),
        selection: Vec::new(),
        camera: None,
    };
    let parameters = json!({ "database": "7" });
    let outcome = dispatch_api_call(
        Some(&refused),
        API_CALL_DATABASE_NAMESPACE,
        API_CALL_SYMBOL_TABLES,
        Some(&parameters),
    );
    assert_eq!(
        error_of(outcome),
        "layer.projection_failed: boom",
        "a projection refusal is relayed, never replaced by empty tables"
    );
}
#[test]
pub(crate) fn a_snapshot_without_a_projection_is_named() {
    let inconsistent = CadApiSnapshot {
        document: Some(document()),
        symbol_tables: None,
        selection: Vec::new(),
        camera: None,
    };
    let parameters = json!({ "database": "7" });
    let outcome = dispatch_api_call(
        Some(&inconsistent),
        API_CALL_DATABASE_NAMESPACE,
        API_CALL_SYMBOL_TABLES,
        Some(&parameters),
    );
    assert_eq!(error_of(outcome), API_CALL_INCOMPLETE_SNAPSHOT);
}
#[test]
pub(crate) fn the_current_selection_reports_object_ids_in_selection_order() {
    let outcome = call(
        Some(&snapshot()),
        API_CALL_EDITOR_NAMESPACE,
        API_CALL_CURRENT_SELECTION,
    );
    assert_eq!(outcome.error, None);
    assert_eq!(value_of(outcome), json!({ "objectIds": ["12", "13"] }));
}
#[test]
pub(crate) fn an_empty_selection_is_a_fact_not_a_refusal() {
    let empty = CadApiSnapshot {
        selection: Vec::new(),
        ..snapshot()
    };
    let outcome = call(
        Some(&empty),
        API_CALL_EDITOR_NAMESPACE,
        API_CALL_CURRENT_SELECTION,
    );
    assert!(outcome.ok, "nothing selected is a fact, not an error");
    assert_eq!(outcome.error, None);
    assert_eq!(value_of(outcome), json!({ "objectIds": [] }));
}
#[test]
pub(crate) fn the_current_selection_dedupes_instanced_and_sub_element_refs_by_id() {
    // `SelectionSet` distinguishes refs by (entity, instance, sub-element), so the
    // same entity can be selected twice. The read cannot express that identity
    // yet, but it must not drop the ref silently: every selected entity is named
    // once, first occurrence first.
    let repeated = CadApiSnapshot {
        selection: vec![
            "12".to_string(),
            "13".to_string(),
            "12".to_string(),
            "13".to_string(),
            "14".to_string(),
        ],
        ..snapshot()
    };
    let outcome = call(
        Some(&repeated),
        API_CALL_EDITOR_NAMESPACE,
        API_CALL_CURRENT_SELECTION,
    );
    assert_eq!(
        value_of(outcome),
        json!({ "objectIds": ["12", "13", "14"] })
    );
}
#[test]
pub(crate) fn the_current_selection_without_a_document_is_no_document() {
    let outcome = call(
        Some(&no_document_snapshot()),
        API_CALL_EDITOR_NAMESPACE,
        API_CALL_CURRENT_SELECTION,
    );
    assert_eq!(error_of(outcome), API_CALL_NO_DOCUMENT);
}
