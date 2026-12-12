#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn fresh_session() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}

#[test]
fn view_range_projects_the_active_2d_viewport_plan_cut() {
    let session = fresh_session();
    assert_eq!(session.snapshot(None, None, 0).view_range, None);
    {
        let mut controller = session.core.controller.borrow_mut();
        let viewport_id = controller.viewport_id;
        let viewport = controller
            .application
            .workspace
            .viewports
            .get_mut(&viewport_id)
            .expect("the viewport");
        viewport.view_range = Some(cad_domain::ViewRange {
            top: 3.0,
            cut: 1.5,
            bottom: 0.0,
            depth: -1.5,
            crop: None,
        });
    }
    assert_eq!(
        session.snapshot(None, None, 0).view_range,
        Some(CadViewRange {
            top: 3.0,
            cut: 1.5,
            bottom: 0.0,
            depth: -1.5,
            crop: None,
        })
    );
}
/// Click at a canvas-logical pixel (a press + its release), the shape a real DOM
/// click produces.
pub(crate) fn click(session: &CadSession, pixel: [f64; 2], sequence: u64) {
    session
        .handle_input(&pointer_at(InputKind::PointerDown, sequence, pixel, None))
        .expect("the press is admitted");
    session
        .handle_input(&pointer_at(InputKind::PointerUp, sequence + 1, pixel, None))
        .expect("the release is admitted");
}
pub(crate) fn text_entities(session: &CadSession) -> Vec<(String, Point3)> {
    let controller = session.core.controller.borrow();
    let drawing = controller.drawing().expect("a document");
    let entities = drawing.model_space();
    entities
        .iter()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, position, .. } => Some((text.clone(), *position)),
            _ => None,
        })
        .collect()
}
#[test]
pub(crate) fn the_text_selector_starts_the_text_kind_with_the_documented_height() {
    let session = fresh_session();
    session.command("TEXT").expect("TEXT is admitted");
    let tool = session
        .snapshot(None, None, 0)
        .tool
        .expect("TEXT starts a tool");
    assert_eq!(tool.key, "draw.text");
    assert_eq!(tool.points, 0);
    assert!(!tool.ready, "no insertion point yet");
    assert!(
        !tool.awaiting_text,
        "the prompt opens only once the point is complete"
    );
    assert_eq!(
        tool.params.text_height,
        Some(cad_app::draw_tool::TEXT_DEFAULT_HEIGHT),
        "the session channel carries the documented default"
    );
}
#[test]
pub(crate) fn awaiting_text_is_projected_and_confirm_is_refused_by_name() {
    let session = fresh_session();
    session.command("TEXT").expect("TEXT is admitted");
    click(&session, [400.0, 300.0], 1);
    let tool = session.snapshot(None, None, 0).tool.expect("the tool");
    assert_eq!(tool.points, 1);
    assert!(
        tool.awaiting_text,
        "one point completes the complement, so the prompt is open"
    );
    assert!(
        !tool.ready,
        "`ready` is false because nothing can be confirmed until the text arrives"
    );

    // `Confirm` while awaiting text must never complete the command.
    let error = session.command("CONFIRM").unwrap_err();
    assert!(error.contains("tool.awaiting_text"), "{error}");
    let tool = session
        .snapshot(None, None, 0)
        .tool
        .expect("the refused confirm keeps the tool");
    assert!(tool.awaiting_text);
    assert!(text_entities(&session).is_empty(), "nothing was written");

    // The first Esc only dismisses focus: the tool stays open and awaiting.
    session
        .dismiss_text_focus()
        .expect("the first Esc is legal");
    let tool = session.snapshot(None, None, 0).tool.expect("still active");
    assert!(tool.awaiting_text, "the tool still awaits its text");

    // The second Esc is the ordinary CANCEL and resets the tool (no transaction).
    session.command("CANCEL").expect("CANCEL");
    assert!(session.snapshot(None, None, 0).tool.is_none());
    assert!(text_entities(&session).is_empty(), "cancel writes nothing");
}
#[test]
pub(crate) fn set_tool_text_is_terminal_and_completes_without_a_second_confirm() {
    let session = fresh_session();
    let before = {
        let controller = session.core.controller.borrow();
        controller.drawing().expect("a document").entity_count()
    };
    session.command("TEXT").expect("TEXT is admitted");
    click(&session, [400.0, 300.0], 1);
    session
        .set_tool_text("Hello")
        .expect("the text is accepted");

    let tool = session.snapshot(None, None, 0).tool;
    assert!(
        tool.is_none(),
        "the committed text completes the tool immediately"
    );
    let texts = text_entities(&session);
    assert_eq!(texts.len(), 1, "exactly one TEXT entity");
    assert_eq!(texts[0].0, "Hello");
    let controller = session.core.controller.borrow();
    let drawing = controller.drawing().expect("a document");
    assert_eq!(
        drawing.entity_count(),
        before + 1,
        "one entity, not a second one"
    );
    assert!(controller.application.can_undo(&controller.document_id));
}
#[test]
pub(crate) fn the_text_refusals_are_named_and_write_nothing() {
    // No tool at all.
    let session = fresh_session();
    let error = session.set_tool_text("Hello").unwrap_err();
    assert!(error.contains("tool.text_not_awaiting"), "{error}");

    // TEXT active but no insertion point yet.
    let session = fresh_session();
    session.command("TEXT").expect("TEXT is admitted");
    let error = session.set_tool_text("Hello").unwrap_err();
    assert!(error.contains("tool.text_points_incomplete"), "{error}");

    // Empty / whitespace-only and over the 1024-character bound.
    for (text, expected) in [
        ("".to_string(), "tool.text_empty"),
        ("   ".to_string(), "tool.text_empty"),
        (
            "a".repeat(cad_app::MAX_TOOL_TEXT_CHARS + 1),
            "tool.text_too_long",
        ),
    ] {
        let session = fresh_session();
        session.command("TEXT").expect("TEXT is admitted");
        click(&session, [400.0, 300.0], 1);
        let error = session.set_tool_text(&text).unwrap_err();
        assert!(error.contains(expected), "expected {expected}, got {error}");
        // The refused text left the prompt open and wrote nothing.
        let tool = session.snapshot(None, None, 0).tool.expect("still active");
        assert!(tool.awaiting_text, "{expected}: the prompt stays open");
        assert!(text_entities(&session).is_empty(), "{expected}: no write");
    }

    // A non-text tool refuses text.
    let session = fresh_session();
    session.command("LINE").expect("LINE is admitted");
    let error = session.set_tool_text("Hello").unwrap_err();
    assert!(error.contains("tool.text_not_awaiting"), "{error}");
}
#[test]
pub(crate) fn the_text_height_parameter_is_present_only_for_the_text_tools() {
    let session = fresh_session();
    session.command("TEXT").expect("TEXT is admitted");
    assert_eq!(
        session
            .snapshot(None, None, 0)
            .tool
            .expect("the tool")
            .params
            .text_height,
        Some(2.5)
    );
    session
        .set_tool_parameter(ToolParameter::TextHeight, ToolValue::Number(5.0))
        .expect("a positive height is accepted");
    assert_eq!(
        session
            .snapshot(None, None, 0)
            .tool
            .expect("the tool")
            .params
            .text_height,
        Some(5.0)
    );
    // MTEXT creates its glyph with the same parameter, so it projects it too.
    session.command("MTEXT").expect("MTEXT is admitted");
    let tool = session.snapshot(None, None, 0).tool.expect("the tool");
    assert_eq!(tool.key, "draw.mtext");
    assert_eq!(
        tool.params.text_height,
        Some(5.0),
        "the shared channel keeps the value across the tool switch"
    );
    // A non-text tool reports `null`, never a stale height.
    session.command("LINE").expect("LINE is admitted");
    assert_eq!(
        session
            .snapshot(None, None, 0)
            .tool
            .expect("the tool")
            .params
            .text_height,
        None
    );
    // The channel refuses non-positive / non-finite values explicitly.
    assert!(session
        .set_tool_parameter(ToolParameter::TextHeight, ToolValue::Number(0.0))
        .is_err());
}
/// The session's created MTEXT entities: stored string, insertion point and the
/// stored wrap width (only `AcDbMText` entities are considered, so a TEXT with
/// the same `Text` geometry is never counted).
pub(crate) fn mtext_entities(session: &CadSession) -> Vec<(String, Point3, Option<f64>)> {
    let controller = session.core.controller.borrow();
    let drawing = controller.drawing().expect("a document");
    drawing
        .model_space()
        .iter()
        .filter(|entity| entity.object.type_key == "AcDbMText")
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text {
                text,
                position,
                wrap_width,
                ..
            } => Some((text.clone(), *position, *wrap_width)),
            _ => None,
        })
        .collect()
}
#[test]
pub(crate) fn the_mtext_selector_starts_the_two_corner_tool_with_the_documented_height() {
    let session = fresh_session();
    session.command("MTEXT").expect("MTEXT is admitted");
    let tool = session
        .snapshot(None, None, 0)
        .tool
        .expect("MTEXT starts a tool");
    assert_eq!(tool.key, "draw.mtext");
    assert_eq!(tool.points, 0, "no corner captured yet");
    assert!(!tool.ready);
    assert!(
        !tool.awaiting_text,
        "the text prompt opens only once both corners are captured"
    );
    assert_eq!(
        tool.params.text_height,
        Some(cad_app::draw_tool::TEXT_DEFAULT_HEIGHT),
        "the same documented default TEXT uses"
    );
}
#[test]
pub(crate) fn mtext_two_corners_then_text_commit_one_acdbmtext() {
    let session = fresh_session();
    let before = {
        let controller = session.core.controller.borrow();
        controller.drawing().expect("a document").entity_count()
    };
    session.command("MTEXT").expect("MTEXT is admitted");
    click(&session, [400.0, 300.0], 1);
    let tool = session.snapshot(None, None, 0).tool.expect("the tool");
    assert_eq!(tool.points, 1);
    assert!(
        !tool.awaiting_text,
        "one corner is not the point complement"
    );

    click(&session, [520.0, 360.0], 3);
    let tool = session.snapshot(None, None, 0).tool.expect("the tool");
    assert_eq!(tool.points, 2);
    assert!(tool.awaiting_text, "the terminal text step is open");
    assert!(
        !tool.ready,
        "`ready` is false because nothing can be confirmed until the text arrives"
    );

    // `Confirm` while awaiting text must never complete the command.
    let error = session.command("CONFIRM").unwrap_err();
    assert!(error.contains("tool.awaiting_text"), "{error}");
    assert!(mtext_entities(&session).is_empty(), "nothing was written");

    // The same terminal text channel TEXT uses; MTEXT accepts a line break.
    session.set_tool_text("A\nB").expect("the text is accepted");
    assert!(
        session.snapshot(None, None, 0).tool.is_none(),
        "the committed text completes the tool immediately"
    );
    let created = mtext_entities(&session);
    assert_eq!(created.len(), 1, "exactly one MTEXT entity");
    let (text, _position, width) = created[0].clone();
    assert_eq!(text, "A\\PB", "the one shared newline policy stores `\\P`");
    let width = width.expect("the two-corner model always stores a width");
    assert!(width.is_finite() && width > 0.0, "{width}");
    let controller = session.core.controller.borrow();
    let drawing = controller.drawing().expect("a document");
    assert_eq!(
        drawing.entity_count(),
        before + 1,
        "one entity, not a second"
    );
    assert!(controller.application.can_undo(&controller.document_id));
}
#[test]
pub(crate) fn mtext_refuses_a_zero_width_rectangle_without_writing() {
    // Two clicks on the same canvas column produce a zero horizontal span: the
    // width is never fabricated, so the host refuses explicitly and the capture
    // stays active for a corrected second corner.
    let session = fresh_session();
    let before = {
        let controller = session.core.controller.borrow();
        (
            controller.drawing().expect("a document").entity_count(),
            controller.drawing().expect("a document").revision(),
        )
    };
    session.command("MTEXT").expect("MTEXT is admitted");
    click(&session, [400.0, 300.0], 1);
    click(&session, [400.0, 360.0], 3);
    // The text step is **terminal**: submitting it commits immediately, so the
    // zero-width refusal surfaces from `cad_set_tool_text` itself.
    let error = session.set_tool_text("ZERO").unwrap_err();
    assert!(error.contains("tool.mtext_zero_rect"), "{error}");
    let controller = session.core.controller.borrow();
    let drawing = controller.drawing().expect("a document");
    assert_eq!((drawing.entity_count(), drawing.revision()), before);
    assert!(!controller.application.can_undo(&controller.document_id));
    drop(controller);
    // The capture is kept so the user can correct the opposite corner.
    assert_eq!(
        session
            .snapshot(None, None, 0)
            .tool
            .expect("still active")
            .key,
        "draw.mtext"
    );
}
/// The single selected `Text` of the demo session, once the test created one.
pub(crate) fn the_created_text(session: &CadSession) -> SelectionRef {
    let controller = session.core.controller.borrow();
    let drawing = controller.drawing().expect("a document");
    let entity = drawing
        .model_space()
        .iter()
        .find(|entity| matches!(entity.geometry, SemanticGeometry::Text { .. }))
        .map(|entity| entity.id)
        .expect("a text entity");
    SelectionRef {
        document: controller.document_id,
        entity,
        instance: InstancePath::default(),
        sub_element: None,
    }
}
#[test]
pub(crate) fn textedit_selector_starts_the_edit_tool_with_no_prefill() {
    let session = fresh_session();
    session.command("TEXTEDIT").expect("TEXTEDIT is admitted");
    let tool = session.snapshot(None, None, 0).tool.expect("the tool");
    assert_eq!(tool.key, "draw.textedit");
    assert_eq!(tool.points, 0);
    assert!(!tool.awaiting_text);
    assert_eq!(
        tool.text_prefill, None,
        "nothing is prefilled before the entity pick resolves"
    );
}
#[test]
pub(crate) fn the_panel_channel_reports_the_round_trippable_text_and_edits_the_selection() {
    let session = fresh_session();
    // Create the entity under test through the ordinary TEXT channel.
    session.command("TEXT").expect("TEXT is admitted");
    click(&session, [400.0, 300.0], 1);
    session.set_tool_text("OLD").expect("the text");
    let reference = the_created_text(&session);
    session
        .core
        .controller
        .borrow_mut()
        .set_selection(vec![reference])
        .expect("the selection");

    // `selection.text` is the round-trippable string, not a display row.
    let status = session.snapshot(None, None, 0);
    assert_eq!(status.selection.count, 1);
    assert_eq!(status.selection.text.as_deref(), Some("OLD"));

    // The panel channel replaces it and the next status carries the new string.
    session.set_selected_text("NEW").expect("the edit");
    let status = session.snapshot(None, None, 0);
    assert_eq!(status.selection.text.as_deref(), Some("NEW"));
    let controller = session.core.controller.borrow();
    let drawing = controller.drawing().expect("a document");
    let texts: Vec<String> = drawing
        .model_space()
        .iter()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(texts, vec!["NEW".to_string()], "one edited entity");
}
