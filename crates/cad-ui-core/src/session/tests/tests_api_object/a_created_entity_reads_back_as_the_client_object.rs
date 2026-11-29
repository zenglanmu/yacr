#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn a_created_entity_reads_back_as_the_client_object() {
    let session = fresh_session();
    let (document, _database) = identifiers(&session);
    let revision: u64 = session
        .api_snapshot()
        .document
        .expect("a document")
        .database_version
        .parse()
        .expect("a decimal revision");
    let commit = submit(
        &session,
        "id-5",
        "transaction.commit",
        serde_json::json!({
            "document": document,
            "transactionId": "tx-3",
            "expectedRevision": revision,
            "edits": [{
                "typeName": "Line",
                "layer": "0",
                "space": "model",
                "parameters": { "start": [0.0, 0.0, 0.0], "end": [3.0, 4.0, 0.0] },
            }],
        }),
    );
    assert!(commit.ok, "{commit:?}");
    let created = commit.value.expect("a value")["created"][0]
        .as_str()
        .expect("a decimal id")
        .to_string();

    let read = submit(
        &session,
        "id-6",
        "transaction.getObject",
        serde_json::json!({
            "document": document,
            "transactionId": "tx-4",
            "objectId": created,
            "mode": "write",
        }),
    );
    assert!(read.ok, "{read:?}");
    let object = &read.value.expect("a value")["object"];
    assert_eq!(object["typeName"], serde_json::json!("Line"));
    assert_eq!(object["objectId"], serde_json::json!(created));
    assert_eq!(object["handle"], serde_json::Value::Null);
    assert_eq!(object["layer"], serde_json::json!("0"));
    assert_eq!(object["startPoint"], serde_json::json!([0.0, 0.0, 0.0]));
    assert_eq!(object["endPoint"], serde_json::json!([3.0, 4.0, 0.0]));
    assert_eq!(object["length"], serde_json::json!(5.0));
    assert_eq!(object["color"], serde_json::json!({ "method": "byLayer" }));
    assert_eq!(
        object["linetype"],
        serde_json::json!({ "method": "byLayer" })
    );
}
#[test]
pub(crate) fn the_object_reads_without_a_document_are_named() {
    let session = fresh_session();
    let (_document, database) = identifiers(&session);
    session
        .command("CLOSE")
        .expect("closing the demo document is a host command");
    let id_refusal = submit(
        &session,
        "id-7",
        "database.getObjectId",
        serde_json::json!({ "database": database, "handle": "2F" }),
    );
    assert_eq!(refusal(id_refusal), API_CALL_NO_DOCUMENT);
    let object_refusal = submit(
        &session,
        "id-8",
        "transaction.getObject",
        serde_json::json!({
            "document": "1",
            "transactionId": "tx-5",
            "objectId": "1",
            "mode": "read",
        }),
    );
    assert_eq!(refusal(object_refusal), API_CALL_NO_DOCUMENT);
}
#[test]
pub(crate) fn the_synchronous_read_lane_still_refuses_both_operations() {
    let session = fresh_session();
    let snapshot = session.api_snapshot();
    for operation in [API_CALL_GET_OBJECT_ID, API_CALL_GET_OBJECT] {
        let outcome = dispatch_api_call(
            Some(&snapshot),
            "DatabaseServices",
            operation,
            Some(&serde_json::json!({})),
        );
        assert_eq!(
            refusal(outcome),
            format!("unsupported-runtime: cad_api.DatabaseServices.{operation}"),
            "{operation} is a live-session read, not a snapshot projection"
        );
    }
}
