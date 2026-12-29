
/// The option selectors consume the session's **real current selection** and
/// project the real counts onto `cad_status.tool.hatchPick`; no document write,
/// no transaction, named refusals, and Esc drops the options with the capture.
#[test]
fn hatchpick_boundary_option_commands_fill_and_project_the_capture_options() {
    let session = fresh_session();
    session.command("HATCH").expect("HATCH is admitted");
    let tool = session
        .snapshot(None, None, 0)
        .tool
        .expect("the HatchPick capture is live");
    let summary = tool
        .hatch_pick
        .expect("HatchPick projects its option summary");
    assert_eq!(
        summary.boundary_set, None,
        "whole-drawing discovery by default"
    );
    assert_eq!(summary.removed, 0);
    assert_eq!(summary.added, 0);

    // Nothing selected: each selector refuses by its own name and changes
    // nothing (no transaction, no revision bump).
    let revision = session
        .core
        .controller
        .borrow()
        .drawing()
        .expect("the demo document")
        .revision();
    for (selector, code) in [
        (HATCH_BOUNDARY_SET_SELECTOR, "hatch.set_empty"),
        (HATCH_REMOVE_BOUNDARIES_SELECTOR, "hatch.remove_empty"),
        (HATCH_ADD_BOUNDARIES_SELECTOR, "hatch.add_empty"),
    ] {
        let error = session
            .command(selector)
            .expect_err("empty selection refuses");
        assert!(error.contains(code), "{selector}: {error}");
        assert_eq!(
            session
                .core
                .controller
                .borrow()
                .drawing()
                .expect("the demo document")
                .revision(),
            revision
        );
        let summary = session
            .snapshot(None, None, 0)
            .tool
            .expect("capture stays live")
            .hatch_pick
            .expect("summary stays");
        assert_eq!(
            (summary.boundary_set, summary.removed, summary.added),
            (None, 0, 0),
            "a refusal leaves the summary untouched"
        );
    }

    // Boundary Set: the real selection (the demo room's four LINE entities).
    session
        .select_entities(&[EntityId(1), EntityId(2), EntityId(3), EntityId(4)])
        .expect("select real entities");
    session
        .command(HATCH_BOUNDARY_SET_SELECTOR)
        .expect("Boundary Set applies the current selection");
    let summary = session
        .snapshot(None, None, 0)
        .tool
        .unwrap()
        .hatch_pick
        .unwrap();
    assert_eq!(summary.boundary_set, Some(4));
    assert_eq!((summary.removed, summary.added), (0, 0));

    // Remove and Add each consume the new current selection, appending counts.
    session
        .select_entities(&[EntityId(5)])
        .expect("select inner circle");
    session
        .command(HATCH_REMOVE_BOUNDARIES_SELECTOR)
        .expect("Remove Boundaries applies the current selection");
    session
        .select_entities(&[EntityId(6)])
        .expect("select another entity");
    session
        .command(HATCH_ADD_BOUNDARIES_SELECTOR)
        .expect("Add Boundaries applies the current selection");
    let summary = session
        .snapshot(None, None, 0)
        .tool
        .unwrap()
        .hatch_pick
        .unwrap();
    assert_eq!(
        (summary.boundary_set, summary.removed, summary.added),
        (Some(4), 1, 1)
    );
    // The wire shape is camelCase `tool.hatchPick` with the three real counts.
    let tool_json = serde_json::to_value(
        session
            .snapshot(None, None, 0)
            .tool
            .expect("capture stays live"),
    )
    .expect("tool serializes");
    assert_eq!(tool_json["hatchPick"]["boundarySet"], 4);
    assert_eq!(tool_json["hatchPick"]["removed"], 1);
    assert_eq!(tool_json["hatchPick"]["added"], 1);
    assert_eq!(
        session
            .core
            .controller
            .borrow()
            .drawing()
            .expect("the demo document")
            .revision(),
        revision,
        "option selectors never write the document"
    );

    // Another capture kind refuses the selector by name.
    session.command("CANCEL").expect("Esc drops the capture");
    assert!(
        session.snapshot(None, None, 0).tool.is_none(),
        "the capture and its options are gone"
    );
    session.command("LINE").expect("LINE is admitted");
    // A tool that is not HatchPick omits the block entirely (byte-identical
    // status for every other capture).
    let line_tool_json = serde_json::to_value(
        session
            .snapshot(None, None, 0)
            .tool
            .expect("LINE is active"),
    )
    .expect("tool serializes");
    assert!(line_tool_json.get("hatchPick").is_none());
    let error = session
        .command(HATCH_BOUNDARY_SET_SELECTOR)
        .expect_err("LINE is not HatchPick");
    assert!(error.contains("hatch.pick_not_active"), "{error}");
    session.command("CANCEL").expect("cancel LINE");

    // A fresh HATCH capture starts from the whole-drawing default again.
    session.command("HATCH").expect("HATCH is admitted");
    let summary = session
        .snapshot(None, None, 0)
        .tool
        .unwrap()
        .hatch_pick
        .unwrap();
    assert_eq!(
        (summary.boundary_set, summary.removed, summary.added),
        (None, 0, 0)
    );
}

/// End-to-end session path: the options set by the selectors reach the
/// confirmed `HatchPoints` payload and create one hatch (one entity, one undo
/// step), then the capture and its options are gone.
#[test]
fn hatchpick_boundary_set_from_selection_reaches_the_commit_pipeline() {
    let session = fresh_session();
    session
        .select_entities(&[EntityId(1), EntityId(2), EntityId(3), EntityId(4)])
        .expect("select the demo room edges");
    session.command("HATCH").expect("HATCH is admitted");
    session
        .command(HATCH_BOUNDARY_SET_SELECTOR)
        .expect("Boundary Set applies");
    session
        .capture_tool_point(100.0, 100.0, 0.0, false)
        .expect("one internal point inside the room");
    let before = session.snapshot(None, None, 0).entity_count;
    session.command("CONFIRM").expect("Enter applies the fill");
    let after = session.snapshot(None, None, 0);
    assert_eq!(after.tool, None, "the capture ended after the commit");
    assert_eq!(
        after.entity_count,
        before.map(|count| count + 1),
        "exactly one hatch entity was created"
    );
}
