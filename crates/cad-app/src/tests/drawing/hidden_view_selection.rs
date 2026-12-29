//! Selecting `DRAWVIEW ... HIDDEN` paired copy layers as one view.
//!
//! A HIDDEN viewport owns exactly two unfrozen copy layers, `VIEW_<dir>` and
//! `VIEW_HIDDEN_<dir>`. `DRAWMODELITEMS`, `DRAWSMARTDIM`, `CENTERMARK` and
//! `CENTERLINE` resolve either layer (and a selection spanning the pair) to
//! that one viewport; old single-copy-layer views behave as before and any
//! other double-layer state keeps the existing refusal and zero-write
//! behavior.

#![allow(unused_imports, unused_macros)]
use super::hidden_view_selection_helpers::*;
use super::hidden_view_selection_helpers::{revision, viewport_transform};
use super::view_curves_helpers::*;
use super::*;

#[test]
fn model_items_with_a_selected_hidden_pair_layer_uses_the_hidden_viewport() {
    let (mut app, mut session) = sheet_app(hidden_fixture());
    make_sheet(&mut app, &mut session);
    let outcome = hidden_view(&mut app, &mut session, "FRONT");
    let diagnostic = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "drawing.view_hidden_created")
        .expect("hidden view diagnostic");
    assert!(
        diagnostic.message.contains("5 visible + 4 hidden rows"),
        "{}",
        diagnostic.message
    );
    assert_eq!(layer_entities(drawing(&app), "VIEW_FRONT").len(), 5);
    assert_eq!(layer_entities(drawing(&app), "VIEW_HIDDEN_FRONT").len(), 4);

    // A HIDDEN view never writes a ROTATE record for either layer.
    let layout = active_layout(&session);
    for name in ["VIEW_FRONT", "VIEW_HIDDEN_FRONT"] {
        assert!(
            !app.drawing_view_rotations.contains_key(&(
                DocumentId(1),
                layout,
                layer_id(&app, name)
            )),
            "{name} must not carry a rotation record"
        );
    }

    let transform = viewport_transform(&app, &session, 1);
    let ((ax, ay), (bx, by), (tx, ty)) =
        expected_dimension_line(&transform, point3(20.0, 0.0, 0.0), point3(30.0, 10.0, 0.0));
    for layer_name in ["VIEW_FRONT", "VIEW_HIDDEN_FRONT"] {
        // Either layer of the pair selects the front viewport; the model LINE
        // is the only supported model source (box mesh and point are skipped).
        let copy = copy_line_id(&app, layer_name, (0.0, 0.0, 0.0), (10.0, 0.0, 0.0));
        let before_count = entity_count(&app);
        let before_revision = revision(&app);
        select(&mut session, &[copy]);
        let outcome = run(
            &mut app,
            &mut session,
            CommandId::DrawModelItems,
            CommandPayload::None,
        )
        .expect("DRAWMODELITEMS with a selected HIDDEN copy layer");
        assert_eq!(outcome.objects.len(), 4, "{layer_name}: dimension rows");
        assert_eq!(entity_count(&app), before_count + 4, "{layer_name}");
        assert_eq!(
            revision(&app),
            Revision(before_revision.0 + 1),
            "{layer_name}: one transaction"
        );
        let written = written_entities(&app, &outcome);
        assert_has_line(&written, (ax, ay), (bx, by), layer_name);
        assert_has_text(&written, "14.14", (tx, ty), layer_name);
        assert_inside(&written, &transform, layer_name);
        let diagnostic = &outcome.diagnostics[0];
        assert_eq!(diagnostic.code, "drawing.model_items");
        assert!(
            diagnostic.message.contains("wrote 1 linear dimension(s)"),
            "{}",
            diagnostic.message
        );
        // One undo removes the whole run; redo restores it.
        run(
            &mut app,
            &mut session,
            CommandId::Undo,
            CommandPayload::None,
        )
        .expect("undo");
        assert_eq!(entity_count(&app), before_count, "{layer_name}: undo");
        run(
            &mut app,
            &mut session,
            CommandId::Redo,
            CommandPayload::None,
        )
        .expect("redo");
        assert_eq!(entity_count(&app), before_count + 4, "{layer_name}: redo");
        run(
            &mut app,
            &mut session,
            CommandId::Undo,
            CommandPayload::None,
        )
        .expect("undo again");
        assert_eq!(
            entity_count(&app),
            before_count,
            "{layer_name}: second undo"
        );
    }
}

#[test]
fn smart_dim_copy_lines_on_either_hidden_pair_layer_use_the_hidden_viewport() {
    let (mut app, mut session) = sheet_app(hidden_fixture());
    make_sheet(&mut app, &mut session);
    hidden_view(&mut app, &mut session, "FRONT");
    let transform = viewport_transform(&app, &session, 1);
    for (layer_name, a, b, expected) in [
        ("VIEW_FRONT", (0.0, 0.0, 0.0), (10.0, 0.0, 0.0), "10.00"),
        ("VIEW_FRONT", (20.0, 0.0, 0.0), (30.0, 10.0, 0.0), "14.14"),
        (
            "VIEW_HIDDEN_FRONT",
            (0.0, 10.0, 0.0),
            (10.0, 10.0, 0.0),
            "10.00",
        ),
        (
            "VIEW_HIDDEN_FRONT",
            (0.0, 0.0, 0.0),
            (0.0, 10.0, 0.0),
            "10.00",
        ),
    ] {
        let copy = copy_line_id(&app, layer_name, a, b);
        let before_count = entity_count(&app);
        let before_revision = revision(&app);
        select(&mut session, &[copy]);
        let outcome = run(
            &mut app,
            &mut session,
            CommandId::DrawSmartDim,
            CommandPayload::None,
        )
        .unwrap_or_else(|error| panic!("DRAWSMARTDIM {layer_name} {a:?}-{b:?}: {error}"));
        assert_eq!(outcome.objects.len(), 4, "{layer_name}: dimension rows");
        assert_eq!(entity_count(&app), before_count + 4);
        assert_eq!(revision(&app), Revision(before_revision.0 + 1));
        let written = written_entities(&app, &outcome);
        let texts = paper_texts(&written);
        assert!(
            texts.iter().any(|text| text == expected),
            "{layer_name}: expected {expected} in {texts:?}"
        );
        assert_inside(&written, &transform, layer_name);
        assert!(
            outcome.diagnostics[0].message.contains("measured"),
            "{}",
            outcome.diagnostics[0].message
        );
        assert!(
            drawing(&app).entity(EntityId(copy)).is_some(),
            "{layer_name}: the copy row stays untouched"
        );
        run(
            &mut app,
            &mut session,
            CommandId::Undo,
            CommandPayload::None,
        )
        .expect("undo");
        assert_eq!(entity_count(&app), before_count);
    }
}

#[test]
fn smart_dim_two_copy_lines_spanning_one_hidden_pair_use_one_viewport() {
    let (mut app, mut session) = sheet_app(hidden_fixture());
    make_sheet(&mut app, &mut session);
    hidden_view(&mut app, &mut session, "FRONT");
    let transform = viewport_transform(&app, &session, 1);
    let visible_bottom = copy_line_id(&app, "VIEW_FRONT", (0.0, 0.0, 0.0), (10.0, 0.0, 0.0));
    let hidden_left = copy_line_id(&app, "VIEW_HIDDEN_FRONT", (0.0, 0.0, 0.0), (0.0, 10.0, 0.0));
    let hidden_top = copy_line_id(
        &app,
        "VIEW_HIDDEN_FRONT",
        (0.0, 10.0, 0.0),
        (10.0, 10.0, 0.0),
    );

    // Perpendicular lines from the visible and hidden layers: one angle
    // dimension through the shared front viewport.
    let before_count = entity_count(&app);
    select(&mut session, &[visible_bottom, hidden_left]);
    let outcome = run(
        &mut app,
        &mut session,
        CommandId::DrawSmartDim,
        CommandPayload::None,
    )
    .expect("angle across the HIDDEN pair");
    assert_eq!(outcome.objects.len(), 2, "angle arc and angle text");
    let written = written_entities(&app, &outcome);
    let texts = paper_texts(&written);
    assert!(texts.iter().any(|text| text == "90.00°"), "{texts:?}");
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("measured angle 90.00 degrees"),
        "{}",
        outcome.diagnostics[0].message
    );
    let center = transform.model_to_paper(point3(0.0, 0.0, 0.0));
    assert!(
        written.iter().any(|entity| matches!(
            &entity.geometry,
            SemanticGeometry::Arc { center: c, radius, .. }
                if close(c.x, center.x) && close(c.y, center.y) && close(*radius, 12.0)
        )),
        "angle arc centered at the mapped copy intersection"
    );
    assert_inside(&written, &transform, "angle across pair");
    run(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(entity_count(&app), before_count);

    // Parallel lines from the two layers: the distance path through the same
    // viewport, measured from the copy geometry (10.00 model units).
    select(&mut session, &[visible_bottom, hidden_top]);
    let outcome = run(
        &mut app,
        &mut session,
        CommandId::DrawSmartDim,
        CommandPayload::None,
    )
    .expect("parallel distance across the HIDDEN pair");
    assert_eq!(outcome.objects.len(), 4, "dimension line, ticks and text");
    let written = written_entities(&app, &outcome);
    let texts = paper_texts(&written);
    assert!(texts.iter().any(|text| text == "10.00"), "{texts:?}");
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("measured distance 10.00 model units between two parallel lines"),
        "{}",
        outcome.diagnostics[0].message
    );
    assert_inside(&written, &transform, "parallel across pair");
    run(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(entity_count(&app), before_count);
}

#[test]
fn centerline_on_hidden_pair_lines_writes_one_paper_line_and_undoes_once() {
    let (mut app, mut session) = sheet_app(hidden_fixture());
    make_sheet(&mut app, &mut session);
    hidden_view(&mut app, &mut session, "FRONT");
    let layout = active_layout(&session);
    let transform = viewport_transform(&app, &session, 1);
    let visible_bottom = copy_line_id(&app, "VIEW_FRONT", (0.0, 0.0, 0.0), (10.0, 0.0, 0.0));
    let visible_top = copy_line_id(&app, "VIEW_FRONT", (0.0, 10.0, 0.0), (10.0, 10.0, 0.0));
    let hidden_bottom = copy_line_id(&app, "VIEW_HIDDEN_FRONT", (0.0, 0.0, 0.0), (10.0, 0.0, 0.0));
    let hidden_top = copy_line_id(
        &app,
        "VIEW_HIDDEN_FRONT",
        (0.0, 10.0, 0.0),
        (10.0, 10.0, 0.0),
    );
    let expected_start = transform.model_to_paper(point3(0.0, 5.0, 0.0));
    let expected_end = transform.model_to_paper(point3(10.0, 5.0, 0.0));
    for (ids, what) in [
        ([hidden_bottom, hidden_top], "two hidden-layer lines"),
        ([visible_bottom, hidden_top], "visible + hidden pair lines"),
        ([visible_bottom, visible_top], "two visible-layer lines"),
    ] {
        let before_count = entity_count(&app);
        let before_revision = revision(&app);
        select(&mut session, &ids);
        let outcome = center_line(&mut app, &mut session)
            .unwrap_or_else(|error| panic!("CENTERLINE {what}: {error}"));
        assert_eq!(outcome.objects.len(), 1, "{what}: one paper LINE");
        assert_eq!(entity_count(&app), before_count + 1);
        assert_eq!(revision(&app), Revision(before_revision.0 + 1), "{what}");
        let written = written_entities(&app, &outcome);
        assert_eq!(written[0].layer, LayerId(0), "{what}: layer 0");
        assert_eq!(written[0].space, SpaceId::Paper(layout), "{what}: paper");
        assert_eq!(written[0].draw_order, 805, "{what}: draw order");
        assert_has_line(
            &written,
            (expected_start.x, expected_start.y),
            (expected_end.x, expected_end.y),
            what,
        );
        // The copy rows are untouched and one undo removes the paper line.
        for id in ids {
            assert!(drawing(&app).entity(EntityId(id)).is_some(), "{what}");
        }
        run(
            &mut app,
            &mut session,
            CommandId::Undo,
            CommandPayload::None,
        )
        .expect("undo");
        assert_eq!(entity_count(&app), before_count);
    }
}

#[test]
fn centermark_on_a_hidden_pair_circle_uses_the_pair_viewport() {
    // Synthetic pair viewport: layer 0 frozen, VIEW_FRONT + VIEW_HIDDEN_FRONT
    // unfrozen, stored planar scale 2 (model -> paper is /2). The CIRCLE copy
    // sits on the hidden layer at model (40, 60) radius 10, so its paper image
    // is centre (20, 30), radius 5 and the default arm is 0.5 paper mm.
    let (mut app, mut session) = sheet_with(
        &[
            (LayerId(0), "0", true),
            (LayerId(1), "VIEW_FRONT", true),
            (LayerId(2), "VIEW_HIDDEN_FRONT", true),
        ],
        vec![rect_viewport(((0.0, 0.0), (100.0, 50.0)), &[LayerId(0)])],
        vec![copy_circle_entity(40, LayerId(2), (40.0, 60.0), 10.0)],
    );
    let layout = active_layout(&session);
    let before_count = entity_count(&app);
    let before_revision = revision(&app);
    select(&mut session, &[40]);
    let outcome = center_mark(&mut app, &mut session, center_mark_payload(None, None))
        .expect("CENTERMARK on a hidden-pair CIRCLE copy");
    assert_eq!(outcome.objects.len(), 2, "two crossing paper lines");
    assert_eq!(entity_count(&app), before_count + 2);
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));
    let written = written_entities(&app, &outcome);
    for entity in &written {
        assert_eq!(entity.layer, LayerId(0));
        assert_eq!(entity.space, SpaceId::Paper(layout));
        assert_eq!(entity.draw_order, 805);
    }
    assert_has_line(
        &written,
        (19.5, 30.0),
        (20.5, 30.0),
        "centermark horizontal",
    );
    assert_has_line(&written, (20.0, 29.5), (20.0, 30.5), "centermark vertical");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "centermark.applied"),
        "centermark.applied diagnostic"
    );
    run(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(entity_count(&app), before_count);
}

#[test]
fn centermark_on_hidden_pair_lines_keeps_unsupported_and_slot_refusals() {
    let (mut app, mut session) = sheet_app(hidden_fixture());
    make_sheet(&mut app, &mut session);
    hidden_view(&mut app, &mut session, "FRONT");
    let hidden_bottom = copy_line_id(&app, "VIEW_HIDDEN_FRONT", (0.0, 0.0, 0.0), (10.0, 0.0, 0.0));
    // A LINE is not a CIRCLE/ARC: the pair is now recognized, so the old
    // geometry refusal (not the paper-space gate) is reported.
    select(&mut session, &[hidden_bottom]);
    assert_refused(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::CenterMark),
        center_mark_payload(None, None),
        "centermark.unsupported",
        "CENTERMARK supports CIRCLE and ARC only",
        "CENTERMARK hidden LINE copy",
    );
    // HIDDEN HLR emits only LINE runs, so a 4-row SLOT selection across the
    // pair reaches the slot shape check and is refused by name.
    let visible_bottom = copy_line_id(&app, "VIEW_FRONT", (0.0, 0.0, 0.0), (10.0, 0.0, 0.0));
    let visible_top = copy_line_id(&app, "VIEW_FRONT", (0.0, 10.0, 0.0), (10.0, 10.0, 0.0));
    let hidden_top = copy_line_id(
        &app,
        "VIEW_HIDDEN_FRONT",
        (0.0, 10.0, 0.0),
        (10.0, 10.0, 0.0),
    );
    let hidden_left = copy_line_id(&app, "VIEW_HIDDEN_FRONT", (0.0, 0.0, 0.0), (0.0, 10.0, 0.0));
    select(
        &mut session,
        &[visible_bottom, visible_top, hidden_top, hidden_left],
    );
    assert_refused(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::CenterMark),
        center_mark_payload(None, Some(crate::SlotCenterMode::Center)),
        "centermark.slot_selection",
        "slot selection",
        "CENTERMARK SLOT across the hidden pair",
    );
}

#[test]
fn copy_layer_owner_recognizes_only_the_matching_hidden_pair() {
    // The hidden layer name is already a copy-geometry layer (VIEW_ prefix),
    // but it is never accepted as an old `VIEW_<direction>` rotation token.
    assert!(crate::app_drawing_items::is_dimension_copy_layer(
        "VIEW_HIDDEN_FRONT"
    ));
    assert_eq!(
        crate::app_drawing_items_model::view_layer_rotation("VIEW_HIDDEN_FRONT"),
        None
    );
    // Historical single-copy-layer viewport.
    assert_eq!(
        owner_layers(&["0", "VIEW_FRONT"], &[LayerId(0)], LayerId(1)),
        Some((LayerId(1), None))
    );
    // HIDDEN pair: either layer selects the viewport and the visible base.
    for selected in [LayerId(1), LayerId(2)] {
        assert_eq!(
            owner_layers(
                &["0", "VIEW_FRONT", "VIEW_HIDDEN_FRONT"],
                &[LayerId(0)],
                selected
            ),
            Some((LayerId(1), Some(LayerId(2)))),
            "pair member {selected:?}"
        );
    }
    // Names compare ASCII case-insensitively.
    assert_eq!(
        owner_layers(
            &["0", "view_front", "view_hidden_front"],
            &[LayerId(0)],
            LayerId(2)
        ),
        Some((LayerId(1), Some(LayerId(2))))
    );
    // A third unfrozen copy layer keeps the old ambiguity refusal.
    assert_eq!(
        owner_layers(
            &["0", "VIEW_FRONT", "VIEW_HIDDEN_FRONT", "VIEW_EXTRA"],
            &[LayerId(0)],
            LayerId(1)
        ),
        None
    );
    // Mismatched directions, two plain views and a section mix are refused.
    assert_eq!(
        owner_layers(
            &["0", "VIEW_FRONT", "VIEW_HIDDEN_RIGHT"],
            &[LayerId(0)],
            LayerId(1)
        ),
        None
    );
    assert_eq!(
        owner_layers(
            &["0", "VIEW_FRONT", "VIEW_RIGHT"],
            &[LayerId(0)],
            LayerId(1)
        ),
        None
    );
    assert_eq!(
        owner_layers(&["0", "VIEW_FRONT", "SECTION_1"], &[LayerId(0)], LayerId(1)),
        None
    );
    // A frozen pair member falls back to the old single unfrozen layer (and
    // selecting the frozen layer itself is not mapped).
    assert_eq!(
        owner_layers(
            &["0", "VIEW_FRONT", "VIEW_HIDDEN_FRONT"],
            &[LayerId(0), LayerId(2)],
            LayerId(1)
        ),
        Some((LayerId(1), None))
    );
    assert_eq!(
        owner_layers(
            &["0", "VIEW_FRONT", "VIEW_HIDDEN_FRONT"],
            &[LayerId(0), LayerId(2)],
            LayerId(2)
        ),
        None
    );
    // A lone unfrozen VIEW_HIDDEN_* layer keeps the historical single-layer
    // mapping (rotation lookup still declines it later).
    assert_eq!(
        owner_layers(
            &["0", "VIEW_FRONT", "VIEW_HIDDEN_FRONT"],
            &[LayerId(0), LayerId(1)],
            LayerId(2)
        ),
        Some((LayerId(2), None))
    );
}

#[test]
fn hidden_pair_and_other_double_layer_states_keep_the_old_refusals() {
    // Pair + a user third unfrozen copy layer.
    let (mut app, mut session) = sheet_with(
        &[
            (LayerId(0), "0", true),
            (LayerId(1), "VIEW_FRONT", true),
            (LayerId(2), "VIEW_HIDDEN_FRONT", true),
            (LayerId(3), "VIEW_EXTRA", true),
        ],
        vec![rect_viewport(((0.0, 0.0), (100.0, 50.0)), &[LayerId(0)])],
        vec![
            model_line_entity(50, (0.0, 0.0), (10.0, 0.0)),
            copy_line_entity(60, LayerId(1), (0.0, 0.0), (10.0, 0.0)),
            copy_line_entity(61, LayerId(2), (0.0, 10.0), (10.0, 10.0)),
            copy_line_entity(62, LayerId(3), (0.0, 20.0), (10.0, 20.0)),
        ],
    );
    select(&mut session, &[60]);
    assert_refused(
        &mut app,
        &mut session,
        CommandId::DrawSmartDim,
        CommandPayload::None,
        "drawsmartdim.not_in_view",
        "not visible in the active view",
        "DRAWSMARTDIM pair + third unfrozen layer",
    );
    select(&mut session, &[60, 61]);
    assert_refused(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::CenterLine),
        center_line_payload(),
        "centerline.paper_space",
        "paper-space LINE selections",
        "CENTERLINE pair + third unfrozen layer",
    );

    // Mismatched pair names.
    let (mut app, mut session) = sheet_with(
        &[
            (LayerId(0), "0", true),
            (LayerId(1), "VIEW_FRONT", true),
            (LayerId(2), "VIEW_HIDDEN_RIGHT", true),
        ],
        vec![rect_viewport(((0.0, 0.0), (100.0, 50.0)), &[LayerId(0)])],
        vec![
            copy_line_entity(60, LayerId(1), (0.0, 0.0), (10.0, 0.0)),
            copy_line_entity(61, LayerId(2), (0.0, 10.0), (10.0, 10.0)),
        ],
    );
    select(&mut session, &[60]);
    assert_refused(
        &mut app,
        &mut session,
        CommandId::DrawSmartDim,
        CommandPayload::None,
        "drawsmartdim.not_in_view",
        "not visible in the active view",
        "DRAWSMARTDIM mismatched pair",
    );
    select(&mut session, &[60, 61]);
    assert_refused(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::CenterLine),
        center_line_payload(),
        "centerline.paper_space",
        "paper-space LINE selections",
        "CENTERLINE mismatched pair",
    );

    // A layer-table-hidden hidden layer: the selected hidden copy is refused;
    // the visible layer of the pair still maps and writes its dimension.
    let (mut app, mut session) = sheet_with(
        &[
            (LayerId(0), "0", true),
            (LayerId(1), "VIEW_FRONT", true),
            (LayerId(2), "VIEW_HIDDEN_FRONT", false),
        ],
        vec![rect_viewport(((0.0, 0.0), (100.0, 50.0)), &[LayerId(0)])],
        vec![
            copy_line_entity(60, LayerId(1), (0.0, 0.0), (10.0, 0.0)),
            copy_line_entity(61, LayerId(2), (0.0, 10.0), (10.0, 10.0)),
        ],
    );
    select(&mut session, &[61]);
    assert_refused(
        &mut app,
        &mut session,
        CommandId::DrawSmartDim,
        CommandPayload::None,
        "drawsmartdim.not_in_view",
        "not visible in the active view",
        "DRAWSMARTDIM layer-off hidden pair member",
    );
    select(&mut session, &[60, 61]);
    assert_refused(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::CenterLine),
        center_line_payload(),
        "centerline.paper_space",
        "paper-space LINE selections",
        "CENTERLINE layer-off hidden pair member",
    );
    select(&mut session, &[60]);
    let before_count = entity_count(&app);
    let outcome = run(
        &mut app,
        &mut session,
        CommandId::DrawSmartDim,
        CommandPayload::None,
    )
    .expect("DRAWSMARTDIM visible layer of a pair with its hidden layer off");
    assert_eq!(outcome.objects.len(), 4);
    assert_eq!(entity_count(&app), before_count + 4);
    run(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");

    // Frozen hidden pair member: selecting it is unmapped; the visible member
    // keeps the historical single-layer behavior.
    let (mut app, mut session) = sheet_with(
        &[
            (LayerId(0), "0", true),
            (LayerId(1), "VIEW_FRONT", true),
            (LayerId(2), "VIEW_HIDDEN_FRONT", true),
        ],
        vec![rect_viewport(
            ((0.0, 0.0), (100.0, 50.0)),
            &[LayerId(0), LayerId(2)],
        )],
        vec![
            copy_line_entity(60, LayerId(1), (0.0, 0.0), (10.0, 0.0)),
            copy_line_entity(61, LayerId(2), (0.0, 10.0), (10.0, 10.0)),
        ],
    );
    select(&mut session, &[61]);
    assert_refused(
        &mut app,
        &mut session,
        CommandId::DrawSmartDim,
        CommandPayload::None,
        "drawsmartdim.not_in_view",
        "not visible in the active view",
        "DRAWSMARTDIM frozen hidden pair member",
    );
}

#[test]
fn cross_view_plain_view_and_mixed_model_copy_selections_are_refused() {
    // A HIDDEN pair viewport plus a plain VIEW_RIGHT viewport.
    let (mut app, mut session) = sheet_with(
        &[
            (LayerId(0), "0", true),
            (LayerId(1), "VIEW_FRONT", true),
            (LayerId(2), "VIEW_HIDDEN_FRONT", true),
            (LayerId(3), "VIEW_RIGHT", true),
        ],
        vec![
            rect_viewport(((0.0, 0.0), (100.0, 50.0)), &[LayerId(0), LayerId(3)]),
            rect_viewport(
                ((0.0, 60.0), (100.0, 110.0)),
                &[LayerId(0), LayerId(1), LayerId(2)],
            ),
        ],
        vec![
            model_line_entity(50, (0.0, 30.0), (10.0, 30.0)),
            copy_line_entity(60, LayerId(1), (0.0, 0.0), (10.0, 0.0)),
            copy_line_entity(61, LayerId(2), (0.0, 10.0), (10.0, 10.0)),
            copy_line_entity(62, LayerId(3), (0.0, 20.0), (10.0, 20.0)),
        ],
    );
    // Two copies from different views (pair member + plain view).
    select(&mut session, &[60, 62]);
    assert_refused(
        &mut app,
        &mut session,
        CommandId::DrawSmartDim,
        CommandPayload::None,
        "drawsmartdim.not_in_view",
        "copies from different views",
        "DRAWSMARTDIM hidden pair vs plain view",
    );
    // Model + copy mixed.
    for ids in [[50u128, 60], [60, 50]] {
        select(&mut session, &ids);
        assert_refused(
            &mut app,
            &mut session,
            CommandId::DrawSmartDim,
            CommandPayload::None,
            "drawsmartdim.not_in_view",
            "mixed model and copy geometry",
            "DRAWSMARTDIM model + hidden pair copy",
        );
    }
    // CENTERMARK / CENTERLINE refusals keep the paper-space gate.
    for ids in [[50u128, 60], [60, 62]] {
        select(&mut session, &ids);
        assert_refused(
            &mut app,
            &mut session,
            CommandId::Extended(ExtendedCommandId::CenterMark),
            center_mark_payload(None, None),
            "centermark.paper_space",
            "paper-space CIRCLE/ARC selections",
            "CENTERMARK cross-view/model mix",
        );
        assert_refused(
            &mut app,
            &mut session,
            CommandId::Extended(ExtendedCommandId::CenterLine),
            center_line_payload(),
            "centerline.paper_space",
            "paper-space LINE selections",
            "CENTERLINE cross-view/model mix",
        );
    }

    // Two ordinary single-layer views (VIEW_FRONT + VIEW_RIGHT) stay refused
    // exactly as before the hidden-pair rule.
    let (mut app, mut session) = sheet_with(
        &[
            (LayerId(0), "0", true),
            (LayerId(1), "VIEW_FRONT", true),
            (LayerId(2), "VIEW_RIGHT", true),
        ],
        vec![
            rect_viewport(((0.0, 0.0), (100.0, 50.0)), &[LayerId(0), LayerId(2)]),
            rect_viewport(((0.0, 60.0), (100.0, 110.0)), &[LayerId(0), LayerId(1)]),
        ],
        vec![
            copy_line_entity(60, LayerId(1), (0.0, 0.0), (10.0, 0.0)),
            copy_line_entity(61, LayerId(2), (0.0, 10.0), (10.0, 10.0)),
        ],
    );
    select(&mut session, &[60, 61]);
    assert_refused(
        &mut app,
        &mut session,
        CommandId::DrawSmartDim,
        CommandPayload::None,
        "drawsmartdim.not_in_view",
        "copies from different views",
        "DRAWSMARTDIM two plain views",
    );
    assert_refused(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::CenterLine),
        center_line_payload(),
        "centerline.paper_space",
        "paper-space LINE selections",
        "CENTERLINE two plain views",
    );
}
