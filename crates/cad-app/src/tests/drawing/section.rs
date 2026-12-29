//! `SECTIONVIEW`: a straight cut line produces a flattened, hatched section
//! view on its own layer and paper viewport.

use super::*;
use crate::tests::inquiry::app_from_builder;

fn box_body(id: u128) -> DbEntity {
    let mut mesh = Mesh::default();
    for x in [0.0, 100.0] {
        for y in [0.0, 60.0] {
            for z in [0.0, 40.0] {
                mesh.vertices.push(p3(x, y, z));
            }
        }
    }
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDb3dSolid".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Body3d(Box::new(Body3d {
            kind: BodyKind::Unknown,
            exact: BodyExact::Unavailable {
                reason: "display-only section fixture".into(),
            },
            display: BodyDisplay {
                mesh,
                edges: Vec::new(),
                tolerance: None,
                precision: Precision::Approximate { error_bound: None },
                completeness: Completeness::Partial(vec!["display-only section fixture".into()]),
            },
        })),
        draw_order: id as i64,
    }
}

fn section_app(with_body: bool) -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    for entity in [
        ent(
            1,
            SemanticGeometry::Line {
                start: point(0.0, 0.0),
                end: point(100.0, 0.0),
            },
            1,
        ),
        ent(
            2,
            SemanticGeometry::Line {
                start: point(100.0, 0.0),
                end: point(100.0, 60.0),
            },
            2,
        ),
        ent(
            3,
            SemanticGeometry::Line {
                start: point(100.0, 60.0),
                end: point(0.0, 60.0),
            },
            3,
        ),
        ent(
            4,
            SemanticGeometry::Line {
                start: point(0.0, 60.0),
                end: point(0.0, 0.0),
            },
            4,
        ),
    ] {
        b.insert_entity(entity).unwrap();
    }
    if with_body {
        b.insert_entity(box_body(10)).unwrap();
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

fn cut(
    app: &mut Application,
    session: &mut SessionState,
    start: [f64; 2],
    end: [f64; 2],
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::SectionView,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::SectionView(crate::SectionViewInput {
                start,
                end,
                hatch_angle_deg: None,
                hatch_scale: None,
                view_scale: None,
                pattern: None,
            }),
        },
    )
}

fn layout(app: &Application) -> LayoutId {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .layouts()
        .next()
        .expect("sheet")
        .id
}

#[test]
fn sectionview_along_x_draws_the_body_cut_and_undoes_in_one_step() {
    let (mut app, mut session) = section_app(true);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let layout_id = layout(&app);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    cut(&mut app, &mut session, [0.0, 30.0], [100.0, 30.0]).expect("section");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let sheet = drawing.layout(layout_id).expect("sheet");
    assert_eq!(sheet.viewports.len(), 2, "base + section viewports");
    let section = drawing
        .layers()
        .find(|layer| layer.name.starts_with("SECTION_"))
        .expect("section layer");
    let entities: Vec<&DbEntity> = drawing
        .entities()
        .filter(|entity| entity.layer == section.id)
        .collect();
    assert!(
        entities.len() >= 8,
        "outline + hatch, got {}",
        entities.len()
    );
    assert!(
        entities.len() <= 44,
        "hatch stays bounded, got {}",
        entities.len()
    );
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (
        f64::INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NEG_INFINITY,
    );
    for entity in &entities {
        let SemanticGeometry::Line { start, end } = &entity.geometry else {
            panic!("section geometry must be lines");
        };
        for point in [start, end] {
            min_x = min_x.min(point.x);
            min_y = min_y.min(point.y);
            max_x = max_x.max(point.x);
            max_y = max_y.max(point.y);
        }
    }
    assert!(
        (min_x - 0.0).abs() < 1e-9 && (max_x - 100.0).abs() < 1e-9,
        "x span {min_x}..{max_x}"
    );
    assert!(
        (min_y - 0.0).abs() < 1e-9 && (max_y - 40.0).abs() < 1e-9,
        "z span {min_y}..{max_y}"
    );
    assert!(
        drawing.entities().any(|entity| matches!(
            &entity.geometry,
            SemanticGeometry::Text { text, .. } if text == "SECTION A-A"
        )),
        "the sheet carries the section label"
    );
    // The parent viewport keeps only the model: it freezes the section layer.
    assert_eq!(
        sheet.viewports[0].layer_overrides.get(&section.id),
        Some(&true)
    );
    assert_eq!(sheet.viewports[1].layer_overrides.get(&section.id), None);
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before.0 + 1)
    );
    execute(&mut app, &mut session, CommandId::Undo);
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    assert_eq!(drawing.layout(layout_id).expect("sheet").viewports.len(), 1);
    assert!(!drawing
        .layers()
        .any(|layer| layer.name.starts_with("SECTION_")));
}

#[test]
fn sectionview_refuses_diagonal_lines_outside_cuts_and_missing_bodies() {
    let (mut app, mut session) = section_app(true);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    for (start, end) in [
        ([0.0, 0.0], [100.0, 60.0]),
        ([0.0, 70.0], [100.0, 70.0]),
        ([0.0, 30.0], [0.0, 30.0]),
    ] {
        let error = cut(&mut app, &mut session, start, end).expect_err("refused");
        assert!(
            format!("{error}").contains("drawing.section_miss"),
            "{error}"
        );
    }
    let (mut empty, mut session) = section_app(false);
    execute(&mut empty, &mut session, CommandId::MakeDrawing);
    let error = cut(&mut empty, &mut session, [0.0, 30.0], [100.0, 30.0]).expect_err("no body");
    assert!(
        format!("{error}").contains("drawing.section_body"),
        "{error}"
    );
}

#[test]
fn sectionview_refuses_a_second_section_or_a_three_view_sheet() {
    let (mut app, mut session) = section_app(true);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    cut(&mut app, &mut session, [0.0, 30.0], [100.0, 30.0]).expect("first section");
    let error = cut(&mut app, &mut session, [0.0, 10.0], [100.0, 10.0]).expect_err("second");
    assert!(
        format!("{error}").contains("drawing.section_exists"),
        "{error}"
    );

    let (mut app, mut session) = section_app(true);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    app.execute(
        &mut session,
        Command {
            schema_version: 1,
            id: CommandId::DrawView,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::DrawingView(crate::DrawingViewInput {
                direction: "STANDARD".into(),
                scale: 1.0,
                rotate: None,
                hidden: false,
            }),
        },
    )
    .expect("standard three-view sheet");
    let error = cut(&mut app, &mut session, [0.0, 30.0], [100.0, 30.0]).expect_err("no space");
    let message = format!("{error}");
    assert!(message.contains("drawing.section_limit"), "{message}");
    assert!(
        message.contains("this build places a section view beside at most one projected view"),
        "{message}"
    );
}

#[test]
fn sectionview_marks_the_parent_view_cut_line_arrows_and_labels() {
    let (mut app, mut session) = section_app(true);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let layout_id = layout(&app);
    cut(&mut app, &mut session, [0.0, 30.0], [100.0, 30.0]).expect("section");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let sheet = drawing.layout(layout_id).expect("sheet");
    let mark = drawing
        .layers()
        .find(|layer| layer.name.starts_with("CUTMARK_"))
        .expect("cut marker layer");
    assert_eq!(mark.name, format!("CUTMARK_{}", mark.id.0));
    assert!(!mark.name.starts_with("SECTION_"));
    let rows: Vec<DbEntity> = drawing
        .entities()
        .filter(|entity| entity.layer == mark.id)
        .cloned()
        .collect();
    assert_eq!(rows.len(), 7, "cut line + 4 arrow legs + 2 A labels");
    let mut model_lines: Vec<(f64, f64, f64, f64, i64)> = rows
        .iter()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Line { start, end } => {
                assert_eq!(entity.space, SpaceId::Model);
                Some((start.x, start.y, end.x, end.y, entity.draw_order))
            }
            _ => None,
        })
        .collect();
    model_lines.sort_by_key(|line| line.4);
    assert_eq!(
        model_lines.iter().map(|line| line.4).collect::<Vec<_>>(),
        vec![6100, 6101, 6102, 6103, 6104]
    );
    // The cut spans the model bounds, so the bounded extension adds nothing.
    assert_eq!(
        (
            model_lines[0].0,
            model_lines[0].1,
            model_lines[0].2,
            model_lines[0].3
        ),
        (0.0, 30.0, 100.0, 30.0)
    );
    // Two V arrowheads at the cut ends, both pointing along +Y (the section
    // view direction of an X-axis cut); the legs open downward by ±15°.
    let half = std::f64::consts::PI / 12.0;
    let dx = 6.0 * half.sin();
    let dy = -6.0 * half.cos();
    let expected = [
        (0.0, 30.0, -dx, dy),
        (0.0, 30.0, dx, dy),
        (100.0, 30.0, -dx, dy),
        (100.0, 30.0, dx, dy),
    ];
    for (index, (ax, ay, rx, ry)) in expected.into_iter().enumerate() {
        let line = model_lines[index + 1];
        assert!((line.0 - ax).abs() < 1e-9, "arrow apex x: {line:?}");
        assert!((line.1 - ay).abs() < 1e-9, "arrow apex y: {line:?}");
        assert!((line.2 - (ax + rx)).abs() < 1e-9, "arrow end x: {line:?}");
        assert!((line.3 - (ay + ry)).abs() < 1e-9, "arrow end y: {line:?}");
    }
    let mut labels: Vec<(Point3, String, i64)> = rows
        .iter()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { position, text, .. } => {
                assert_eq!(entity.space, SpaceId::Paper(layout_id));
                Some((*position, text.clone(), entity.draw_order))
            }
            _ => None,
        })
        .collect();
    labels.sort_by_key(|label| label.2);
    assert_eq!(labels.len(), 2, "one A at each cut end");
    assert_eq!((labels[0].1.as_str(), labels[0].2), ("A", 6110));
    assert_eq!((labels[1].1.as_str(), labels[1].2), ("A", 6111));
    // section_app's model is 100×60: the section-view fit is 1.08 paper/model.
    assert!(
        (labels[0].0.x - 34.0).abs() < 1e-6 && (labels[0].0.y - 125.0).abs() < 1e-6,
        "{:?}",
        labels[0].0
    );
    assert!(
        (labels[1].0.x - 146.0).abs() < 1e-6 && (labels[1].0.y - 125.0).abs() < 1e-6,
        "{:?}",
        labels[1].0
    );
    // The parent view shows the marker; the section view hides it.
    assert_eq!(sheet.viewports[0].layer_overrides.get(&mark.id), None);
    assert_eq!(
        sheet.viewports[1].layer_overrides.get(&mark.id),
        Some(&true)
    );
    execute(&mut app, &mut session, CommandId::Undo);
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    assert!(!drawing
        .layers()
        .any(|layer| layer.name.starts_with("CUTMARK_")));
}

#[test]
fn sectionview_extends_the_cut_line_within_bounds_and_new_sheets_hide_the_marker() {
    let (mut app, mut session) = section_app(true);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    cut(&mut app, &mut session, [20.0, 30.0], [80.0, 30.0]).expect("section");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let mark = drawing
        .layers()
        .find(|layer| layer.name.starts_with("CUTMARK_"))
        .expect("cut marker layer");
    let cut_line = drawing
        .entities()
        .find(|entity| entity.layer == mark.id && entity.draw_order == 6100)
        .expect("cut line");
    let SemanticGeometry::Line { start, end } = &cut_line.geometry else {
        panic!("the marker cut line must be a LINE");
    };
    assert!((start.x - 14.0).abs() < 1e-9, "6 left: {start:?}");
    assert!((end.x - 86.0).abs() < 1e-9, "6 right: {end:?}");
    assert_eq!((start.y, end.y), (30.0, 30.0));
    // The extension stops at the model bounds 0..100, so a later sheet still
    // fits 100×60 at 0.9 × min(2.47, 130/60) = 1.95 paper/model.
    execute(&mut app, &mut session, CommandId::NewSheet);
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let sheet_2 = drawing
        .layouts()
        .find(|layout| layout.name == "Sheet2")
        .expect("second sheet");
    assert_eq!(
        sheet_2.viewports[0].layer_overrides.get(&mark.id),
        Some(&true),
        "a new sheet hides the parent cut marker"
    );
    let scale = sheet_2.viewports[0].model_to_paper.matrix[0][0];
    assert!(
        (scale - 1.0 / 1.95).abs() < 1e-9,
        "the clamped extension must not grow model_bounds: {scale}"
    );
}

#[test]
fn sectionview_marks_a_y_axis_cut_along_the_other_perpendicular_direction() {
    let (mut app, mut session) = section_app(true);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    cut(&mut app, &mut session, [30.0, 0.0], [30.0, 60.0]).expect("section");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let mark = drawing
        .layers()
        .find(|layer| layer.name.starts_with("CUTMARK_"))
        .expect("cut marker layer");
    let mut model_lines: Vec<(f64, f64, f64, f64, i64)> = drawing
        .entities()
        .filter(|entity| entity.layer == mark.id)
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Line { start, end } => {
                Some((start.x, start.y, end.x, end.y, entity.draw_order))
            }
            _ => None,
        })
        .collect();
    model_lines.sort_by_key(|line| line.4);
    assert_eq!(model_lines.len(), 5);
    assert_eq!(
        (
            model_lines[0].0,
            model_lines[0].1,
            model_lines[0].2,
            model_lines[0].3
        ),
        (30.0, 0.0, 30.0, 60.0),
        "the vertical cut spans the model y bounds without extension"
    );
    // A Y-axis cut looks along +X: both V arrowheads point to +X, legs open
    // toward -X by ±15°.
    let half = std::f64::consts::PI / 12.0;
    let dx = -6.0 * half.cos();
    let dy = 6.0 * half.sin();
    for (index, ay) in [0.0, 60.0].into_iter().enumerate() {
        for (leg, end_y) in [ay + dy, ay - dy].into_iter().enumerate() {
            let line = model_lines[1 + index * 2 + leg];
            assert!((line.0 - 30.0).abs() < 1e-9 && (line.1 - ay).abs() < 1e-9);
            assert!((line.2 - (30.0 + dx)).abs() < 1e-9, "{line:?}");
            assert!((line.3 - end_y).abs() < 1e-9, "{line:?}");
        }
    }
    let mut labels: Vec<(Point3, String)> = drawing
        .entities()
        .filter(|entity| entity.layer == mark.id)
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { position, text, .. } => Some((*position, text.clone())),
            _ => None,
        })
        .collect();
    labels.sort_by(|a, b| a.0.y.total_cmp(&b.0.y));
    assert_eq!(labels.len(), 2);
    assert_eq!((labels[0].1.as_str(), labels[1].1.as_str()), ("A", "A"));
    assert!(
        (labels[0].0.x - 68.4).abs() < 1e-6 && (labels[0].0.y - 90.6).abs() < 1e-6,
        "{:?}",
        labels[0].0
    );
    assert!(
        (labels[1].0.x - 68.4).abs() < 1e-6 && (labels[1].0.y - 159.4).abs() < 1e-6,
        "{:?}",
        labels[1].0
    );
}
