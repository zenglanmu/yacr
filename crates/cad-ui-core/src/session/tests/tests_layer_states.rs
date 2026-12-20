//! The layer-state list read (`cad_layer_states` / `kind: "layerStates"`).
//!
//! The projection reads the session-only named layer-state store; no document
//! answers an empty list with the real cap (32). Saving stays the existing
//! `LAYERSTATE` command path. Contract level: no GUI, no GPU.

use super::super::*;
use super::test_support::*;

fn fresh_session() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}

#[test]
fn the_layer_states_request_round_trips_and_has_its_own_no_lane_marker() {
    use crate::host_read::{no_seam_refusal, HostReadAnswer, HostReadRequest};
    assert_eq!(
        HostReadRequest::LayerStates.kind(),
        crate::layer_state::LAYER_STATES_KIND
    );
    assert_eq!(
        serde_json::to_value(&HostReadRequest::LayerStates).unwrap(),
        serde_json::json!({ "kind": "layerStates" })
    );
    let decoded: HostReadRequest =
        serde_json::from_value(serde_json::json!({ "kind": "layerStates" })).expect("decode");
    assert_eq!(decoded, HostReadRequest::LayerStates);
    let answer = HostReadAnswer::LayerStates(crate::layer_state::LayerStatesResponse::default());
    assert!(matches!(answer, HostReadAnswer::LayerStates(_)));
    assert_eq!(
        no_seam_refusal(&HostReadRequest::LayerStates),
        crate::layer_state::LAYER_STATES_UNSUPPORTED
    );
    assert_eq!(
        crate::layer_state::LAYER_STATES_UNSUPPORTED,
        "unsupported-runtime: layerStates"
    );
}

#[test]
fn the_session_projects_the_saved_layer_states_through_the_host_read() {
    let session = fresh_session();
    let empty = session.layer_states();
    assert!(empty.states.is_empty(), "fresh session has no saved states");
    assert_eq!(empty.cap, 32);

    session
        .command("LAYERSTATE SAVE Plan A")
        .expect("save a named layer state");
    let answer = session.layer_states();
    assert_eq!(answer.cap, 32);
    assert_eq!(answer.states.len(), 1);
    assert_eq!(answer.states[0].name, "Plan A");
    assert!(
        answer.states[0].layer_count >= 1,
        "the demo drawing has at least the default layer"
    );
    assert_eq!(answer.states[0].description, "");
    assert_eq!(
        answer.states[0].restore_mask,
        cad_db::LAYER_STATE_RESTORE_MASK_ALL
    );
    assert_eq!(answer.states[0].space_raw, 0);
    assert!(
        !answer.states[0].layers.is_empty(),
        "the captured layer attributes are projected"
    );
    assert!(
        answer.states[0]
            .layers
            .iter()
            .any(|layer| layer.name.is_some()),
        "captured layer ids resolve against the open drawing"
    );

    let routed = session
        .host_read(&crate::host_read::HostReadRequest::LayerStates)
        .expect("session serves the request");
    assert_eq!(
        routed,
        crate::host_read::HostReadAnswer::LayerStates(answer)
    );
}

#[test]
fn typed_layerstate_metadata_and_rename_lines_reach_the_store_and_read_back() {
    let session = fresh_session();
    session
        .command("LAYERSTATE SAVE \"Plan A\" DESCRIPTION \"note one\" MASK 5")
        .expect("save with description and mask");
    let answer = session.layer_states();
    assert_eq!(answer.states.len(), 1);
    assert_eq!(answer.states[0].name, "Plan A");
    assert_eq!(answer.states[0].description, "note one");
    assert_eq!(answer.states[0].restore_mask, 5);
    assert_eq!(answer.states[0].space_raw, 0);
    let layer_count = answer.states[0].layer_count;

    session
        .command("LAYERSTATE RENAME \"Plan A\" \"Plan B\"")
        .expect("rename");
    let answer = session.layer_states();
    assert_eq!(answer.states.len(), 1);
    assert_eq!(answer.states[0].name, "Plan B");
    assert_eq!(answer.states[0].layer_count, layer_count);
    assert_eq!(answer.states[0].description, "note one");
    assert_eq!(answer.states[0].restore_mask, 5);

    session
        .command("LAYERSTATE UPDATE \"Plan B\" DESCRIPTION \"second\" MASK 1023")
        .expect("update metadata");
    let answer = session.layer_states();
    assert_eq!(answer.states[0].name, "Plan B");
    assert_eq!(answer.states[0].description, "second");
    assert_eq!(answer.states[0].restore_mask, 1023);

    // A conflict is the host's named refusal and writes nothing.
    session
        .command("LAYERSTATE SAVE \"Plan C\"")
        .expect("second state");
    let error = session
        .command("LAYERSTATE RENAME \"Plan B\" \"plan c\"")
        .expect_err("name conflict");
    assert!(error.contains("layerstate.name_conflict"), "{error}");
    let answer = session.layer_states();
    assert_eq!(
        answer
            .states
            .iter()
            .map(|row| row.name.as_str())
            .collect::<Vec<_>>(),
        vec!["Plan B", "Plan C"]
    );
    assert_eq!(answer.states[0].description, "second");
    assert_eq!(answer.states[0].restore_mask, 1023);
}

#[test]
fn the_adapter_refuses_a_different_kind_answer() {
    use crate::host_read::{HostReadAnswer, HostReadRequest, HostReads};
    struct Wrong;
    impl HostReads for Wrong {
        fn host_read(&self, _request: &HostReadRequest) -> Result<HostReadAnswer, String> {
            Ok(HostReadAnswer::ParamList(
                crate::param::ParamListResponse::default(),
            ))
        }
    }
    let error = crate::session::host_read::layer_states(&Wrong)
        .expect_err("a wrong kind is a transport fault");
    assert!(
        error.starts_with(crate::host_read::HOST_READ_UNKNOWN_KIND),
        "{error}"
    );
}
