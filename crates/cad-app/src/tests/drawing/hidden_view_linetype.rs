//! `DRAWVIEW <direction> ... HIDDEN` and the `DASHED` linetype row.
//!
//! The hidden layer always references a resolvable `DASHED` linetype row: an
//! existing row (ASCII case-insensitive name match) is reused with its actual
//! spelling and pattern untouched; otherwise one deterministic `DASHED` row is
//! created in the same transaction/undo step. Plain `DRAWVIEW` never creates a
//! linetype row.

#![allow(unused_imports, unused_macros)]
use super::hidden_view_selection_helpers::{hidden_fixture, hidden_view, layer_id, revision};
use super::view_curves_helpers::{drawing, drawview, layer_entities, make_sheet, run, sheet_app};
use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{DrawingDatabaseBuilder, Layer, LineType};
use cad_domain::{LinetypeId, LinetypePattern};

fn dashed_rows(drawing: &cad_db::DrawingDatabase) -> Vec<&cad_db::LineType> {
    drawing
        .linetypes()
        .filter(|linetype| linetype.name.eq_ignore_ascii_case("DASHED"))
        .collect()
}

fn sheet_app_with_linetype(name: &str, elements: &[f64]) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_linetype(LineType {
            id: LinetypeId(1),
            name: name.into(),
            pattern: LinetypePattern::from_elements(elements.iter().copied()),
            complex: false,
        })
        .unwrap();
    for entity in hidden_fixture() {
        builder.insert_entity(entity).unwrap();
    }
    let (app, session, _) = app_from_builder(builder);
    (app, session)
}

#[test]
fn hidden_view_creates_the_deterministic_dashed_linetype_in_the_same_step() {
    let (mut app, mut session) = sheet_app(hidden_fixture());
    make_sheet(&mut app, &mut session);
    assert!(
        dashed_rows(drawing(&app)).is_empty(),
        "MAKEDRAWING leaves the linetype table without a DASHED row"
    );
    let revision_before = revision(&app);
    hidden_view(&mut app, &mut session, "FRONT");
    assert_eq!(
        revision(&app),
        Revision(revision_before.0 + 1),
        "the row, layers, entities and viewports commit in one revision"
    );

    let rows = dashed_rows(drawing(&app));
    assert_eq!(rows.len(), 1, "exactly one DASHED row is created");
    let created_id = rows[0].id;
    assert_eq!(rows[0].name, "DASHED");
    assert_eq!(rows[0].pattern.elements, vec![0.5, -0.25]);
    assert_eq!(rows[0].pattern.cycle, 0.75);
    assert!(!rows[0].complex);

    let hidden = layer_id(&app, "VIEW_HIDDEN_FRONT");
    assert_eq!(drawing(&app).layer_attributes(hidden).linetype, "DASHED");
    let visible = layer_id(&app, "VIEW_FRONT");
    assert_eq!(
        drawing(&app).layer_attributes(visible).linetype,
        "Continuous",
        "the visible layer keeps the drawing default"
    );

    // One undo removes the hidden view and the row created with it; redo
    // restores both in one step.
    run(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert!(dashed_rows(drawing(&app)).is_empty(), "undo removes DASHED");
    assert!(
        !drawing(&app)
            .layers()
            .any(|layer| layer.name == "VIEW_HIDDEN_FRONT"),
        "undo removes the hidden layer"
    );
    run(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo");
    let restored = dashed_rows(drawing(&app));
    assert_eq!(restored.len(), 1, "redo restores the DASHED row");
    assert_eq!(restored[0].id, created_id);
    assert_eq!(restored[0].pattern.elements, vec![0.5, -0.25]);
    assert_eq!(restored[0].pattern.cycle, 0.75);
    assert_eq!(
        drawing(&app)
            .layer_attributes(layer_id(&app, "VIEW_HIDDEN_FRONT"))
            .linetype,
        "DASHED"
    );
}

#[test]
fn hidden_view_reuses_an_existing_dashed_row_case_insensitively() {
    let (mut app, mut session) = sheet_app_with_linetype("dashed", &[2.0, -1.0]);
    make_sheet(&mut app, &mut session);
    let before: Vec<(LinetypeId, String, Vec<f64>, f64, bool)> = drawing(&app)
        .linetypes()
        .map(|row| {
            (
                row.id,
                row.name.clone(),
                row.pattern.elements.clone(),
                row.pattern.cycle,
                row.complex,
            )
        })
        .collect();
    assert_eq!(before.len(), 1, "fixture has exactly one custom row");

    hidden_view(&mut app, &mut session, "FRONT");

    let after: Vec<(LinetypeId, String, Vec<f64>, f64, bool)> = drawing(&app)
        .linetypes()
        .map(|row| {
            (
                row.id,
                row.name.clone(),
                row.pattern.elements.clone(),
                row.pattern.cycle,
                row.complex,
            )
        })
        .collect();
    assert_eq!(
        after, before,
        "the existing lowercase row is reused verbatim, not overwritten or duplicated"
    );
    let hidden = layer_id(&app, "VIEW_HIDDEN_FRONT");
    assert_eq!(
        drawing(&app).layer_attributes(hidden).linetype,
        "dashed",
        "the layer stores the existing row's actual spelling"
    );

    // Undo removes only the HIDDEN view; the pre-existing row stays.
    run(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(
        drawing(&app).linetypes().count(),
        1,
        "undo does not delete a pre-existing DASHED row"
    );
    assert_eq!(dashed_rows(drawing(&app))[0].name, "dashed");
    assert_eq!(
        dashed_rows(drawing(&app))[0].pattern.elements,
        vec![2.0, -1.0]
    );
}

#[test]
fn a_second_hidden_view_reuses_the_created_dashed_row_and_undo_peels_once() {
    let (mut app, mut session) = sheet_app(hidden_fixture());
    make_sheet(&mut app, &mut session);
    let revision_before = revision(&app);
    hidden_view(&mut app, &mut session, "FRONT");
    let first = dashed_rows(drawing(&app))[0].id;
    assert_eq!(drawing(&app).linetypes().count(), 1);

    hidden_view(&mut app, &mut session, "RIGHT");
    assert_eq!(
        revision(&app),
        Revision(revision_before.0 + 2),
        "each hidden view is one revision"
    );
    let rows = dashed_rows(drawing(&app));
    assert_eq!(
        rows.len(),
        1,
        "the second hidden view creates no second row"
    );
    assert_eq!(rows[0].id, first, "the same row is reused");
    assert_eq!(
        drawing(&app)
            .layer_attributes(layer_id(&app, "VIEW_HIDDEN_FRONT"))
            .linetype,
        "DASHED"
    );
    assert_eq!(
        drawing(&app)
            .layer_attributes(layer_id(&app, "VIEW_HIDDEN_RIGHT"))
            .linetype,
        "DASHED"
    );

    // First undo peels the appended RIGHT view only; the DASHED row it reused
    // stays because the earlier FRONT step created it.
    run(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo RIGHT");
    assert!(
        !drawing(&app)
            .layers()
            .any(|layer| layer.name == "VIEW_HIDDEN_RIGHT"),
        "the appended view is undone"
    );
    assert_eq!(dashed_rows(drawing(&app)).len(), 1);
    assert_eq!(dashed_rows(drawing(&app))[0].id, first);

    // Second undo removes the FRONT view together with its created row.
    run(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo FRONT");
    assert!(dashed_rows(drawing(&app)).is_empty());
    assert!(!drawing(&app)
        .layers()
        .any(|layer| layer.name == "VIEW_HIDDEN_FRONT"));

    run(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo FRONT");
    run(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo RIGHT");
    let restored = dashed_rows(drawing(&app));
    assert_eq!(restored.len(), 1);
    assert_eq!(restored[0].id, first);
    assert_eq!(restored[0].pattern.elements, vec![0.5, -0.25]);
}

#[test]
fn plain_drawview_never_creates_or_references_dashed() {
    let (mut app, mut session) = sheet_app(hidden_fixture());
    make_sheet(&mut app, &mut session);
    run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("FRONT"),
    )
    .expect("plain FRONT");
    assert!(dashed_rows(drawing(&app)).is_empty());
    assert_eq!(
        drawing(&app)
            .layer_attributes(layer_id(&app, "VIEW_FRONT"))
            .linetype,
        "Continuous"
    );
    run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("RIGHT"),
    )
    .expect("plain RIGHT");
    assert!(dashed_rows(drawing(&app)).is_empty());
    assert_eq!(
        drawing(&app)
            .layer_attributes(layer_id(&app, "VIEW_RIGHT"))
            .linetype,
        "Continuous"
    );
}
