#![allow(unused_imports, unused_macros)]
use super::*;

/// The two reads answer the same object on both paths: the desktop from its
/// owner-tick mirror, the direct sink from the session itself.
#[test]
pub(crate) fn the_control_reads_answer_the_same_object_on_both_paths() {
    let session = session();
    // The browser carrier's read seam omits the local font-directory fields
    // (`DirectReads::settings`); mirror that here so the comparison is the same
    // carrier answer on both paths instead of depending on the host's `fonts/`
    // discovery for the test executable.
    let mut settings = session.settings();
    settings.fonts_dir = None;
    settings.fonts_dir_override = None;
    let layers = session.layers();
    let fonts = session.fonts();
    let api_snapshot = session.api_snapshot();
    let projected = layers.clone().expect("the fixture projects its layers");
    let projected_fonts = fonts.clone().expect("the fixture projects its fonts");
    let mirrored = QueueReads::new(
        Some(&settings),
        Some(&layers),
        Some(&fonts),
        Some(&api_snapshot),
    );
    let direct = DirectReads::new(&session);

    assert_eq!(
        wire::settings(&mirrored).expect("a mirrored snapshot"),
        wire::settings(&direct).expect("the session's own snapshot")
    );
    assert_eq!(
        wire::layers(&mirrored).expect("a mirrored projection"),
        wire::layers(&direct).expect("the session's own projection")
    );
    assert_eq!(
        wire::fonts(&mirrored).expect("a mirrored font registry"),
        wire::fonts(&direct).expect("the session's own font registry")
    );
    assert_eq!(
        wire::api_call(
            &mirrored,
            "ApplicationServices",
            "documentManager.mdiActiveDocument",
            None
        )
        .expect("a mirrored document snapshot"),
        wire::api_call(
            &direct,
            "ApplicationServices",
            "documentManager.mdiActiveDocument",
            None
        )
        .expect("the session's own document snapshot")
    );

    // The dispatcher serves the same JSON for both sources.
    let mut queues = Queues::new(true, false);
    let mut popups = NoPopups;
    let (
        mirrored_settings,
        direct_settings,
        mirrored_layers,
        direct_layers,
        mirrored_fonts,
        direct_fonts,
        mirrored_document,
        direct_document,
    ) = {
        let mut sink = queues.sink();
        (
            dispatch("cad_settings", "{}", &mut sink, &mirrored, &mut popups)
                .expect("the mirrored settings read"),
            dispatch("cad_settings", "{}", &mut sink, &direct, &mut popups)
                .expect("the direct settings read"),
            dispatch("cad_layers", "{}", &mut sink, &mirrored, &mut popups)
                .expect("the mirrored layers read"),
            dispatch("cad_layers", "{}", &mut sink, &direct, &mut popups)
                .expect("the direct layers read"),
            dispatch("cad_fonts", "{}", &mut sink, &mirrored, &mut popups)
                .expect("the mirrored font read"),
            dispatch("cad_fonts", "{}", &mut sink, &direct, &mut popups)
                .expect("the direct font read"),
            dispatch(
                "cad_api_call",
                r#"{"namespace":"ApplicationServices","operation":"documentManager.mdiActiveDocument"}"#,
                &mut sink,
                &mirrored,
                &mut popups,
            )
            .expect("the mirrored document read"),
            dispatch(
                "cad_api_call",
                r#"{"namespace":"ApplicationServices","operation":"documentManager.mdiActiveDocument"}"#,
                &mut sink,
                &direct,
                &mut popups,
            )
            .expect("the direct document read"),
        )
    };
    assert_eq!(mirrored_settings, direct_settings);
    assert_eq!(mirrored_layers, direct_layers);
    assert_eq!(mirrored_fonts, direct_fonts);
    assert_eq!(mirrored_document, direct_document);
    assert_eq!(
        direct_settings,
        serde_json::to_value(&settings).expect("serializes")
    );
    assert_eq!(
        direct_layers,
        serde_json::to_value(&projected).expect("serializes")
    );
    assert_eq!(
        direct_fonts,
        serde_json::to_value(&projected_fonts).expect("serializes")
    );
    // The one served plugin-API operation reports the session's own document.
    // The reply is the `CadApiOutcome` envelope, so the value lives under `value`.
    let document = api_snapshot
        .document
        .as_ref()
        .expect("the fixture session holds a document");
    assert_eq!(direct_document["ok"], serde_json::json!(true));
    assert_eq!(
        direct_document["value"]["document"]["id"],
        serde_json::json!(document.id)
    );
    assert_eq!(
        direct_document["value"]["document"]["name"],
        serde_json::json!("synthetic-four-lines.dwg")
    );
    assert_eq!(
        direct_document["value"]["document"]["isReadOnly"],
        serde_json::json!(false)
    );
    assert_eq!(
        direct_document["value"]["document"]["database"]["id"],
        serde_json::json!(document.database_id)
    );
    assert_eq!(
        direct_document["value"]["document"]["database"]["version"],
        serde_json::json!(document.database_version)
    );

    // The fixture's database id is the one the static matrix revision case
    // names, so that case really is the "match" one (the mismatch case uses 999).
    assert_eq!(document.database_id, "1", "the fixture database id");

    // The other two served reads answer the same object on both sources.
    let documents = |reads: &dyn cad_ui_core::session::ControlReads| {
        wire::api_call(
            reads,
            "ApplicationServices",
            "documentManager.documents",
            None,
        )
        .expect("the envelope")
    };
    let mirrored_documents = documents(&mirrored);
    assert_eq!(mirrored_documents, documents(&direct));
    assert_eq!(
        mirrored_documents.value.expect("a value"),
        serde_json::json!({ "documents": [ document.wire_value() ] })
    );

    let revision_parameters = serde_json::json!({ "database": document.database_id });
    let revision = |reads: &dyn cad_ui_core::session::ControlReads| {
        wire::api_call(
            reads,
            "DatabaseServices",
            "database.revision",
            Some(&revision_parameters),
        )
        .expect("the envelope")
    };
    let mirrored_revision = revision(&mirrored);
    assert_eq!(mirrored_revision, revision(&direct));
    assert_eq!(
        mirrored_revision.value.expect("a value"),
        serde_json::json!({
            "revision": document.database_version.parse::<u64>().expect("a decimal revision"),
        })
    );
}
/// A session that exists **without** a document is a fact, not a wait.
///
/// `None` at the read seam means "no snapshot yet"; a snapshot whose document is
/// `None` answers the real "nothing is open" value for every served read, on both
/// paths: `{"document": null}`, `{"documents": []}`, and `cad_api.no_document`.
#[test]
pub(crate) fn a_session_without_a_document_answers_facts_on_both_paths() {
    let session = session();
    session
        .command("CLOSE")
        .expect("CLOSE is the host's own close command");
    let snapshot = session.api_snapshot();
    assert!(
        snapshot.document.is_none(),
        "the fixture document was really closed"
    );

    // The desktop's owner tick mirrors exactly this snapshot.
    let mirrored = QueueReads::new(None, None, None, Some(&snapshot));
    let direct = DirectReads::new(&session);
    let mut queues = Queues::new(true, false);
    let mut popups = NoPopups;

    let cases: [(&str, &str, Option<Value>, bool, Value); 5] = [
        (
            "ApplicationServices",
            "documentManager.mdiActiveDocument",
            None,
            true,
            serde_json::json!({ "document": null }),
        ),
        (
            "ApplicationServices",
            "documentManager.documents",
            None,
            true,
            serde_json::json!({ "documents": [] }),
        ),
        (
            "DatabaseServices",
            "database.revision",
            Some(serde_json::json!({ "database": "1" })),
            false,
            serde_json::json!(cad_ui_core::session::API_CALL_NO_DOCUMENT),
        ),
        (
            "DatabaseServices",
            "database.symbolTables",
            Some(serde_json::json!({ "database": "1" })),
            false,
            serde_json::json!(cad_ui_core::session::API_CALL_NO_DOCUMENT),
        ),
        (
            "EditorInput",
            "editor.currentSelection",
            None,
            false,
            serde_json::json!(cad_ui_core::session::API_CALL_NO_DOCUMENT),
        ),
    ];
    for (namespace, operation, parameters, expects_value, expected) in cases {
        let args = serde_json::json!({
            "namespace": namespace,
            "operation": operation,
            "parameters": &parameters,
        })
        .to_string();
        let (mirror_answer, direct_answer) = {
            let mut sink = queues.sink();
            (
                dispatch("cad_api_call", &args, &mut sink, &mirrored, &mut popups)
                    .expect("the mirrored answer"),
                dispatch("cad_api_call", &args, &mut sink, &direct, &mut popups)
                    .expect("the direct answer"),
            )
        };
        assert_eq!(mirror_answer, direct_answer, "{namespace}.{operation}");
        if expects_value {
            assert_eq!(mirror_answer["ok"], serde_json::json!(true));
            assert_eq!(mirror_answer["value"], expected);
        } else {
            // A document-scoped read has nothing to report: an explicit refusal.
            assert_eq!(mirror_answer["ok"], serde_json::json!(false));
            assert_eq!(mirror_answer["error"], expected);
        }

        // The shared `wire::*` function answers the same object on both sources.
        assert_eq!(
            wire::api_call(&mirrored, namespace, operation, parameters.as_ref())
                .expect("the mirrored envelope"),
            wire::api_call(&direct, namespace, operation, parameters.as_ref())
                .expect("the direct envelope")
        );
    }
}
/// The `database.symbolTables` read is the same derived projection on both paths,
/// and it reports the drawing's real tables (never an invented row).
#[test]
pub(crate) fn the_symbol_tables_projection_is_the_same_object_on_both_paths() {
    let session = session();
    let snapshot = session.api_snapshot();
    let database = snapshot
        .document
        .as_ref()
        .expect("the fixture session holds a document")
        .database_id
        .clone();
    let parameters = serde_json::json!({ "database": database });
    let mirrored = QueueReads::new(None, None, None, Some(&snapshot));
    let direct = DirectReads::new(&session);
    let mut queues = Queues::new(true, false);
    let mut popups = NoPopups;
    let args = serde_json::json!({
        "namespace": "DatabaseServices",
        "operation": "database.symbolTables",
        "parameters": &parameters,
    })
    .to_string();
    let (mirror_answer, direct_answer) = {
        let mut sink = queues.sink();
        (
            dispatch("cad_api_call", &args, &mut sink, &mirrored, &mut popups)
                .expect("the mirrored answer"),
            dispatch("cad_api_call", &args, &mut sink, &direct, &mut popups)
                .expect("the direct answer"),
        )
    };
    assert_eq!(mirror_answer, direct_answer);
    assert_eq!(mirror_answer["ok"], serde_json::json!(true));

    let value = &mirror_answer["value"];
    assert_eq!(value["blockTable"]["name"], serde_json::json!("blocks"));
    assert_eq!(value["layerTable"]["name"], serde_json::json!("layers"));
    let blocks = value["blockTable"]["records"]
        .as_array()
        .expect("a block record list");
    assert!(
        blocks.is_empty(),
        "the synthetic fixture declares no user blocks (spaces are not blocks)"
    );
    for block in blocks {
        assert_eq!(
            block["isLayout"],
            serde_json::json!(false),
            "cad-db spaces are not blocks"
        );
        let origin = block["origin"].as_array().expect("a base point");
        assert_eq!(origin.len(), 3, "the base point has three numbers");
        assert!(origin.iter().all(serde_json::Value::is_number));
        assert!(block["name"].is_string(), "a named block");
    }
    let layers = value["layerTable"]["records"]
        .as_array()
        .expect("a layer record list");
    assert!(!layers.is_empty(), "the fixture drawing has a layer table");
    for layer in layers {
        assert!(layer["name"].is_string());
        assert!(layer["visible"].is_boolean());
        assert!(layer["locked"].is_boolean());
        assert!(layer["frozen"].is_boolean());
        assert!(layer["linetype"].is_string());
        assert!(
            layer["color"]["aci"].is_number() || layer["color"]["aci"].is_null(),
            "an ACI index or the honest null of a true colour"
        );
        let rgb = layer["color"]["rgb"].as_str().expect("an #rrggbb value");
        assert!(rgb.starts_with('#'), "{rgb} is an sRGB value");
        assert_eq!(rgb, rgb.to_lowercase(), "{rgb} is lowercase");
    }
    assert!(
        layers
            .iter()
            .any(|layer| layer["name"] == serde_json::json!("0")),
        "the fixture's layer 0 is listed"
    );
    // The active layer is a real row of the same projection.
    assert_eq!(value["clayer"], serde_json::json!("0"));
}
