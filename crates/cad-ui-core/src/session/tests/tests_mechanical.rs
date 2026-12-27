//! The mechanical FeatureManager tree at the session boundary.
//!
//! These contracts pin the **routing** (the session entry and the generic
//! `host_read` envelope answer the same projection) and the no-document empty
//! answer. The projection's own rules (feature order, body statuses, the bound)
//! are covered by the `cad-host` tests; nothing here evaluates a feature.

use super::super::*;
use super::test_support::*;
use crate::host_read::{HostReadAnswer, HostReadRequest};
use crate::mechanical::{MechanicalTreeResponse, MECHANICAL_TREE_KIND};

fn demo_session() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}

fn empty_session() -> CadSession {
    let mut options = options();
    options.document_at_start = StartDocument::Empty;
    CadSession::new(
        options,
        platform(Rc::new(FakeFiles {
            events: RefCell::new(Vec::new()),
        })),
        RenderSessionHandle::default(),
    )
    .expect("empty session builds")
}

#[test]
fn the_session_projects_the_tree_and_the_generic_seam_answers_the_same_rows() {
    let session = demo_session();
    let direct = session.mechanical_tree().expect("the session answers");
    let answer = session
        .host_read(&HostReadRequest::MechanicalTree)
        .expect("the seam answers");
    let HostReadAnswer::MechanicalTree(response) = answer else {
        panic!("a mechanical-tree request must answer a mechanical tree");
    };
    assert_eq!(response, direct);
    assert_eq!(
        response.total,
        response.rows.len(),
        "the demo document is under the bound"
    );
    assert!(!response.truncated);
    for row in &response.rows {
        assert!(
            row.kind == "sketch" || row.kind == "feature" || row.kind == "body",
            "row kind is the closed vocabulary"
        );
        assert!(!row.status.is_empty());
        if row.kind == "sketch" {
            assert!(
                !row.members.is_empty(),
                "a sketch names the lines it selects"
            );
        }
    }
}

#[test]
fn a_session_with_no_document_answers_an_empty_tree() {
    let session = empty_session();
    assert!(
        session.core.controller.borrow().drawing().is_none(),
        "the fixture really starts with no document"
    );
    let expected = MechanicalTreeResponse::default();
    assert_eq!(session.mechanical_tree().expect("no document"), expected);
    assert_eq!(
        session
            .host_read(&HostReadRequest::MechanicalTree)
            .expect("no document is not an error"),
        HostReadAnswer::MechanicalTree(expected),
    );
}

#[test]
fn the_request_kind_is_the_documented_spelling() {
    let value = serde_json::to_value(HostReadRequest::MechanicalTree).expect("serialize");
    assert_eq!(value["kind"], MECHANICAL_TREE_KIND);
    assert_eq!(MECHANICAL_TREE_KIND, "mechanicalTree");
}

fn host_tree_row(
    kind: &'static str,
    token: &str,
    mirrored: bool,
) -> cad_host::MechanicalTreeRow {
    cad_host::MechanicalTreeRow {
        kind,
        id: 1,
        token: token.to_string(),
        status: "ready",
        order: None,
        inputs: 0,
        parameters: 0,
        value: None,
        members: Vec::new(),
        mirrored,
    }
}

#[test]
fn from_host_passes_the_mirrored_marker_and_false_stays_off_the_wire() {
    let response = MechanicalTreeResponse::from_host(cad_host::MechanicalTree {
        revision: 3,
        rows: vec![
            host_tree_row("component", "ordinary", false),
            host_tree_row("component", "reflected", true),
            host_tree_row("body", "solid", false),
        ],
        total: 3,
        truncated: false,
    });
    assert!(!response.rows[0].mirrored);
    assert!(response.rows[1].mirrored);
    assert!(!response.rows[2].mirrored);
    let value = serde_json::to_value(&response).expect("serialize");
    assert!(
        value["rows"][0].get("mirrored").is_none(),
        "an ordinary row keeps the existing wire shape"
    );
    assert_eq!(value["rows"][1]["mirrored"], true);
    assert!(value["rows"][2].get("mirrored").is_none());
    let decoded: MechanicalTreeResponse = serde_json::from_value(value).expect("decode");
    assert_eq!(decoded, response);
}

#[test]
fn a_wire_row_without_the_marker_decodes_as_not_mirrored() {
    let old = serde_json::json!({
        "revision": 1,
        "rows": [{
            "kind": "component", "id": 4, "token": "Bracket", "status": "ready",
            "order": null, "inputs": 0, "parameters": 0
        }],
        "total": 1,
        "truncated": false
    });
    let decoded: MechanicalTreeResponse = serde_json::from_value(old).expect("decode old row");
    assert_eq!(decoded.rows.len(), 1);
    assert!(!decoded.rows[0].mirrored);
    assert_eq!(decoded.rows[0].kind, "component");
}
