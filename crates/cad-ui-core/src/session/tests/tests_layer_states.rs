//! The layer-state list read (`cad_layer_states` / `kind: "layerStates"`).
//!
//! The projection reads the session-only named layer-state store; no document
//! answers an empty list with the real cap (32). Saving stays the existing
//! `LAYERSTATE` command path. Contract level: no GUI, no GPU.

use super::super::*;
use super::test_support::*;
use crate::session::status::{CadLayerStateStatus, CadLayerStates};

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

/// The additive `cad_status.layerStates` block: a live session always
/// publishes the bounded store's summary (empty is a real `states: []` with the
/// fixture cap 32), and a status assembled without a session omits the block
/// instead of inventing an empty store.
#[test]
fn a_live_session_publishes_the_layer_states_block_and_no_session_omits_it() {
    let session = fresh_session();
    let status = session.snapshot(None, None, 0);
    assert_eq!(
        status.layer_states,
        Some(CadLayerStates {
            states: Vec::new(),
            capacity: 32,
        }),
        "a fresh session publishes an empty store with the real cap"
    );
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert_eq!(
        wire["layerStates"],
        serde_json::json!({ "states": [], "capacity": 32 }),
        "{wire}"
    );

    let idle = unsupported_status(None);
    assert!(idle.layer_states.is_none());
    let names = super::tests_text::wire_field_names(&idle);
    assert!(
        !names.iter().any(|name| name == "layerStates"),
        "an absent layer-states block must not serialize: {names:?}"
    );
}

/// Saving, renaming, restoring and deleting through the real command path is
/// reflected in the next snapshot in save order; the block carries the store's
/// layer count and restore mask, and a restore leaves the store itself alone.
#[test]
fn the_layer_states_projection_follows_save_rename_restore_and_delete() {
    let session = fresh_session();
    session
        .command("LAYERSTATESAVE Plan A")
        .expect("save the first state");
    session
        .command("LAYERSTATE SAVE \"Plan B\" DESCRIPTION \"second\" MASK 5")
        .expect("save the second state with metadata");

    let read = session.layer_states();
    let block = session
        .snapshot(None, None, 0)
        .layer_states
        .expect("a live session publishes the block");
    assert_eq!(block.capacity, 32);
    assert_eq!(
        block
            .states
            .iter()
            .map(|state| state.name.as_str())
            .collect::<Vec<_>>(),
        vec!["Plan A", "Plan B"],
        "save order is oldest first"
    );
    assert_eq!(block.states[0].description, "");
    assert_eq!(block.states[0].layer_count, read.states[0].layer_count);
    assert_eq!(
        block.states[0].restore_mask,
        Some(cad_db::LAYER_STATE_RESTORE_MASK_ALL)
    );
    assert_eq!(block.states[1].description, "second");
    assert_eq!(block.states[1].layer_count, read.states[1].layer_count);
    assert_eq!(block.states[1].restore_mask, Some(5));

    session
        .command("LAYERSTATE RENAME \"Plan A\" \"Plan A2\"")
        .expect("rename in place");
    let renamed = session
        .snapshot(None, None, 0)
        .layer_states
        .expect("the block stays published");
    assert_eq!(
        renamed
            .states
            .iter()
            .map(|state| state.name.as_str())
            .collect::<Vec<_>>(),
        vec!["Plan A2", "Plan B"],
        "a rename keeps the state's position"
    );
    assert_eq!(renamed.states[0].description, "");
    assert_eq!(
        renamed.states[0].restore_mask,
        Some(cad_db::LAYER_STATE_RESTORE_MASK_ALL)
    );
    assert_eq!(renamed.states[0].layer_count, read.states[0].layer_count);

    session
        .command("LAYERSTATE RESTORE \"Plan B\"")
        .expect("restore the second state");
    let restored = session
        .snapshot(None, None, 0)
        .layer_states
        .expect("the block stays published");
    assert_eq!(
        restored, renamed,
        "restore writes the layer table, never the stored states"
    );

    session
        .command("LAYERSTATE DELETE Plan A2")
        .expect("delete the first state");
    let deleted = session
        .snapshot(None, None, 0)
        .layer_states
        .expect("the block stays published");
    assert_eq!(deleted.capacity, 32);
    assert_eq!(deleted.states.len(), 1);
    assert_eq!(deleted.states[0].name, "Plan B");
    assert_eq!(deleted.states[0].restore_mask, Some(5));
}

/// The bounded store's cap is the projection's capacity: saving past 32 keeps
/// the newest 32 in order and the block's `capacity` stays the real fixture cap.
#[test]
fn the_layer_states_projection_follows_the_store_cap() {
    let session = fresh_session();
    for index in 0..33 {
        session
            .command(&format!("LAYERSTATESAVE STATE {index}"))
            .expect("save within the store cap");
    }
    let block = session
        .snapshot(None, None, 0)
        .layer_states
        .expect("a live session publishes the block");
    assert_eq!(block.capacity, 32);
    assert_eq!(block.states.len(), 32);
    assert_eq!(block.states[0].name, "STATE 1");
    assert_eq!(block.states[31].name, "STATE 32");
    assert!(
        block.states.iter().all(|state| state.name != "STATE 0"),
        "the oldest state is dropped when the store is full"
    );
}

/// NEW rebuilds the session: the projection is a real empty store again, never
/// the previous drawing's states.
#[test]
fn a_new_document_clears_the_projected_layer_states() {
    let session = fresh_session();
    session
        .command("LAYERSTATESAVE Plan A")
        .expect("save a state");
    assert_eq!(
        session
            .snapshot(None, None, 0)
            .layer_states
            .map(|block| block.states.len()),
        Some(1)
    );
    session.command("NEW").expect("NEW is admitted");
    let after = session
        .snapshot(None, None, 0)
        .layer_states
        .expect("the replacement session still publishes the block");
    assert_eq!(
        after,
        CadLayerStates {
            states: Vec::new(),
            capacity: 32,
        },
        "NEW starts from a fresh empty store"
    );
}

/// The block's wire keys are camelCase and the optional restore mask is a real
/// stored value, not an invented default.
#[test]
fn the_layer_states_status_block_serializes_its_camel_case_shape() {
    let block = CadLayerStates {
        states: vec![
            CadLayerStateStatus {
                name: "Plan A".into(),
                description: "notes".into(),
                layer_count: 5,
                restore_mask: Some(363),
            },
            CadLayerStateStatus {
                name: "Legacy".into(),
                description: String::new(),
                layer_count: 0,
                restore_mask: None,
            },
        ],
        capacity: 32,
    };
    let wire = serde_json::to_value(&block).expect("the block serializes");
    assert_eq!(
        wire,
        serde_json::json!({
            "states": [
                {
                    "name": "Plan A",
                    "description": "notes",
                    "layerCount": 5,
                    "restoreMask": 363
                },
                {
                    "name": "Legacy",
                    "description": "",
                    "layerCount": 0
                }
            ],
            "capacity": 32
        })
    );
}
