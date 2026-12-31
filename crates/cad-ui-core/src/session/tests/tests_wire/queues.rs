#![allow(unused_imports, unused_macros)]
use super::*;

/// A queue-sink harness: the desktop's bounded family with explicit gate inputs.
pub(crate) struct Queues {
    tool_parameters: Vec<(cad_app::ToolParameter, ToolValue)>,
    tool_inputs: std::collections::VecDeque<wire::ToolInputRequest>,
    tool_texts: Vec<String>,
    selected_texts: Vec<String>,
    selected_properties: Vec<(String, String)>,
    standard_views: std::collections::VecDeque<StandardView>,
    set_views: std::collections::VecDeque<ViewPlacement>,
    pub(crate) orbits: std::collections::VecDeque<OrbitDelta>,
    setting_writes: std::collections::VecDeque<(CadSettingKey, CadSettingValue)>,
    layer_writes: std::collections::VecDeque<CadLayerWrite>,
    application_domains: std::collections::VecDeque<String>,
    api_calls: std::collections::VecDeque<crate::session::CadApiSubmission>,
    api_results: Vec<crate::session::CadApiOutcome>,
    pub(crate) selection_requests: std::collections::VecDeque<Vec<super::super::super::EntityId>>,
    commands: Vec<String>,
    cad_mode: bool,
    modal_open: bool,
}
impl Queues {
    pub(crate) fn new(cad_mode: bool, modal_open: bool) -> Self {
        Self {
            tool_parameters: Vec::new(),
            tool_inputs: std::collections::VecDeque::new(),
            tool_texts: Vec::new(),
            selected_texts: Vec::new(),
            selected_properties: Vec::new(),
            standard_views: std::collections::VecDeque::new(),
            set_views: std::collections::VecDeque::new(),
            orbits: std::collections::VecDeque::new(),
            setting_writes: std::collections::VecDeque::new(),
            layer_writes: std::collections::VecDeque::new(),
            application_domains: std::collections::VecDeque::new(),
            api_calls: std::collections::VecDeque::new(),
            api_results: Vec::new(),
            selection_requests: std::collections::VecDeque::new(),
            commands: Vec::new(),
            cad_mode,
            modal_open,
        }
    }

    pub(crate) fn sink(&mut self) -> wire::QueueSink<'_> {
        wire::QueueSink::new(
            self.cad_mode,
            self.modal_open,
            QueueFamily {
                commands: &mut self.commands,
                tool_parameters: &mut self.tool_parameters,
                tool_inputs: &mut self.tool_inputs,
                tool_texts: &mut self.tool_texts,
                selected_texts: &mut self.selected_texts,
                selected_properties: &mut self.selected_properties,
                standard_views: &mut self.standard_views,
                set_views: &mut self.set_views,
                orbits: &mut self.orbits,
                setting_writes: &mut self.setting_writes,
                layer_writes: &mut self.layer_writes,
                application_domains: &mut self.application_domains,
                api_calls: &mut self.api_calls,
                api_results: &mut self.api_results,
                selection_requests: &mut self.selection_requests,
            },
        )
    }
}
/// The acknowledgement is the frozen `{accepted:true}` object, and nothing else.
#[test]
pub(crate) fn the_acknowledgement_is_accepted_true() {
    let ack = CadCommandAck::accepted();
    assert!(ack.accepted);
    assert_eq!(
        serde_json::to_value(ack).expect("serializes"),
        serde_json::json!({"accepted": true})
    );
}
/// Both vocabulary answers come from the one source table.
#[test]
pub(crate) fn the_vocabulary_and_aliases_are_the_shared_tables() {
    assert_eq!(wire::commands(), super::super::super::admissible_names());
    let expected: Vec<wire::CadCommandAlias> = super::super::super::alias_pairs()
        .into_iter()
        .map(|(alias, command)| wire::CadCommandAlias {
            alias: alias.to_string(),
            command: command.to_string(),
        })
        .collect();
    assert_eq!(wire::aliases(), expected);
    // The wire shape is the frozen camelCase `{alias, command}` row.
    assert_eq!(
        serde_json::to_value(&expected[0]).expect("serializes"),
        serde_json::json!({"alias": expected[0].alias, "command": expected[0].command})
    );
}
/// The **queue bound** is a shared rule applied through the sink's occupancy: a
/// full queue is refused with the same string the concrete-queue `admit_*` uses,
/// before anything is stored.
#[test]
pub(crate) fn a_full_queue_is_refused_through_the_sink_occupancy() {
    // The command channel: full at `CAD_COMMAND_CAP`.
    let mut queues = Queues::new(true, false);
    {
        let mut sink = queues.sink();
        for _ in 1..super::super::super::super::shell::CAD_COMMAND_CAP {
            wire::command(&mut sink, "FIT").expect("within capacity");
        }
        assert_eq!(
            sink.pending(Channel::Command),
            super::super::super::super::shell::CAD_COMMAND_CAP - 1
        );
        wire::command(&mut sink, "FIT").expect("the bound is accepted");
        let refusal = wire::command(&mut sink, "FIT").expect_err("the queue is full");
        assert_eq!(refusal, "CAD command queue is full");
        assert_eq!(
            sink.pending(Channel::Command),
            super::super::super::super::shell::CAD_COMMAND_CAP,
            "a refused request never reaches the queue"
        );
    }
    assert_eq!(
        queues.commands.len(),
        super::super::super::super::shell::CAD_COMMAND_CAP
    );

    // The typed channels report their own bound and their own reason.
    let mut queues = Queues::new(true, false);
    {
        let mut sink = queues.sink();
        for _ in 0..CAD_LAYER_WRITE_CAP {
            wire::set_active_layer(&mut sink, "0").expect("within capacity");
        }
        assert_eq!(
            wire::set_active_layer(&mut sink, "0").expect_err("full"),
            "CAD layer queue is full"
        );
        for _ in 0..CAD_TOOL_PARAMETER_CAP {
            wire::set_tool_parameter(&mut sink, "polygonSides", Some(4.0), None)
                .expect("within capacity");
        }
        assert_eq!(
            wire::set_tool_parameter(&mut sink, "polygonSides", Some(4.0), None).expect_err("full"),
            "CAD tool-parameter queue is full"
        );
        for _ in 0..CAD_SELECTED_TEXT_CAP {
            wire::set_selected_text(&mut sink, "hello").expect("within capacity");
        }
        assert_eq!(
            wire::set_selected_text(&mut sink, "hello").expect_err("full"),
            "CAD selected-text queue is full"
        );
    }
}
/// The shared gate order is the one every host applies: modal popup gate first,
/// then probe mode (never the other way round), and a malformed request is refused
/// before either.
#[test]
pub(crate) fn the_gate_order_is_modal_then_probe_mode() {
    let mut queues = Queues::new(false, true);
    let mut sink = queues.sink();
    assert_eq!(
        wire::command(&mut sink, "FIT").expect_err("a popup owns input"),
        "popup.modal_open"
    );
    assert_eq!(
        wire::set_layer_visible(&mut sink, "0", false).expect_err("a popup owns input"),
        "popup.modal_open"
    );
    assert_eq!(
        wire::standard_view(&mut sink, "nope").expect_err("a bad view"),
        "view.standard_unknown: cad_standard_view has no view 'nope' (expected one of top, \
         bottom, front, back, left, right, isometric)"
    );

    // Same state, but the view is valid: the modal gate still wins over probe mode.
    assert_eq!(
        wire::standard_view(&mut sink, "top").expect_err("a popup owns input"),
        "popup.modal_open"
    );

    // With no popup, probe mode is the refusal.
    let mut probe = Queues::new(false, false);
    let mut sink = probe.sink();
    assert_eq!(
        wire::command(&mut sink, "FIT").expect_err("probe mode"),
        "CAD is disabled in probe mode"
    );
    // `cad_set_setting` is deliberately not behind the modal gate, so the Options
    // dialog can write while it is open; a probe-mode host still refuses it.
    assert_eq!(
        wire::set_setting(&mut sink, "grid", &serde_json::json!(false)).expect_err("probe mode"),
        "CAD is disabled in probe mode"
    );
}
/// The application-domain write is a shared admission: it queues the token, a
/// modal popup refuses it by name, and probe mode has no document to rewrite.
#[test]
pub(crate) fn the_application_domain_write_queues_and_shares_the_gates() {
    let mut queues = Queues::new(true, false);
    wire::set_application_domain(&mut queues.sink(), "bim").expect("admitted");
    assert_eq!(
        queues.application_domains.front().map(String::as_str),
        Some("bim"),
        "the sink stored the token verbatim (validation is the session's)"
    );

    // A modal popup owns input: the chrome change is refused by name.
    let mut modal = Queues::new(true, true);
    assert_eq!(
        wire::set_application_domain(&mut modal.sink(), "bim").expect_err("popup owns input"),
        "domain.busy: a modal popup owns input"
    );
    assert!(modal.application_domains.is_empty());

    // Probe mode has no document, so nothing is queued.
    let mut probe = Queues::new(false, false);
    assert_eq!(
        wire::set_application_domain(&mut probe.sink(), "bim").expect_err("probe mode"),
        "CAD is disabled in probe mode"
    );
    assert!(probe.application_domains.is_empty());

    // An empty token never reaches the session.
    let mut queues = Queues::new(true, false);
    assert_eq!(
        wire::set_application_domain(&mut queues.sink(), "  ").expect_err("empty token"),
        "domain.unknown: empty"
    );
}
/// The two reads are host-served: no mirror is the explicit `cad_waiting`, and a
/// mirror refusal is relayed unchanged.
#[test]
pub(crate) fn the_control_reads_are_explicit_before_and_after_a_mirror_exists() {
    let empty = QueueReads::default();
    assert_eq!(wire::settings(&empty).unwrap_err(), wire::CAD_WAITING);
    assert_eq!(wire::layers(&empty).unwrap_err(), wire::CAD_WAITING);
    assert_eq!(wire::fonts(&empty).unwrap_err(), wire::CAD_WAITING);

    // The plugin-API read has the same "no snapshot yet" answer …
    let waiting = wire::api_call(
        &empty,
        "ApplicationServices",
        "documentManager.mdiActiveDocument",
        None,
    )
    .expect("the reply envelope");
    assert!(!waiting.ok);
    assert_eq!(waiting.value, None);
    assert_eq!(waiting.error.as_deref(), Some(wire::CAD_WAITING));

    let refusal: Result<CadLayers, String> = Err("layer.projection_failed: boom".to_string());
    let reads = QueueReads::new(None, Some(&refusal), None, None);
    assert_eq!(
        wire::layers(&reads).expect_err("relayed, not replaced"),
        "layer.projection_failed: boom"
    );

    // … and a snapshot that exists without a document is a fact, not a wait.
    let snapshot = CadApiSnapshot {
        document: None,
        symbol_tables: None,
        selection: Vec::new(),
        camera: None,
    };
    let answered = QueueReads::new(None, None, None, Some(&snapshot));
    let outcome = wire::api_call(
        &answered,
        "ApplicationServices",
        "documentManager.mdiActiveDocument",
        None,
    )
    .expect("the reply envelope");
    assert!(outcome.ok);
    assert_eq!(outcome.error, None);
    assert_eq!(outcome.value, Some(serde_json::json!({ "document": null })));
}
/// One `cad_api_submit` request for the admission tests.
pub(crate) fn api_submission(request_id: &str) -> CadApiSubmission {
    CadApiSubmission {
        request_id: request_id.to_string(),
        namespace: "DatabaseServices".to_string(),
        operation: "transaction.commit".to_string(),
        parameters: None,
    }
}
/// A bad request id is refused by the shared grammar before it can enter a queue.
#[test]
pub(crate) fn a_bad_request_id_is_refused_before_the_submit_queue() {
    let mut queues = Queues::new(true, false);
    for bad in ["", "bad id", "tab\tid"] {
        let mut sink = queues.sink();
        assert_eq!(
            wire::api_submit(&mut sink, api_submission(bad)).unwrap_err(),
            API_SUBMIT_INVALID_REQUEST,
            "{bad:?}"
        );
    }
    assert!(queues.api_calls.is_empty(), "nothing was queued");
}
/// The submit queue is bounded, and a still-open id is refused by name.
#[test]
pub(crate) fn the_submit_queue_is_bounded_and_refuses_an_open_id() {
    let mut queues = Queues::new(true, false);
    for index in 0..CAD_API_SUBMIT_CAP {
        let mut sink = queues.sink();
        wire::api_submit(&mut sink, api_submission(&format!("r{index}"))).expect("accepted");
    }
    let mut sink = queues.sink();
    assert_eq!(
        wire::api_submit(&mut sink, api_submission("r0")).unwrap_err(),
        API_SUBMIT_DUPLICATE
    );
    assert_eq!(
        wire::api_submit(&mut sink, api_submission("one-more")).unwrap_err(),
        API_SUBMIT_QUEUE_FULL
    );
    assert_eq!(queues.api_calls.len(), CAD_API_SUBMIT_CAP);
}
/// A poll drains every completed outcome (FIFO) and then answers an empty list.
#[test]
pub(crate) fn the_poll_drains_the_completed_results() {
    let mut queues = Queues::new(true, false);
    queues
        .api_results
        .push(CadApiOutcome::value(serde_json::json!({ "first": true })).with_request_id("r1"));
    queues
        .api_results
        .push(CadApiOutcome::refusal("cad_api.no_document").with_request_id("r2"));
    let mut sink = queues.sink();
    let results = wire::api_poll(&mut sink).expect("the poll answer");
    assert_eq!(results.results.len(), 2);
    assert_eq!(results.results[0].request_id.as_deref(), Some("r1"));
    assert_eq!(results.results[1].request_id.as_deref(), Some("r2"));
    assert!(queues.api_results.is_empty(), "drained");

    let mut sink = queues.sink();
    assert!(wire::api_poll(&mut sink)
        .expect("the empty poll answer")
        .results
        .is_empty());
}
/// The read lane's JSON is unchanged: no `requestId` on a read outcome, and the
/// submit outcomes always carry it.
#[test]
pub(crate) fn a_read_outcome_has_no_request_id_and_a_submit_outcome_has_one() {
    let read = serde_json::to_value(CadApiOutcome::value(serde_json::json!({ "x": 1 })))
        .expect("serializes");
    assert!(read.get("requestId").is_none(), "{read}");
    let submit =
        serde_json::to_value(CadApiOutcome::refusal("cad_api.no_document").with_request_id("r1"))
            .expect("serializes");
    assert_eq!(submit["requestId"], serde_json::json!("r1"));
}
/// A host with no popup seam refuses both popup commands with the shared reason and
/// never fabricates an acknowledgement.
#[test]
pub(crate) fn a_host_without_popups_refuses_both_popup_commands() {
    let mut popups = wire::NoPopups;
    assert_eq!(
        wire::open_popup(&mut popups, "about").unwrap_err(),
        wire::POPUP_HOST_UNAVAILABLE
    );
    assert_eq!(
        wire::close_popup(&mut popups).unwrap_err(),
        wire::POPUP_HOST_UNAVAILABLE
    );
}
/// `cad_tool_option` admits the SLICE plane keywords on the existing option
/// lane and queues one `SlicePlane` request per keyword, preserving the
/// existing Close/Undo spellings and refusing unknown options by name.
#[test]
pub(crate) fn cad_tool_option_slice_keywords_queue_a_slice_plane_request() {
    use cad_app::SlicePlane;
    let mut queues = Queues::new(true, false);
    {
        let mut sink = queues.sink();
        for option in ["xy", "YZ", "Z", "View", "3points", "Object", "surface"] {
            wire::tool_option(&mut sink, option).expect("a SLICE plane option is admitted");
        }
        assert_eq!(
            wire::tool_option(&mut sink, "frobnicate").expect_err("unknown option"),
            "tool.option_unknown: cad_tool_option takes close, undo, or a SLICE plane option \
             (3points, xy, yz, zx, zaxis, view, object, surface), got 'frobnicate'"
        );
    }
    assert_eq!(
        queues.tool_inputs.iter().copied().collect::<Vec<_>>(),
        vec![
            wire::ToolInputRequest::SlicePlane(SlicePlane::Xy),
            wire::ToolInputRequest::SlicePlane(SlicePlane::Yz),
            wire::ToolInputRequest::SlicePlane(SlicePlane::ZAxis),
            wire::ToolInputRequest::SlicePlane(SlicePlane::View),
            wire::ToolInputRequest::SlicePlane(SlicePlane::ThreePoints),
            wire::ToolInputRequest::SlicePlane(SlicePlane::Object),
            wire::ToolInputRequest::SlicePlane(SlicePlane::Surface),
        ]
    );
    // The pre-existing option spellings stay Close/Undo.
    let mut queues = Queues::new(true, false);
    {
        let mut sink = queues.sink();
        wire::tool_option(&mut sink, "close").expect("close");
        wire::tool_option(&mut sink, "undo").expect("undo");
    }
    assert_eq!(
        queues.tool_inputs.iter().copied().collect::<Vec<_>>(),
        vec![wire::ToolInputRequest::Close, wire::ToolInputRequest::Undo]
    );
}
