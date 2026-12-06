#![allow(unused_imports, unused_macros)]
use super::*;

/// `cad_orbit` is one shared row, registered exactly once, right after the
/// standard views — and the four generated name sets stay in sync.
#[test]
pub(crate) fn cad_orbit_is_registered_once_in_the_shared_set() {
    let names = crate::session::WIRE_COMMAND_NAMES;
    assert_eq!(
        names.iter().filter(|name| **name == "cad_orbit").count(),
        1,
        "cad_orbit must be registered exactly once"
    );
    let position = names
        .iter()
        .position(|name| *name == "cad_orbit")
        .expect("cad_orbit is registered");
    assert_eq!(
        names[position - 1],
        "cad_standard_view",
        "the orbit row sits immediately after the standard-view row"
    );

    assert!(crate::session::SHARED_WIRE_COMMAND_NAMES.contains(&"cad_orbit"));
    assert!(!crate::session::TAURI_ONLY_WIRE_COMMAND_NAMES.contains(&"cad_orbit"));
    assert!(!crate::session::WASM_EXPORT_WIRE_COMMAND_NAMES.contains(&"cad_orbit"));

    // The generated sets stay in sync: no duplicates anywhere, every shared /
    // tauri-only / wasm-export name is in the full list, and the shared + tauri-only
    // rows account for every registered name exactly once.
    let unique: std::collections::BTreeSet<&str> = names.iter().copied().collect();
    assert_eq!(unique.len(), names.len(), "a row is registered twice");
    for set in [
        crate::session::SHARED_WIRE_COMMAND_NAMES,
        crate::session::TAURI_ONLY_WIRE_COMMAND_NAMES,
    ] {
        for name in set {
            assert!(unique.contains(name), "{name} is not in the full registry");
        }
    }
    assert_eq!(
        crate::session::SHARED_WIRE_COMMAND_NAMES.len()
            + crate::session::TAURI_ONLY_WIRE_COMMAND_NAMES.len(),
        names.len(),
        "every row belongs to exactly one transport group"
    );
}
/// The orbit channel's gate order and bound, pinned against the queue sink (the one
/// place a full queue can be reached).
#[test]
pub(crate) fn the_orbit_channel_is_gated_bounded_and_carries_the_delta_verbatim() {
    let mut queues = Queues::new(true, false);
    {
        let mut sink = queues.sink();
        wire::orbit(&mut sink, 0.25, -0.5, None).expect("admitted");
        assert_eq!(sink.pending(Channel::Orbit), 1);
        // The finite check runs before the gate, like the standard view's name parse.
        assert_eq!(
            wire::orbit(&mut sink, f64::NAN, 0.0, None).unwrap_err(),
            wire::ORBIT_ANGLES_NOT_FINITE
        );
        assert_eq!(
            wire::orbit(&mut sink, 0.0, f64::INFINITY, None).unwrap_err(),
            wire::ORBIT_ANGLES_NOT_FINITE
        );
        // An unknown phase token is refused before the queue too, never silently
        // treated as `update`.
        assert_eq!(
            wire::orbit(&mut sink, 0.1, 0.1, Some("rotate")).unwrap_err(),
            wire::ORBIT_UNKNOWN_PHASE
        );
        // A refused request never reaches the queue.
        assert_eq!(sink.pending(Channel::Orbit), 1);
        while sink.pending(Channel::Orbit) < CAD_ORBIT_CAP {
            wire::orbit(&mut sink, 0.0, 0.0, None).expect("within capacity");
        }
        assert_eq!(
            wire::orbit(&mut sink, 0.0, 0.0, None).expect_err("the queue is full"),
            "CAD orbit queue is full"
        );
    }
    assert_eq!(queues.orbits.len(), CAD_ORBIT_CAP);
    assert_eq!(
        queues.orbits.front(),
        Some(&OrbitDelta {
            yaw: 0.25,
            pitch: -0.5,
            phase: OrbitPhase::Update,
        }),
        "the delta is carried verbatim, no clamp and no normalization"
    );

    // The modal popup gate wins over probe mode, and over a full queue.
    let mut modal = Queues::new(false, true);
    let mut sink = modal.sink();
    assert_eq!(
        wire::orbit(&mut sink, 0.1, 0.1, None).unwrap_err(),
        "popup.modal_open"
    );
    let mut full_modal = Queues::new(true, true);
    for _ in 0..CAD_ORBIT_CAP {
        full_modal.orbits.push_back(OrbitDelta {
            yaw: 0.0,
            pitch: 0.0,
            phase: OrbitPhase::Update,
        });
    }
    let mut sink = full_modal.sink();
    assert_eq!(
        wire::orbit(&mut sink, 0.1, 0.1, None).unwrap_err(),
        "popup.modal_open",
        "a full queue behind an open modal reports the modal reason"
    );

    // With no popup, probe mode is the refusal.
    let mut probe = Queues::new(false, false);
    let mut sink = probe.sink();
    assert_eq!(
        wire::orbit(&mut sink, 0.1, 0.1, None).unwrap_err(),
        "CAD is disabled in probe mode"
    );
    assert!(probe.orbits.is_empty(), "a gated refusal queues nothing");
}

// --- cad_select_entities (the BIM panel's selection replacement) ------------
/// The replace-selection channel: the ack is the frozen `{accepted:true}` and the
/// ids travel verbatim onto the desktop queue (no clamp, no rewrite).
#[test]
pub(crate) fn select_entities_queues_the_ids_and_answers_the_frozen_ack() {
    let mut queues = Queues::new(true, false);
    {
        let mut sink = queues.sink();
        let ack = wire::select_entities(&mut sink, vec![7, 9]).expect("two real ids");
        assert!(ack.accepted);
        assert_eq!(
            serde_json::to_value(ack).expect("serializes"),
            serde_json::json!({"accepted": true}),
            "the wire answer is `{{accepted:true}}`, not a count"
        );
        assert_eq!(sink.pending(Channel::Selection), 1);
    }
    assert_eq!(
        queues.selection_requests.front(),
        Some(&vec![
            super::super::super::EntityId(7),
            super::super::super::EntityId(9)
        ]),
        "the ids are carried verbatim, in the caller's order"
    );
}
/// An **empty** request is refused by name and queues nothing: it is a malformed
/// request, never "clear the selection".
#[test]
pub(crate) fn an_empty_selection_request_is_refused_and_queues_nothing() {
    let mut queues = Queues::new(true, false);
    {
        let mut sink = queues.sink();
        assert_eq!(
            wire::select_entities(&mut sink, Vec::new()).unwrap_err(),
            super::super::super::SELECTION_EMPTY
        );
        assert_eq!(super::super::super::SELECTION_EMPTY, "selection.empty");
        assert_eq!(
            sink.pending(Channel::Selection),
            0,
            "a refused request never reaches the queue"
        );
    }
    assert!(queues.selection_requests.is_empty());
}
/// The shared gates apply in the same order as every other CAD mutation, and the
/// selection channel has no content-dependent escape.
#[test]
pub(crate) fn select_entities_is_gated_by_the_modal_popup_then_probe_mode() {
    let mut modal = Queues::new(true, true);
    let mut sink = modal.sink();
    assert_eq!(
        wire::select_entities(&mut sink, vec![1]).unwrap_err(),
        "popup.modal_open"
    );

    let mut probe = Queues::new(false, false);
    let mut sink = probe.sink();
    assert_eq!(
        wire::select_entities(&mut sink, vec![1]).unwrap_err(),
        "CAD is disabled in probe mode"
    );
    assert!(probe.selection_requests.is_empty());
}
/// A sink with **no** selection lane refuses with the stable marker; the wire
/// never turns that into an acknowledgement.
#[test]
pub(crate) fn a_sink_without_a_selection_lane_refuses_with_the_stable_marker() {
    let mut sink = NoSelectionSink;
    assert_eq!(
        wire::select_entities(&mut sink, vec![1]).unwrap_err(),
        wire::SELECT_UNAVAILABLE
    );
    assert_eq!(
        wire::SELECT_UNAVAILABLE,
        "unsupported-runtime: cad_select_entities"
    );
}
/// The minimal [`AdmissionTarget`] of a host that serves no typed CAD mutation:
/// only the required methods exist, so `select_entities` is the trait default.
pub(crate) struct NoSelectionSink;
impl AdmissionTarget for NoSelectionSink {
    fn cad_mode(&self) -> bool {
        true
    }

    fn modal_open(&self) -> bool {
        false
    }

    fn pending(&self, _channel: Channel) -> usize {
        0
    }

    fn command(&mut self, _normalized: String) -> Result<(), String> {
        Ok(())
    }

    fn tool_parameter(
        &mut self,
        _parameter: cad_app::ToolParameter,
        _value: ToolValue,
    ) -> Result<(), String> {
        Ok(())
    }

    fn tool_text(&mut self, _text: String) -> Result<(), String> {
        Ok(())
    }

    fn selected_text(&mut self, _text: String) -> Result<(), String> {
        Ok(())
    }

    fn selected_property(&mut self, _key: String, _value: String) -> Result<(), String> {
        Ok(())
    }

    fn standard_view(&mut self, _view: StandardView) -> Result<(), String> {
        Ok(())
    }

    fn set_view(&mut self, _placement: ViewPlacement) -> Result<(), String> {
        Ok(())
    }

    fn orbit(&mut self, _delta: OrbitDelta) -> Result<(), String> {
        Ok(())
    }

    fn setting(&mut self, _key: CadSettingKey, _value: CadSettingValue) -> Result<(), String> {
        Ok(())
    }

    fn layer_write(&mut self, _write: CadLayerWrite) -> Result<(), String> {
        Ok(())
    }
}
