#![allow(unused_imports, unused_macros)]
use super::*;

/// The `EditorInput.editor.currentSelection` read is the same ordered object-id
/// list on both paths: an empty selection is a fact, and `SELECTALL` really fills
/// the host's selection from the fixture drawing.
#[test]
pub(crate) fn the_current_selection_read_is_the_same_object_on_both_paths() {
    let session = session();
    let empty_snapshot = session.api_snapshot();
    assert!(
        empty_snapshot.selection.is_empty(),
        "a fresh session selects nothing"
    );

    let read = |session: &CadSession, snapshot: &cad_ui_core::session::CadApiSnapshot| {
        let mirrored = QueueReads::new(None, None, None, Some(snapshot));
        let direct = DirectReads::new(session);
        let mut queues = Queues::new(true, false);
        let mut popups = NoPopups;
        let args = r#"{"namespace":"EditorInput","operation":"editor.currentSelection"}"#;
        let mut sink = queues.sink();
        (
            dispatch("cad_api_call", args, &mut sink, &mirrored, &mut popups)
                .expect("the mirrored answer"),
            dispatch("cad_api_call", args, &mut sink, &direct, &mut popups)
                .expect("the direct answer"),
        )
    };

    // Nothing selected: `{"objectIds": []}` on both paths, not a refusal.
    let (mirror_empty, direct_empty) = read(&session, &empty_snapshot);
    assert_eq!(mirror_empty, direct_empty);
    assert_eq!(mirror_empty["ok"], serde_json::json!(true));
    assert_eq!(
        mirror_empty["value"],
        serde_json::json!({ "objectIds": [] })
    );

    // The real current selection: four fixture lines, in selection order.
    session
        .command("SELECTALL")
        .expect("SELECTALL is a host command");
    let snapshot = session.api_snapshot();
    assert_eq!(
        snapshot.selection.len(),
        4,
        "the synthetic fixture holds four lines"
    );
    let (mirror, direct) = read(&session, &snapshot);
    assert_eq!(mirror, direct);
    assert_eq!(mirror["ok"], serde_json::json!(true));
    let ids = mirror["value"]["objectIds"]
        .as_array()
        .expect("an object-id list");
    let expected: Vec<Value> = snapshot
        .selection
        .iter()
        .cloned()
        .map(Value::String)
        .collect();
    assert_eq!(ids, &expected, "selection order, decimal strings");
    for (index, id) in ids.iter().enumerate() {
        let id = id.as_str().expect("a decimal string");
        assert!(
            !id.is_empty() && id.bytes().all(|byte| byte.is_ascii_digit()),
            "{id} is decimal"
        );
        assert!(
            !ids[..index].contains(&Value::String(id.to_string())),
            "each selected entity is named once"
        );
    }
}
/// Before the first owner tick there is no mirror: the read is the explicit
/// `cad_waiting`, never a fabricated default object.
#[test]
pub(crate) fn the_mirrorless_read_answers_cad_waiting() {
    let empty = QueueReads::default();
    assert_eq!(
        wire::settings(&empty).unwrap_err(),
        cad_ui_core::session::CAD_WAITING
    );
    assert_eq!(
        wire::layers(&empty).unwrap_err(),
        cad_ui_core::session::CAD_WAITING
    );
    assert_eq!(
        wire::fonts(&empty).unwrap_err(),
        cad_ui_core::session::CAD_WAITING
    );
    // The plugin-API read has the same "no snapshot yet" answer, inside the
    // outcome envelope — not a fabricated `{"document":null}`.
    let outcome = wire::api_call(
        &empty,
        "ApplicationServices",
        "documentManager.mdiActiveDocument",
        None,
    )
    .expect("the envelope is the reply");
    assert!(!outcome.ok);
    assert_eq!(outcome.value, None);
    assert_eq!(
        outcome.error.as_deref(),
        Some(cad_ui_core::session::CAD_WAITING)
    );
}
/// A mirror refusal is relayed, never replaced by stale rows.
#[test]
pub(crate) fn a_mirror_refusal_is_relayed() {
    let refused: Result<CadLayers, String> = Err("layer.projection_failed: boom".to_string());
    let reads = QueueReads::new(None, Some(&refused), None, None);
    assert_eq!(
        wire::layers(&reads).unwrap_err(),
        "layer.projection_failed: boom"
    );
}
/// Both hosts advertise the **same** command vocabulary and alias table, from the
/// same tables — that is the point of the round.
#[test]
pub(crate) fn both_hosts_advertise_the_same_vocabulary() {
    let expected_commands: Value = serde_json::json!(cad_ui_core::session::admissible_names());
    let expected_aliases: Value = serde_json::json!(cad_ui_core::session::alias_pairs()
        .into_iter()
        .map(|(alias, command)| serde_json::json!({"alias": alias, "command": command}))
        .collect::<Vec<_>>());

    assert_eq!(serde_json::json!(wire::commands()), expected_commands);
    assert_eq!(serde_json::json!(wire::aliases()), expected_aliases);

    // …and through the dispatcher, on both sinks.
    let mut queues = Queues::new(true, false);
    let reads = QueueReads::default();
    let mut popups = NoPopups;
    let (commands, aliases) = {
        let mut sink = queues.sink();
        (
            dispatch("cad_commands", "{}", &mut sink, &reads, &mut popups),
            dispatch("cad_command_aliases", "{}", &mut sink, &reads, &mut popups),
        )
    };
    let session = session();
    let mut direct = DirectSink::new(&session);
    let direct_reads = DirectReads::new(&session);
    assert_eq!(
        commands.expect("the queue path's vocabulary"),
        expected_commands
    );
    assert_eq!(aliases.expect("the queue path's aliases"), expected_aliases);
    assert_eq!(
        dispatch(
            "cad_commands",
            "{}",
            &mut direct,
            &direct_reads,
            &mut popups
        )
        .expect("the direct path's vocabulary"),
        expected_commands
    );
    assert_eq!(
        dispatch(
            "cad_command_aliases",
            "{}",
            &mut direct,
            &direct_reads,
            &mut popups
        )
        .expect("the direct path's aliases"),
        expected_aliases
    );
}
