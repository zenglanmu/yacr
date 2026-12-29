
fn bim_request(offset: usize, limit: usize) -> HostReadRequest {
    HostReadRequest::BimQuery {
        filter: BimFilterWire::default(),
        offset,
        limit,
    }
}

fn response() -> BimQueryResponse {
    let page = QueryPage {
        request: QueryRequest {
            document: DocumentId(1),
            revision: Revision(7),
            request: RequestId(1),
            offset: 0,
            limit: 100,
        },
        rows: Vec::new(),
        total: 0,
    };
    query_response(page, &BimSummary::default(), Some(DatabaseId(1)))
}

#[test]
fn a_known_kind_round_trips() {
    let request = bim_request(4, 8);
    assert_eq!(request.kind(), BIM_QUERY_KIND);

    let value = serde_json::to_value(&request).expect("serialize");
    // The tag spelling and the constant are one fact, not two literals.
    assert_eq!(value["kind"], BIM_QUERY_KIND);
    assert_eq!(value["offset"], 4);
    assert_eq!(value["limit"], 8);

    let decoded: HostReadRequest = serde_json::from_value(value).expect("decode");
    assert_eq!(decoded, request);
}

#[test]
fn a_request_without_a_page_window_gets_the_documented_defaults() {
    let mut value = serde_json::to_value(bim_request(0, 0)).expect("serialize");
    let object = value.as_object_mut().expect("an envelope object");
    object.remove("offset");
    object.remove("limit");

    let decoded: HostReadRequest = serde_json::from_value(value).expect("decode");
    assert_eq!(
        decoded,
        bim_request(0, crate::bim::BIM_DEFAULT_LIMIT),
        "offset defaults to 0 and limit to BIM_DEFAULT_LIMIT"
    );
}

#[test]
fn the_answer_round_trips_with_its_kind() {
    let answer = HostReadAnswer::BimQuery(response());

    let value = serde_json::to_value(&answer).expect("serialize");
    assert_eq!(value["kind"], BIM_QUERY_KIND);
    // The inner value is the unchanged `cad_bim_query` answer: the envelope only
    // adds the tag, it never renames a wire field.
    let response_value = serde_json::to_value(response()).expect("serialize");
    for key in [
        "databaseId",
        "revision",
        "offset",
        "limit",
        "rows",
        "summary",
    ] {
        assert_eq!(value[key], response_value[key], "field {key}");
    }

    let decoded: HostReadAnswer = serde_json::from_value(value).expect("decode");
    assert_eq!(decoded, answer);
}

#[test]
fn a_parameter_list_request_serializes_as_just_its_kind() {
    let request = HostReadRequest::ParamList;
    assert_eq!(request.kind(), PARAM_LIST_KIND);
    assert_eq!(PARAM_LIST_KIND, "paramList");

    let value = serde_json::to_value(&request).expect("serialize");
    assert_eq!(value, serde_json::json!({ "kind": PARAM_LIST_KIND }));

    let decoded: HostReadRequest = serde_json::from_value(value).expect("decode");
    assert_eq!(decoded, request);
}

#[test]
fn a_parameter_list_answer_round_trips_with_its_kind() {
    let response = ParamListResponse {
        active: Some("mix".to_string()),
        configurations: vec![crate::param::ParamConfigRow {
            name: "mix".to_string(),
            parent: None,
            description: "Wall thickness variant".to_string(),
            active: true,
            overrides: 1,
            suppressed: 0,
        }],
        rows: vec![ParamListRow {
            seq: 1,
            name: "r".to_string(),
            kind: "length".to_string(),
            unit: Some("mm".to_string()),
            value: 5.0,
            base: 20.0,
            status: "overridden".to_string(),
            configs: vec![crate::param::ParamConfigCell {
                name: "mix".to_string(),
                value: 5.0,
                status: "overridden".to_string(),
            }],
        }],
        total: 1,
    };
    let answer = HostReadAnswer::ParamList(response.clone());
    let value = serde_json::to_value(&answer).expect("serialize");
    assert_eq!(value["kind"], PARAM_LIST_KIND);
    assert_eq!(value["active"], "mix");
    assert_eq!(value["total"], 1);
    assert_eq!(value["rows"][0]["status"], "overridden");
    assert_eq!(value["rows"][0]["seq"], 1);
    assert_eq!(value["rows"][0]["value"], 5.0);
    assert_eq!(value["rows"][0]["base"], 20.0);
    assert_eq!(value["configurations"][0]["name"], "mix");
    assert_eq!(
        value["configurations"][0]["description"],
        "Wall thickness variant"
    );
    assert_eq!(value["configurations"][0]["active"], true);
    assert_eq!(value["rows"][0]["configs"][0]["name"], "mix");
    assert_eq!(value["rows"][0]["configs"][0]["value"], 5.0);
    assert_eq!(value["rows"][0]["configs"][0]["status"], "overridden");
    assert!(value["rows"][0]["configs"].is_array());
    let decoded: HostReadAnswer = serde_json::from_value(value).expect("decode");
    assert_eq!(decoded, answer);

    // An older host answer that predates the description field still decodes:
    // a missing description is the empty string, never an error.
    let mut legacy = serde_json::to_value(&answer).expect("serialize");
    legacy["configurations"][0]
        .as_object_mut()
        .expect("configuration object")
        .remove("description");
    let decoded: HostReadAnswer = serde_json::from_value(legacy).expect("legacy decode");
    let HostReadAnswer::ParamList(list) = decoded else {
        panic!("a parameter-list answer must decode as a parameter list");
    };
    assert_eq!(list.configurations[0].description, "");

    // An even older host answer without the configuration-cell array still
    // decodes: missing `configs` is an empty list, never an error.
    let mut legacy = serde_json::to_value(&answer).expect("serialize");
    legacy["rows"][0]
        .as_object_mut()
        .expect("parameter row object")
        .remove("configs");
    let decoded: HostReadAnswer =
        serde_json::from_value(legacy).expect("legacy decode without configs");
    let HostReadAnswer::ParamList(list) = decoded else {
        panic!("a parameter-list answer must decode as a parameter list");
    };
    assert!(
        list.rows[0].configs.is_empty(),
        "a missing configs field is the empty list"
    );

    // A host answer from before the base column still decodes: a missing
    // `base` is `0.0`, the same fallback the host uses for an unevaluated base.
    let mut legacy = serde_json::to_value(&answer).expect("serialize");
    legacy["rows"][0]
        .as_object_mut()
        .expect("parameter row object")
        .remove("base");
    let decoded: HostReadAnswer =
        serde_json::from_value(legacy).expect("legacy decode without base");
    let HostReadAnswer::ParamList(list) = decoded else {
        panic!("a parameter-list answer must decode as a parameter list");
    };
    assert_eq!(
        list.rows[0].base, 0.0,
        "a missing base field decodes to the host's zero fallback"
    );
}

#[test]
fn an_unknown_host_read_kind_is_refused_by_name() {
    // A future/foreign kind is a mismatch, not "this carrier has no lane": it is
    // named and never coerced into the one kind this build knows.
    let error = serde_json::from_str::<HostReadRequest>(r#"{"kind":"bimSummary"}"#)
        .expect_err("an unknown kind is not a query");
    let text = error.to_string();
    assert!(text.starts_with(HOST_READ_UNKNOWN_KIND), "{text}");
    assert_eq!(HOST_READ_UNKNOWN_KIND, "unsupported-runtime: hostRead.kind");

    // `kind` is required, so a bare object cannot silently become BIM either.
    serde_json::from_str::<HostReadRequest>("{}").expect_err("no kind, no request");
}

#[test]
fn no_seam_refuses_with_the_kinds_own_marker() {
    let error = HostReadSeam::default()
        .read(&bim_request(0, 10))
        .expect_err("no seam installed");
    assert_eq!(error, BIM_UNSUPPORTED);
    assert_eq!(error, "unsupported-runtime: bimQuery");

    // Same answer through the `HostReads` default: a target with no lane needs no
    // impl and still refuses by name.
    struct Vanilla;
    impl HostReads for Vanilla {}
    assert_eq!(
        Vanilla.host_read(&bim_request(0, 10)).expect_err("no lane"),
        BIM_UNSUPPORTED
    );
}

#[test]
fn the_capture_kind_round_trips_and_has_its_own_no_seam_word() {
    use crate::capture::{CaptureResponse, CAPTURE_KIND, CAPTURE_UNSUPPORTED};
    let request = HostReadRequest::Capture;
    assert_eq!(request.kind(), CAPTURE_KIND);
    assert_eq!(CAPTURE_KIND, "capture");
    let value = serde_json::to_value(&request).expect("serialize");
    assert_eq!(value, serde_json::json!({ "kind": CAPTURE_KIND }));
    let decoded: HostReadRequest = serde_json::from_value(value).expect("decode");
    assert_eq!(decoded, request);

    let answer = HostReadAnswer::Capture(CaptureResponse::from_png(10, 20, &[1, 2, 3]));
    let value = serde_json::to_value(&answer).expect("serialize");
    assert_eq!(value["kind"], CAPTURE_KIND);
    assert_eq!(value["width"], 10);
    assert_eq!(value["height"], 20);
    let decoded: HostReadAnswer = serde_json::from_value(value).expect("decode");
    assert_eq!(decoded, answer);

    let error = HostReadSeam::default()
        .read(&HostReadRequest::Capture)
        .expect_err("no seam installed");
    assert_eq!(error, CAPTURE_UNSUPPORTED);
    assert_eq!(error, "unsupported-runtime: capture");
}

#[test]
fn the_full_capture_kind_round_trips_and_has_its_own_no_seam_word() {
    use crate::capture::{CaptureResponse, FULL_CAPTURE_KIND, FULL_CAPTURE_UNSUPPORTED};
    let request = HostReadRequest::FullCapture;
    assert_eq!(request.kind(), FULL_CAPTURE_KIND);
    assert_eq!(FULL_CAPTURE_KIND, "fullCapture");
    let value = serde_json::to_value(&request).expect("serialize");
    assert_eq!(value, serde_json::json!({ "kind": FULL_CAPTURE_KIND }));
    let decoded: HostReadRequest = serde_json::from_value(value).expect("decode");
    assert_eq!(decoded, request);

    let answer = HostReadAnswer::FullCapture(CaptureResponse::from_png(10, 20, &[1, 2, 3]));
    let value = serde_json::to_value(&answer).expect("serialize");
    assert_eq!(value["kind"], FULL_CAPTURE_KIND);
    let decoded: HostReadAnswer = serde_json::from_value(value).expect("decode");
    assert_eq!(decoded, answer);

    let error = HostReadSeam::default()
        .read(&HostReadRequest::FullCapture)
        .expect_err("no seam installed");
    assert_eq!(error, FULL_CAPTURE_UNSUPPORTED);
    assert_eq!(error, "unsupported-runtime: fullCapture");
}

#[test]
fn no_seam_refuses_a_parameter_list_with_its_own_marker() {
    let error = HostReadSeam::default()
        .read(&HostReadRequest::ParamList)
        .expect_err("no seam installed");
    assert_eq!(error, PARAM_LIST_UNSUPPORTED);
    assert_eq!(error, "unsupported-runtime: paramList");
    assert_ne!(error, BIM_UNSUPPORTED, "BIM's word is not a parameter word");
}

#[test]
fn the_action_recorder_kind_round_trips_and_has_its_own_no_seam_word() {
    use crate::host_read::ACTION_RECORDER_KIND;
    let request = HostReadRequest::ActionRecorder;
    assert_eq!(request.kind(), ACTION_RECORDER_KIND);
    assert_eq!(ACTION_RECORDER_KIND, "actionRecorder");
    let value = serde_json::to_value(&request).expect("serialize");
    assert_eq!(value, serde_json::json!({ "kind": ACTION_RECORDER_KIND }));
    let decoded: HostReadRequest = serde_json::from_value(value).expect("decode");
    assert_eq!(decoded, request);

    let answer = HostReadAnswer::ActionRecorder(ActionRecorderSnapshot {
        recording: None,
        macros: vec![ActionMacroSummary {
            name: "door".into(),
            path: Some("/tmp/door.actm.json".into()),
            steps: 2,
        }],
        last_macro: Some("door".into()),
        playback: None,
        last_error: None,
    });
    let value = serde_json::to_value(&answer).expect("serialize");
    assert_eq!(value["kind"], ACTION_RECORDER_KIND);
    assert_eq!(value["macros"][0]["steps"], 2);
    assert_eq!(value["lastMacro"], "door");
    let decoded: HostReadAnswer = serde_json::from_value(value).expect("decode");
    assert_eq!(decoded, answer);

    let error = HostReadSeam::default()
        .read(&HostReadRequest::ActionRecorder)
        .expect_err("no seam installed");
    assert_eq!(error, ACTION_RECORDER_UNSUPPORTED);
    assert_eq!(error, "unsupported-runtime: action-recorder");
    assert_ne!(error, BIM_UNSUPPORTED);
    assert_ne!(error, PARAM_LIST_UNSUPPORTED);
}

#[test]
fn the_layer_states_kind_round_trips_and_has_its_own_no_seam_word() {
    use crate::layer_state::{
        LayerStateRow, LayerStatesResponse, LAYER_STATES_KIND, LAYER_STATES_UNSUPPORTED,
    };
    let request = HostReadRequest::LayerStates;
    assert_eq!(request.kind(), LAYER_STATES_KIND);
    assert_eq!(LAYER_STATES_KIND, "layerStates");
    let value = serde_json::to_value(&request).expect("serialize");
    assert_eq!(value, serde_json::json!({ "kind": LAYER_STATES_KIND }));
    let decoded: HostReadRequest = serde_json::from_value(value).expect("decode");
    assert_eq!(decoded, request);

    let answer = HostReadAnswer::LayerStates(LayerStatesResponse {
        states: vec![LayerStateRow {
            name: "Plan A".into(),
            layer_count: 5,
            description: String::new(),
            restore_mask: cad_db::LAYER_STATE_RESTORE_MASK_ALL,
            space_raw: 0,
            layers: Vec::new(),
        }],
        cap: 32,
    });
    let value = serde_json::to_value(&answer).expect("serialize");
    assert_eq!(value["kind"], LAYER_STATES_KIND);
    assert_eq!(
        value,
        serde_json::json!({
            "kind": "layerStates",
            "states": [{
                "name": "Plan A",
                "layerCount": 5,
                "description": "",
                "restoreMask": 2047,
                "spaceRaw": 0,
                "layers": []
            }],
            "cap": 32
        })
    );
    let decoded: HostReadAnswer = serde_json::from_value(value).expect("decode");
    assert_eq!(decoded, answer);

    let error = HostReadSeam::default()
        .read(&HostReadRequest::LayerStates)
        .expect_err("no seam installed");
    assert_eq!(error, LAYER_STATES_UNSUPPORTED);
    assert_eq!(error, "unsupported-runtime: layerStates");
    assert_ne!(error, BIM_UNSUPPORTED);
    assert_ne!(error, PARAM_LIST_UNSUPPORTED);
}

#[test]
fn the_mechanical_tree_kind_round_trips_and_has_its_own_no_seam_word() {
    let request = HostReadRequest::MechanicalTree;
    assert_eq!(request.kind(), MECHANICAL_TREE_KIND);
    assert_eq!(MECHANICAL_TREE_KIND, "mechanicalTree");
    let value = serde_json::to_value(&request).expect("serialize");
    assert_eq!(value, serde_json::json!({ "kind": MECHANICAL_TREE_KIND }));
    let decoded: HostReadRequest = serde_json::from_value(value).expect("decode");
    assert_eq!(decoded, request);

    let answer = HostReadAnswer::MechanicalTree(MechanicalTreeResponse {
        revision: 4,
        rows: vec![
            MechanicalTreeRow {
                kind: "sketch".into(),
                id: 3,
                token: "sketch".into(),
                status: "ready".into(),
                order: None,
                inputs: 4,
                parameters: 10,
                value: None,
                members: vec![3, 4, 5, 6],
                mirrored: false,
            },
            MechanicalTreeRow {
                kind: "feature".into(),
                id: 7,
                token: "extrude".into(),
                status: "schema_only".into(),
                order: Some(0),
                inputs: 1,
                parameters: 2,
                value: None,
                members: Vec::new(),
                mirrored: false,
            },
            MechanicalTreeRow {
                kind: "body".into(),
                id: 9,
                token: "solid".into(),
                status: "ready".into(),
                order: None,
                inputs: 0,
                parameters: 0,
                value: None,
                members: Vec::new(),
                mirrored: false,
            },
        ],
        total: 3,
        truncated: false,
    });
    let value = serde_json::to_value(&answer).expect("serialize");
    assert_eq!(value["kind"], MECHANICAL_TREE_KIND);
    assert_eq!(value["rows"][0]["kind"], "sketch");
    assert_eq!(value["rows"][0]["members"][2], 5);
    assert_eq!(value["rows"][1]["status"], "schema_only");
    assert_eq!(value["rows"][1]["order"], 0);
    assert!(value["rows"][1].get("members").is_none());
    assert_eq!(value["rows"][2]["order"], serde_json::Value::Null);
    assert_eq!(value["rows"][2]["token"], "solid");
    assert_eq!(value["truncated"], false);
    let decoded: HostReadAnswer = serde_json::from_value(value).expect("decode");
    assert_eq!(decoded, answer);

    let error = HostReadSeam::default()
        .read(&HostReadRequest::MechanicalTree)
        .expect_err("no seam installed");
    assert_eq!(error, MECHANICAL_TREE_UNSUPPORTED);
    assert_eq!(error, "unsupported-runtime: mechanicalTree");
    assert_ne!(error, BIM_UNSUPPORTED);
    assert_ne!(error, PARAM_LIST_UNSUPPORTED);
}
