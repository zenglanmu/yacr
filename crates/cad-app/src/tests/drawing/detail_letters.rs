//! Multiple `DETAILVIEW` runs on one sheet get incrementing labels: the first
//! detail keeps `DETAIL A` / marker `A`, the second viewport-owned detail on
//! the same sheet gets `DETAIL B` / marker `B`, another sheet restarts at `A`,
//! and the shared three-viewport limit still refuses a third detail. The
//! creation diagnostic also names the active letter (`A label` / `B label`).

use super::*;
use crate::tests::inquiry::app_from_builder;

fn detail_app() -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    for (id, a, c) in [
        (1u128, (0.0, 0.0), (100.0, 0.0)),
        (2, (100.0, 0.0), (100.0, 60.0)),
        (3, (100.0, 60.0), (0.0, 60.0)),
        (4, (0.0, 60.0), (0.0, 0.0)),
        (5, (70.0, 35.0), (80.0, 35.0)),
        (6, (80.0, 35.0), (80.0, 45.0)),
        (7, (80.0, 45.0), (70.0, 45.0)),
        (8, (70.0, 45.0), (70.0, 35.0)),
        (9, (0.0, 45.0), (100.0, 45.0)),
    ] {
        b.insert_entity(ent(
            id,
            SemanticGeometry::Line {
                start: point(a.0, a.1),
                end: point(c.0, c.1),
            },
            id as i64,
        ))
        .unwrap();
    }
    let (app, session, _) = app_from_builder(b);
    (app, session)
}

fn execute(app: &mut Application, session: &mut SessionState, id: CommandId) {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::None,
        },
    )
    .expect("command");
}

fn detail_circle(
    app: &mut Application,
    session: &mut SessionState,
    cx: f64,
    cy: f64,
    r: f64,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::DetailView,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::DetailView(crate::DetailViewInput::Circle {
                center: [cx, cy],
                radius: r,
                scale: None,
            }),
        },
    )
}

fn detail_rect(
    app: &mut Application,
    session: &mut SessionState,
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::DetailView,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::DetailView(crate::DetailViewInput::Rect {
                min: [x1, y1],
                max: [x2, y2],
                scale: None,
            }),
        },
    )
}

fn paper_texts(drawing: &DrawingDatabase, layout_id: LayoutId) -> Vec<(String, LayerId)> {
    drawing
        .entities()
        .filter(|entity| entity.space == SpaceId::Paper(layout_id))
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, .. } => Some((text.clone(), entity.layer)),
            _ => None,
        })
        .collect()
}

fn active_sheet(app: &Application) -> LayoutId {
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    drawing.layouts().next().expect("sheet").id
}

fn detail_labels(drawing: &DrawingDatabase, layout_id: LayoutId) -> Vec<String> {
    let mut labels: Vec<String> = paper_texts(drawing, layout_id)
        .into_iter()
        .filter(|(_, layer)| *layer == LayerId(0))
        .map(|(text, _)| text)
        .filter(|text| text.starts_with("DETAIL "))
        .collect();
    labels.sort();
    labels
}

fn marker_labels(drawing: &DrawingDatabase, layout_id: LayoutId) -> Vec<String> {
    let mark_layers: Vec<LayerId> = drawing
        .layers()
        .filter(|layer| layer.name.starts_with("DETAILMARK_"))
        .map(|layer| layer.id)
        .collect();
    let mut labels: Vec<String> = paper_texts(drawing, layout_id)
        .into_iter()
        .filter(|(_, layer)| mark_layers.contains(layer))
        .map(|(text, _)| text)
        .collect();
    labels.sort();
    labels
}

fn detail_layer_count(drawing: &DrawingDatabase) -> usize {
    drawing
        .layers()
        .filter(|layer| layer.name.starts_with("DETAIL_"))
        .count()
}

fn mark_layer_count(drawing: &DrawingDatabase) -> usize {
    drawing
        .layers()
        .filter(|layer| layer.name.starts_with("DETAILMARK_"))
        .count()
}

fn visible_detail_layers(drawing: &DrawingDatabase, layout_id: LayoutId) -> usize {
    let layout = drawing.layout(layout_id).expect("sheet");
    drawing
        .layers()
        .filter(|layer| layer.name.to_ascii_uppercase().starts_with("DETAIL_"))
        .filter(|layer| {
            layout
                .viewports
                .iter()
                .any(|viewport| !viewport.layer_overrides.contains_key(&layer.id))
        })
        .count()
}

#[test]
fn first_detail_keeps_detail_a_and_marker_a() {
    let (mut app, mut session) = detail_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let layout_id = active_sheet(&app);
    let first = detail_circle(&mut app, &mut session, 75.0, 40.0, 18.0).expect("first detail");
    assert_eq!(first.diagnostics[0].code, "drawing.detail_created");
    assert!(
        first.diagnostics[0]
            .message
            .contains("boundary circle and A label"),
        "{}",
        first.diagnostics[0].message
    );
    assert!(
        !first.diagnostics[0].message.contains("B label"),
        "{}",
        first.diagnostics[0].message
    );
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    assert_eq!(
        drawing.layout(layout_id).expect("sheet").viewports.len(),
        2,
        "base + first detail viewport"
    );
    assert_eq!(detail_labels(&drawing, layout_id), vec!["DETAIL A"]);
    assert_eq!(marker_labels(&drawing, layout_id), vec!["A"]);
    assert_eq!(detail_layer_count(&drawing), 1);
    assert_eq!(mark_layer_count(&drawing), 1);
    assert_eq!(visible_detail_layers(&drawing, layout_id), 1);
}

#[test]
fn second_detail_on_the_same_sheet_gets_detail_b_and_marker_b() {
    let (mut app, mut session) = detail_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let layout_id = active_sheet(&app);
    let first = detail_circle(&mut app, &mut session, 75.0, 40.0, 18.0).expect("first detail");
    assert_eq!(first.diagnostics[0].code, "drawing.detail_created");
    assert!(
        first.diagnostics[0]
            .message
            .contains("boundary circle and A label"),
        "{}",
        first.diagnostics[0].message
    );
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let first_mark = drawing
        .layers()
        .find(|layer| layer.name.starts_with("DETAILMARK_"))
        .expect("first marker layer")
        .id;
    let second =
        detail_rect(&mut app, &mut session, 60.0, 30.0, 90.0, 50.0).expect("second detail");
    assert_eq!(second.diagnostics[0].code, "drawing.detail_created");
    assert!(
        second.diagnostics[0]
            .message
            .contains("boundary rectangle and B label"),
        "{}",
        second.diagnostics[0].message
    );
    assert!(
        !second.diagnostics[0].message.contains("A label"),
        "{}",
        second.diagnostics[0].message
    );
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    assert_eq!(
        drawing.layout(layout_id).expect("sheet").viewports.len(),
        3,
        "base + first + second detail viewports"
    );
    assert_eq!(detail_layer_count(&drawing), 2);
    assert_eq!(mark_layer_count(&drawing), 2);
    assert_eq!(
        detail_labels(&drawing, layout_id),
        vec!["DETAIL A", "DETAIL B"]
    );
    assert_eq!(marker_labels(&drawing, layout_id), vec!["A", "B"]);
    // The first marker keeps its `A`; the second marker carries `B`.
    let label_on = |layer: LayerId| -> Vec<String> {
        paper_texts(&drawing, layout_id)
            .into_iter()
            .filter(|(_, text_layer)| *text_layer == layer)
            .map(|(text, _)| text)
            .collect()
    };
    assert_eq!(label_on(first_mark), vec!["A"]);
    let second_mark = drawing
        .layers()
        .find(|layer| layer.name.starts_with("DETAILMARK_") && layer.id != first_mark)
        .expect("second marker layer")
        .id;
    assert_eq!(label_on(second_mark), vec!["B"]);
    // One undo removes the second detail, its marker layer and the `B` labels
    // while the first detail remains untouched.
    execute(&mut app, &mut session, CommandId::Undo);
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    assert_eq!(drawing.layout(layout_id).expect("sheet").viewports.len(), 2);
    assert_eq!(detail_layer_count(&drawing), 1);
    assert_eq!(mark_layer_count(&drawing), 1);
    assert_eq!(detail_labels(&drawing, layout_id), vec!["DETAIL A"]);
    assert_eq!(marker_labels(&drawing, layout_id), vec!["A"]);
    // Re-adding a detail on the same sheet reuses `B`.
    let replacement =
        detail_rect(&mut app, &mut session, 60.0, 30.0, 90.0, 50.0).expect("replacement detail");
    assert!(
        replacement.diagnostics[0]
            .message
            .contains("boundary rectangle and B label"),
        "{}",
        replacement.diagnostics[0].message
    );
    assert!(
        !replacement.diagnostics[0].message.contains("A label"),
        "{}",
        replacement.diagnostics[0].message
    );
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    assert_eq!(
        detail_labels(&drawing, layout_id),
        vec!["DETAIL A", "DETAIL B"]
    );
    assert_eq!(marker_labels(&drawing, layout_id), vec!["A", "B"]);
}

#[test]
fn another_sheet_restarts_at_detail_a() {
    let (mut app, mut session) = detail_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let first_sheet = active_sheet(&app);
    let first_on_first_sheet =
        detail_circle(&mut app, &mut session, 75.0, 40.0, 18.0).expect("first sheet detail");
    assert!(
        first_on_first_sheet.diagnostics[0]
            .message
            .contains("boundary circle and A label"),
        "{}",
        first_on_first_sheet.diagnostics[0].message
    );
    execute(&mut app, &mut session, CommandId::NewSheet);
    let SpaceId::Paper(second_sheet) = session.active_space else {
        panic!("NEWSHEET switches to the new paper sheet");
    };
    assert_ne!(second_sheet, first_sheet);
    let first_on_second_sheet =
        detail_circle(&mut app, &mut session, 75.0, 40.0, 18.0).expect("second sheet detail");
    assert!(
        first_on_second_sheet.diagnostics[0]
            .message
            .contains("boundary circle and A label"),
        "{}",
        first_on_second_sheet.diagnostics[0].message
    );
    assert!(
        !first_on_second_sheet.diagnostics[0]
            .message
            .contains("B label"),
        "{}",
        first_on_second_sheet.diagnostics[0].message
    );
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    assert_eq!(
        drawing
            .layout(second_sheet)
            .expect("second sheet")
            .viewports
            .len(),
        2,
        "base + first detail viewport on the new sheet"
    );
    // The new sheet has no visible detail layer yet, so its first detail is A.
    assert_eq!(detail_labels(&drawing, second_sheet), vec!["DETAIL A"]);
    assert_eq!(marker_labels(&drawing, second_sheet), vec!["A"]);
    // The first sheet still carries only its own `A` detail.
    assert_eq!(detail_labels(&drawing, first_sheet), vec!["DETAIL A"]);
    assert_eq!(marker_labels(&drawing, first_sheet), vec!["A"]);
    assert_eq!(visible_detail_layers(&drawing, first_sheet), 1);
    assert_eq!(visible_detail_layers(&drawing, second_sheet), 1);
}

#[test]
fn third_detail_is_refused_by_the_three_view_limit_without_writes() {
    let (mut app, mut session) = detail_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let layout_id = active_sheet(&app);
    detail_circle(&mut app, &mut session, 75.0, 40.0, 18.0).expect("first detail");
    detail_rect(&mut app, &mut session, 60.0, 30.0, 90.0, 50.0).expect("second detail");
    let before = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let error = detail_circle(&mut app, &mut session, 75.0, 40.0, 5.0).expect_err("third detail");
    assert!(
        format!("{error}").contains("drawing.detail_limit"),
        "{error}"
    );
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    assert_eq!(drawing.revision(), before.revision());
    assert_eq!(drawing.entities().count(), before.entities().count());
    assert_eq!(drawing.layers().count(), before.layers().count());
    assert_eq!(drawing.layout(layout_id).expect("sheet").viewports.len(), 3);
    assert_eq!(detail_layer_count(&drawing), 2);
    assert_eq!(mark_layer_count(&drawing), 2);
    assert_eq!(
        detail_labels(&drawing, layout_id),
        vec!["DETAIL A", "DETAIL B"]
    );
    assert_eq!(marker_labels(&drawing, layout_id), vec!["A", "B"]);
}
