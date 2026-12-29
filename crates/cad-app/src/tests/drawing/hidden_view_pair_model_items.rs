//! `DRAWMODELITEMS` with a selection spanning both layers of one
//! `DRAWVIEW ... HIDDEN` pair (`VIEW_<dir>` + `VIEW_HIDDEN_<dir>`).
//!
//! A multi-entity selection whose copy layers all belong to the same
//! `CopyLayers` pairing maps through that pair's viewport. Cross-pairing,
//! pair + plain view, mismatched names and mixed model/copy selections keep
//! the historical first-supported-view fallback.

#![allow(unused_imports, unused_macros)]
use super::hidden_view_selection_helpers::*;
use super::hidden_view_selection_helpers::{revision, viewport_transform};
use super::view_curves_helpers::*;
use super::*;

fn written_rows(app: &Application, outcome: &CommandOutcome) -> Vec<String> {
    let mut rows: Vec<String> = written_entities(app, outcome)
        .iter()
        .map(|entity| format!("{:?}:{:?}", entity.space, entity.geometry))
        .collect();
    rows.sort();
    rows
}

fn line_copy_ids(app: &Application, layer_name: &str) -> Vec<u128> {
    layer_entities(drawing(app), layer_name)
        .iter()
        .filter(|entity| matches!(&entity.geometry, SemanticGeometry::Line { .. }))
        .map(|entity| entity.id.0)
        .collect()
}

#[test]
fn model_items_with_both_hidden_pair_layers_selected_uses_the_pair_viewport() {
    let (mut app, mut session) = sheet_app(hidden_fixture());
    make_sheet(&mut app, &mut session);
    hidden_view(&mut app, &mut session, "FRONT");
    let visible_ids = line_copy_ids(&app, "VIEW_FRONT");
    let hidden_ids = line_copy_ids(&app, "VIEW_HIDDEN_FRONT");
    assert!(
        visible_ids.len() >= 2,
        "fixture needs multiple visible copy lines"
    );
    assert!(!hidden_ids.is_empty(), "fixture needs a hidden copy line");

    let transform = viewport_transform(&app, &session, 1);
    let ((ax, ay), (bx, by), (tx, ty)) =
        expected_dimension_line(&transform, point3(20.0, 0.0, 0.0), point3(30.0, 10.0, 0.0));
    let before_count = entity_count(&app);
    let before_revision = revision(&app);
    select(
        &mut session,
        &[visible_ids[0], visible_ids[1], hidden_ids[0]],
    );
    let outcome = run(
        &mut app,
        &mut session,
        CommandId::DrawModelItems,
        CommandPayload::None,
    )
    .expect("DRAWMODELITEMS with both HIDDEN pair layers selected");
    assert_eq!(
        outcome.objects.len(),
        4,
        "the model LINE still writes one 4-row linear dimension"
    );
    assert_eq!(entity_count(&app), before_count + 4);
    assert_eq!(
        revision(&app),
        Revision(before_revision.0 + 1),
        "one transaction"
    );
    let written = written_entities(&app, &outcome);
    assert_has_line(&written, (ax, ay), (bx, by), "pair multi-selection");
    assert_has_text(&written, "14.14", (tx, ty), "pair multi-selection");
    assert_inside(&written, &transform, "pair multi-selection");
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
    assert_eq!(entity_count(&app), before_count);
    run(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo");
    assert_eq!(entity_count(&app), before_count + 4);
}

fn assert_fallback_matches_unselected(
    mut build: impl FnMut() -> (Application, SessionState),
    selected_ids: impl Fn(&Application) -> Vec<u128>,
    what: &str,
) {
    let (mut base_app, mut base_session) = build();
    let base = run(
        &mut base_app,
        &mut base_session,
        CommandId::DrawModelItems,
        CommandPayload::None,
    )
    .unwrap_or_else(|error| panic!("{what}: baseline DRAWMODELITEMS: {error}"));
    let baseline_rows = written_rows(&base_app, &base);
    let baseline_count = base.objects.len();
    let baseline_message = base.diagnostics[0].message.clone();

    let (mut app, mut session) = build();
    let ids = selected_ids(&app);
    assert!(!ids.is_empty(), "{what}: selection fixture is empty");
    select(&mut session, &ids);
    let outcome = run(
        &mut app,
        &mut session,
        CommandId::DrawModelItems,
        CommandPayload::None,
    )
    .unwrap_or_else(|error| panic!("{what}: selected DRAWMODELITEMS: {error}"));
    assert_eq!(
        outcome.objects.len(),
        baseline_count,
        "{what}: object count"
    );
    assert_eq!(
        written_rows(&app, &outcome),
        baseline_rows,
        "{what}: written rows stay identical to the unselected first-view fallback"
    );
    assert_eq!(
        outcome.diagnostics[0].message, baseline_message,
        "{what}: diagnostic"
    );
}

#[test]
fn model_items_pair_multi_selection_keeps_the_old_cross_view_fallbacks() {
    // Two different HIDDEN pairings on one sheet: hidden layers from FRONT and
    // RIGHT resolve to different CopyLayers, so the selection declines.
    assert_fallback_matches_unselected(
        || {
            let (mut app, mut session) = sheet_app(hidden_fixture());
            make_sheet(&mut app, &mut session);
            hidden_view(&mut app, &mut session, "FRONT");
            hidden_view(&mut app, &mut session, "RIGHT");
            (app, session)
        },
        |app| {
            vec![
                layer_entities(drawing(app), "VIEW_HIDDEN_FRONT")[0].id.0,
                layer_entities(drawing(app), "VIEW_HIDDEN_RIGHT")[0].id.0,
            ]
        },
        "cross hidden pairings",
    );

    // A HIDDEN pair member plus a plain view copy layer.
    assert_fallback_matches_unselected(
        || {
            let (mut app, mut session) = sheet_app(hidden_fixture());
            make_sheet(&mut app, &mut session);
            hidden_view(&mut app, &mut session, "FRONT");
            run(
                &mut app,
                &mut session,
                CommandId::DrawView,
                drawview("RIGHT"),
            )
            .expect("plain RIGHT");
            (app, session)
        },
        |app| {
            vec![
                layer_entities(drawing(app), "VIEW_HIDDEN_FRONT")[0].id.0,
                layer_entities(drawing(app), "VIEW_RIGHT")[0].id.0,
            ]
        },
        "hidden pair plus plain view",
    );

    // Two ordinary single-layer projected views.
    assert_fallback_matches_unselected(
        || {
            let (mut app, mut session) = sheet_app(hidden_fixture());
            make_sheet(&mut app, &mut session);
            run(
                &mut app,
                &mut session,
                CommandId::DrawView,
                drawview("FRONT"),
            )
            .expect("plain FRONT");
            run(
                &mut app,
                &mut session,
                CommandId::DrawView,
                drawview("RIGHT"),
            )
            .expect("plain RIGHT");
            (app, session)
        },
        |app| {
            vec![
                layer_entities(drawing(app), "VIEW_FRONT")[0].id.0,
                layer_entities(drawing(app), "VIEW_RIGHT")[0].id.0,
            ]
        },
        "two ordinary views",
    );

    // A HIDDEN pair member mixed with a plain model entity.
    assert_fallback_matches_unselected(
        || {
            let (mut app, mut session) = sheet_app(hidden_fixture());
            make_sheet(&mut app, &mut session);
            hidden_view(&mut app, &mut session, "FRONT");
            (app, session)
        },
        |app| {
            vec![
                layer_entities(drawing(app), "VIEW_HIDDEN_FRONT")[0].id.0,
                30,
            ]
        },
        "hidden pair member plus model entity",
    );

    // Mismatched pair names (`VIEW_FRONT` + `VIEW_HIDDEN_RIGHT`) stay
    // unmapped; the layer owner declines and the first-view fallback runs.
    assert_fallback_matches_unselected(
        || {
            sheet_with(
                &[
                    (LayerId(0), "0", true),
                    (LayerId(1), "VIEW_FRONT", true),
                    (LayerId(2), "VIEW_HIDDEN_RIGHT", true),
                ],
                vec![rect_viewport(((0.0, 0.0), (100.0, 50.0)), &[LayerId(0)])],
                vec![
                    model_line_entity(50, (0.0, 0.0), (10.0, 0.0)),
                    copy_line_entity(60, LayerId(1), (0.0, 0.0), (10.0, 0.0)),
                    copy_line_entity(61, LayerId(2), (0.0, 10.0), (10.0, 10.0)),
                ],
            )
        },
        |_app| vec![60, 61],
        "mismatched hidden pair names",
    );
}
