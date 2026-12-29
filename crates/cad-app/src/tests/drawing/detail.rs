//! `DETAILVIEW`: a circular detail of the top model geometry gets its own layer,
//! paper viewport and sheet label.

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

fn detail(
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

fn sheet(app: &Application) -> (LayoutId, usize) {
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let layout = drawing.layouts().next().expect("sheet");
    (layout.id, layout.viewports.len())
}

#[test]
fn detailview_clips_the_top_geometry_and_undoes_in_one_step() {
    let (mut app, mut session) = detail_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let (layout_id, _) = sheet(&app);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    detail(&mut app, &mut session, 75.0, 40.0, 18.0).expect("detail");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let layout = drawing.layout(layout_id).expect("sheet");
    assert_eq!(layout.viewports.len(), 2, "base + detail viewports");
    let detail_layer = drawing
        .layers()
        .find(|layer| layer.name.starts_with("DETAIL_"))
        .expect("detail layer");
    let rows: Vec<&DbEntity> = drawing
        .entities()
        .filter(|entity| entity.layer == detail_layer.id)
        .collect();
    let lines: Vec<(&Point3, &Point3)> = rows
        .iter()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Line { start, end } => Some((start, end)),
            _ => None,
        })
        .collect();
    assert!(
        lines.len() >= 5,
        "inner rectangle + clipped crossing line, got {}",
        lines.len()
    );
    assert!(rows
        .iter()
        .any(|entity| matches!(entity.geometry, SemanticGeometry::Circle { .. })));
    for (start, end) in &lines {
        for point in [**start, **end] {
            let distance = ((point.x - 75.0).powi(2) + (point.y - 40.0).powi(2)).sqrt();
            assert!(
                distance <= 18.0 + 1e-6,
                "clipped point outside the disc: {distance}"
            );
        }
    }
    // The crossing line y = 45 is clipped at the disc, not copied whole.
    let crossing = lines
        .iter()
        .find(|(start, end)| {
            (start.y - 45.0).abs() < 1e-9 && (end.y - 45.0).abs() < 1e-9 && (end.x - start.x) > 20.0
        })
        .expect("clipped crossing line");
    assert!((crossing.0.x - 57.708).abs() < 0.01, "{:?}", crossing.0);
    assert!((crossing.1.x - 92.292).abs() < 0.01, "{:?}", crossing.1);
    assert!(
        drawing.entities().any(|entity| matches!(
            &entity.geometry,
            SemanticGeometry::Text { text, .. } if text == "DETAIL A"
        )),
        "the sheet carries the detail label"
    );
    assert_eq!(
        layout.viewports[0].layer_overrides.get(&detail_layer.id),
        Some(&true)
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before.0 + 1)
    );
    execute(&mut app, &mut session, CommandId::Undo);
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    assert_eq!(drawing.layout(layout_id).expect("sheet").viewports.len(), 1);
    assert!(!drawing
        .layers()
        .any(|layer| layer.name.starts_with("DETAIL_")));
}

#[test]
fn detailview_after_a_side_view_shrinks_it_and_adds_a_third_viewport() {
    let (mut app, mut session) = detail_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    app.execute(
        &mut session,
        Command {
            schema_version: 1,
            id: CommandId::DrawView,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::DrawingView(crate::DrawingViewInput {
                direction: "FRONT".into(),
                scale: 1.0,
                rotate: None,
                hidden: false,
            }),
        },
    )
    .expect("side view");
    let (layout_id, _) = sheet(&app);
    detail(&mut app, &mut session, 75.0, 40.0, 18.0).expect("detail");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let layout = drawing.layout(layout_id).expect("sheet");
    assert_eq!(layout.viewports.len(), 3, "base + side + detail viewports");
    let side_clip = &layout.viewports[1].clip;
    assert!(
        side_clip.iter().all(|point| point.y >= 128.0 - 1e-9),
        "{side_clip:?}"
    );
    let detail_layer = drawing
        .layers()
        .find(|layer| layer.name.starts_with("DETAIL_"))
        .expect("detail layer");
    assert_eq!(
        layout.viewports[2].layer_overrides.get(&detail_layer.id),
        None
    );
    assert_eq!(
        layout.viewports[1].layer_overrides.get(&detail_layer.id),
        Some(&true)
    );
    assert!(layout.viewports[2]
        .clip
        .iter()
        .all(|point| point.y <= 120.0 + 1e-9));
}

#[test]
fn detailview_refuses_bad_circles_empty_areas_and_a_fourth_view() {
    let (mut app, mut session) = detail_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    for (cx, cy, r, code) in [
        (75.0, 40.0, 0.0, "drawing.detail_radius"),
        (75.0, 40.0, f64::NAN, "drawing.detail_radius"),
        (200.0, 200.0, 5.0, "drawing.detail_empty"),
    ] {
        let error = detail(&mut app, &mut session, cx, cy, r).expect_err("refused");
        assert!(format!("{error}").contains(code), "{error}");
    }
    detail(&mut app, &mut session, 75.0, 40.0, 18.0).expect("first detail");
    // Two views already: the side view is refused, but a second detail still fits.
    let error = app
        .execute(
            &mut session,
            Command {
                schema_version: 1,
                id: CommandId::DrawView,
                document: DocumentId(1),
                viewport: ViewportId(1),
                payload: CommandPayload::DrawingView(crate::DrawingViewInput {
                    direction: "FRONT".into(),
                    scale: 1.0,
                    rotate: None,
                    hidden: false,
                }),
            },
        )
        .expect_err("side view limit");
    assert!(format!("{error}").contains("drawing.view_limit"), "{error}");
    detail(&mut app, &mut session, 75.0, 40.0, 10.0).expect("second detail");
    let error = detail(&mut app, &mut session, 75.0, 40.0, 8.0).expect_err("third detail");
    assert!(
        format!("{error}").contains("drawing.detail_limit"),
        "{error}"
    );
}

#[test]
fn detailview_requires_an_active_paper_sheet() {
    let (mut app, mut session) = detail_app();
    let error = detail(&mut app, &mut session, 75.0, 40.0, 18.0).expect_err("no sheet");
    assert!(format!("{error}").contains("drawing.no_sheet"), "{error}");
}

#[test]
fn detailview_marks_the_parent_view_with_a_circle_and_a_label() {
    let (mut app, mut session) = detail_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let (layout_id, _) = sheet(&app);
    detail(&mut app, &mut session, 75.0, 40.0, 18.0).expect("detail");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let layout = drawing.layout(layout_id).expect("sheet");
    let mark = drawing
        .layers()
        .find(|layer| layer.name.starts_with("DETAILMARK_"))
        .expect("detail marker layer");
    assert_eq!(mark.name, format!("DETAILMARK_{}", mark.id.0));
    assert!(!mark.name.starts_with("DETAIL_"));
    let rows: Vec<DbEntity> = drawing
        .entities()
        .filter(|entity| entity.layer == mark.id)
        .cloned()
        .collect();
    assert_eq!(rows.len(), 2, "model circle + paper A label");
    let circle = rows
        .iter()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Circle {
                center,
                normal,
                radius,
            } => Some((
                entity.space.clone(),
                *center,
                *normal,
                *radius,
                entity.draw_order,
            )),
            _ => None,
        })
        .expect("marker circle");
    assert_eq!(circle.0, SpaceId::Model);
    assert_eq!((circle.1.x, circle.1.y, circle.1.z), (75.0, 40.0, 0.0));
    assert_eq!((circle.2.x, circle.2.y, circle.2.z), (0.0, 0.0, 1.0));
    assert_eq!(circle.3, 18.0);
    assert_eq!(circle.4, 9600);
    let label = rows
        .iter()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { position, text, .. } => Some((
                entity.space.clone(),
                *position,
                text.clone(),
                entity.draw_order,
            )),
            _ => None,
        })
        .expect("marker label");
    assert_eq!(label.0, SpaceId::Paper(layout_id));
    assert_eq!(label.2, "A");
    assert_eq!(label.3, 9610);
    // The circle point at 45° maps to paper (130.746, 149.546) and the label
    // moves another 2 mm outward along the same diagonal.
    assert!(
        (label.1.x - 132.1603693886396).abs() < 1e-6
            && (label.1.y - 150.9603693886396).abs() < 1e-6,
        "{:?}",
        label.1
    );
    assert_eq!(layout.viewports[0].layer_overrides.get(&mark.id), None);
    assert_eq!(
        layout.viewports[1].layer_overrides.get(&mark.id),
        Some(&true)
    );
    execute(&mut app, &mut session, CommandId::Undo);
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    assert!(!drawing
        .layers()
        .any(|layer| layer.name.starts_with("DETAILMARK_")));
}

#[test]
fn detailview_hides_the_marker_in_other_views_and_keeps_the_requested_circle() {
    let (mut app, mut session) = detail_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    app.execute(
        &mut session,
        Command {
            schema_version: 1,
            id: CommandId::DrawView,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::DrawingView(crate::DrawingViewInput {
                direction: "FRONT".into(),
                scale: 1.0,
                rotate: None,
                hidden: false,
            }),
        },
    )
    .expect("side view");
    // (5, 5) with radius 10 contains model lines on the x=0/y=0 edges and
    // extends past the model bounds (0..100, 0..60); the marker keeps it.
    detail(&mut app, &mut session, 5.0, 5.0, 10.0).expect("detail near origin");
    let (layout_id, _) = sheet(&app);
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let layout = drawing.layout(layout_id).expect("sheet");
    assert_eq!(layout.viewports.len(), 3, "base + side + detail viewports");
    let mark = drawing
        .layers()
        .find(|layer| layer.name.starts_with("DETAILMARK_"))
        .expect("detail marker layer");
    assert_eq!(layout.viewports[0].layer_overrides.get(&mark.id), None);
    assert_eq!(
        layout.viewports[1].layer_overrides.get(&mark.id),
        Some(&true)
    );
    assert_eq!(
        layout.viewports[2].layer_overrides.get(&mark.id),
        Some(&true)
    );
    let circle = drawing
        .entities()
        .filter(|entity| entity.layer == mark.id)
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Circle { center, radius, .. } => Some((*center, *radius)),
            _ => None,
        })
        .expect("marker circle");
    assert_eq!((circle.0.x, circle.0.y), (5.0, 5.0));
    assert_eq!(circle.1, 10.0, "the requested radius is kept as-is");
    assert!(
        circle.0.x - circle.1 < 0.0,
        "the fixture circle legitimately extends past the model bounds"
    );
    // A brand-new sheet hides the detail marker too.
    execute(&mut app, &mut session, CommandId::NewSheet);
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let sheet_2 = drawing
        .layouts()
        .find(|layout| layout.name == "Sheet2")
        .expect("second sheet");
    assert_eq!(
        sheet_2.viewports[0].layer_overrides.get(&mark.id),
        Some(&true)
    );
}
