
#[test]
fn attin_refuses_a_mismatched_block_an_unknown_tag_and_a_duplicate_before_writing() {
    let dir = temp_dir("import-codes");
    let (session, ids) = session_with_inserts(Rc::new(NativeFiles), &[vec![("ROOM", "A")]]);
    let id = ids[0].0;
    for (label, text, code) in [
        (
            "block",
            format!("block,entity,tag,value\r\nOTHER,{id},ROOM,Z\r\n"),
            "attin.block_mismatch",
        ),
        (
            "tag",
            format!("block,entity,tag,value\r\nTITLE,{id},MISSING,Z\r\n"),
            "attin.unknown_tag",
        ),
        (
            "duplicate",
            format!("block,entity,tag,value\r\nTITLE,{id},ROOM,Z\r\nTITLE,{id},ROOM,Y\r\n"),
            "attin.duplicate",
        ),
        (
            "header",
            format!("Block,Entity,Tag,Value\r\nTITLE,{id},ROOM,Z\r\n"),
            "attin.header",
        ),
    ] {
        let path = dir.join(format!("{label}.csv"));
        std::fs::write(&path, text).expect("write the fixture file");
        let revision_before = revision(&session);
        let error = session
            .command(&format!("ATTIN {}", path.display()))
            .expect_err(label);
        assert!(error.contains(code), "{label}: {error}");
        assert_eq!(
            revision(&session),
            revision_before,
            "{label} writes nothing"
        );
        assert_eq!(
            values_of(&session, ids[0]),
            vec![("ROOM".to_string(), "A".to_string())],
            "{label} writes nothing"
        );
    }
}

#[test]
fn attin_reports_a_missing_or_malformed_path_by_name() {
    let dir = temp_dir("import-path");
    let (session, _) = session_with_inserts(Rc::new(NativeFiles), &[vec![("ROOM", "A")]]);
    let error = session
        .command(&format!("ATTIN {}", dir.join("missing.csv").display()))
        .expect_err("no such file");
    assert!(error.contains("attin.read_failed"), "{error}");
    let error = session
        .command(&format!("ATTIN {}", dir.join("attributes.txt").display()))
        .expect_err("not .csv");
    assert!(error.contains("attin.path"), "{error}");
}

#[test]
fn attout_and_attin_are_admitted_argument_selectors() {
    for selector in [ATTOUT_SELECTOR, ATTIN_SELECTOR] {
        assert!(
            crate::session::commands::ARGUMENT_SELECTORS.contains(&selector),
            "{selector} must be an admitted argument form"
        );
        assert!(
            crate::session::commands::COMMAND_TABLE
                .iter()
                .any(|(name, _)| *name == selector),
            "{selector} keeps its canonical command row"
        );
    }
}

/// `cad_status.blockAttributes`: the real definition rows, the selected
/// `INSERT`'s values, and the honest omissions (no selection, no document).
#[test]
fn block_attributes_project_definitions_and_the_selected_insert() {
    let (session, ids) =
        session_with_inserts(Rc::new(NativeFiles), &[vec![("ROOM", "B"), ("FLOOR", "2")]]);
    select(&session, &[ids[0]]);
    let status = session.snapshot(None, None, 0);
    let attributes = status
        .block_attributes
        .as_ref()
        .expect("a document reports the block-attribute rows");
    assert_eq!(attributes.blocks.len(), 1, "one block owns definitions");
    let block = &attributes.blocks[0];
    assert_eq!(block.name.as_deref(), Some("TITLE"));
    assert_eq!(block.reference_count, 1);
    assert_eq!(block.current_space_reference_count, 1);
    let tags: Vec<&str> = block
        .attributes
        .iter()
        .map(|row| row.tag.as_str())
        .collect();
    assert_eq!(tags, vec!["ROOM", "FLOOR"]);
    assert_eq!(block.attributes[0].prompt, "ROOM?");
    assert!(!block.attributes[0].flags.constant);
    let selected = attributes
        .selected_insert
        .as_ref()
        .expect("the one selected INSERT");
    assert_eq!(selected.entity_id, ids[0].0.to_string());
    assert_eq!(selected.block.as_deref(), Some("TITLE"));
    assert_eq!(selected.attributes.len(), 2);
    assert_eq!(selected.attributes[0].prompt.as_deref(), Some("ROOM?"));
    assert_eq!(selected.attributes[0].value, "B");

    // The wire shape is the additive `blockAttributes` key with camelCase rows.
    let value = serde_json::to_value(&status).unwrap();
    assert_eq!(value["blockAttributes"]["blocks"][0]["name"], "TITLE");
    assert_eq!(
        value["blockAttributes"]["blocks"][0]["attributes"][1]["tag"],
        "FLOOR"
    );
    assert_eq!(
        value["blockAttributes"]["selectedInsert"]["attributes"][1]["value"],
        "2"
    );

    // A real typed `EATTEDIT` write is visible on the next status read.
    session
        .command("EATTEDIT TITLE ROOM=C")
        .expect("the selection is one direct INSERT of TITLE");
    let after = session.snapshot(None, None, 0);
    let selected = after
        .block_attributes
        .as_ref()
        .and_then(|rows| rows.selected_insert.as_ref())
        .expect("still selected");
    assert_eq!(selected.attributes[0].value, "C");
    session
        .command("EATTEDIT TITLE ROOM=C BACKWARDS ON UPSIDEDOWN ON")
        .expect("the generation flags are writable from the typed line");
    let flagged = session.snapshot(None, None, 0);
    let selected = flagged
        .block_attributes
        .as_ref()
        .and_then(|rows| rows.selected_insert.as_ref())
        .expect("still selected");
    assert!(selected.attributes[0].text.backwards);
    assert!(selected.attributes[0].text.upside_down);
    let wire = serde_json::to_value(&flagged).unwrap();
    assert_eq!(
        wire["blockAttributes"]["selectedInsert"]["attributes"][0]["text"]["backwards"].as_bool(),
        Some(true)
    );
    assert_eq!(
        wire["blockAttributes"]["selectedInsert"]["attributes"][0]["text"]["upsideDown"].as_bool(),
        Some(true)
    );

    // No selection: the block rows stay, `selectedInsert` is omitted (never an
    // empty object that could be mistaken for a selected reference).
    select(&session, &[]);
    let cleared = serde_json::to_value(session.snapshot(None, None, 0)).unwrap();
    assert_eq!(cleared["blockAttributes"]["blocks"][0]["name"], "TITLE");
    assert!(cleared["blockAttributes"].get("selectedInsert").is_none());
}
