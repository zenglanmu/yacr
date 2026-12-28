//! `SECTIONVIEW` hatch cap: the section hatch is capped at 40 lines; when more
//! lines would fit the section rectangle the first 40 are drawn and the command
//! adds a `drawing.section_hatch_truncated` diagnostic after the unchanged
//! `drawing.section_created` one. Sections under the cap keep the single
//! `drawing.section_created` diagnostic and identical geometry.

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

fn section_app() -> (Application, SessionState) {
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
    b.insert_entity(box_body(10)).unwrap();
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

fn cut_with_scale(
    app: &mut Application,
    session: &mut SessionState,
    start: [f64; 2],
    end: [f64; 2],
    angle: Option<f64>,
    scale: Option<f64>,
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
                hatch_angle_deg: angle,
                hatch_scale: scale,
                view_scale: None,
                pattern: None,
            }),
        },
    )
}

fn make_section(
    angle: Option<f64>,
    scale: Option<f64>,
) -> (Application, SessionState, CommandOutcome) {
    let (mut app, mut session) = section_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let outcome = cut_with_scale(
        &mut app,
        &mut session,
        [0.0, 30.0],
        [100.0, 30.0],
        angle,
        scale,
    )
    .expect("section");
    (app, session, outcome)
}

/// Every LINE on the `SECTION_<n>` layer as `(x1, y1, x2, y2, draw_order)`,
/// sorted by draw order. The first four are the outline; the rest are hatch.
fn section_rows(app: &Application) -> Vec<(f64, f64, f64, f64, i64)> {
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let layer = drawing
        .layers()
        .find(|layer| layer.name.starts_with("SECTION_"))
        .expect("section layer");
    let mut rows: Vec<(f64, f64, f64, f64, i64)> = drawing
        .entities()
        .filter(|entity| entity.layer == layer.id && entity.space == SpaceId::Model)
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Line { start, end } => {
                Some((start.x, start.y, end.x, end.y, entity.draw_order))
            }
            _ => None,
        })
        .collect();
    rows.sort_by_key(|row| row.4);
    rows
}

fn hatch_segments(app: &Application) -> Vec<((f64, f64), (f64, f64))> {
    section_rows(app)
        .into_iter()
        .skip(4)
        .map(|(x1, y1, x2, y2, _)| ((x1, y1), (x2, y2)))
        .collect()
}

fn layer_name(app: &Application, prefix: &str) -> String {
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    drawing
        .layers()
        .find(|layer| layer.name.starts_with(prefix))
        .unwrap_or_else(|| panic!("{prefix} layer"))
        .name
        .clone()
}

fn label_position(app: &Application) -> (f64, f64) {
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    drawing
        .entities()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, position, .. } if text == "SECTION A-A" => {
                Some((position.x, position.y))
            }
            _ => None,
        })
        .expect("SECTION A-A label")
}

fn cutmark_rows(app: &Application) -> Vec<(f64, f64, f64, f64, i64)> {
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let mark = drawing
        .layers()
        .find(|layer| layer.name.starts_with("CUTMARK_"))
        .expect("cutmark layer");
    let mut rows: Vec<_> = drawing
        .entities()
        .filter(|entity| entity.layer == mark.id)
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Line { start, end } => {
                Some((start.x, start.y, end.x, end.y, entity.draw_order))
            }
            _ => None,
        })
        .collect();
    rows.sort_by_key(|row| row.4);
    rows
}

fn viewports(app: &Application) -> Vec<(Vec<Point3>, Transform3)> {
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let sheet = drawing.layouts().next().expect("sheet");
    sheet
        .viewports
        .iter()
        .map(|viewport| (viewport.clip.clone(), viewport.model_to_paper))
        .collect()
}

/// The historical `drawing.section_created` message for this fixture, with the
/// actual section/cutmark layer names and row counts filled in.
fn section_created_message(
    app: &Application,
    section_rows: usize,
    mark_rows: usize,
    angle: f64,
    scale: f64,
) -> String {
    format!(
        "SECTIONVIEW: added a {} section view ({section_rows} rows, hatch {angle} deg, scale \
         {scale}) from the display bounds of one body and a {} parent cut marker ({mark_rows} \
         rows: cut line, two view arrows, two A labels); stepped/partial sections, hollow \
         cavities and associative updates are NOT IMPLEMENTED",
        layer_name(app, "SECTION_"),
        layer_name(app, "CUTMARK_"),
    )
}

#[test]
fn sections_under_the_cap_keep_one_created_diagnostic() {
    for (angle, scale) in [(None, None), (None, Some(2.0)), (Some(30.0), Some(0.5))] {
        let (app, _, outcome) = make_section(angle, scale);
        assert_eq!(
            outcome.diagnostics.len(),
            1,
            "an uncapped section reports only section_created (angle {angle:?}, scale {scale:?})"
        );
        assert_eq!(outcome.diagnostics[0].code, "drawing.section_created");
        assert!(
            outcome
                .diagnostics
                .iter()
                .all(|diagnostic| diagnostic.code != "drawing.section_hatch_truncated"),
            "no truncation diagnostic below the cap"
        );
        let hatch = hatch_segments(&app);
        assert!(
            hatch.len() < 40,
            "fixture stays under the cap, got {}",
            hatch.len()
        );
    }
    // The default section's single diagnostic message is unchanged verbatim:
    // 4 outline + 11 hatch + 1 label = 16 section rows; cut line + 4 arrow legs
    // + 2 A labels = 7 cutmark rows.
    let (app, _, outcome) = make_section(None, None);
    assert_eq!(hatch_segments(&app).len(), 11);
    assert_eq!(
        outcome.diagnostics[0].message,
        section_created_message(&app, 16, 7, 45.0, 1.0)
    );
}

#[test]
fn a_small_scale_truncates_the_hatch_and_appends_the_truncated_diagnostic() {
    let (app, _, outcome) = make_section(Some(0.0), Some(0.1));
    assert_eq!(
        outcome.diagnostics.len(),
        2,
        "a capped hatch adds the truncation diagnostic after section_created"
    );
    assert_eq!(outcome.diagnostics[0].code, "drawing.section_created");
    assert_eq!(
        outcome.diagnostics[1].code,
        "drawing.section_hatch_truncated"
    );
    assert_eq!(outcome.diagnostics[0].object, None);
    assert_eq!(outcome.diagnostics[1].object, None);
    let truncated = &outcome.diagnostics[1].message;
    assert!(
        truncated.contains("capped at 40"),
        "truncation diagnostic names the cap: {truncated}"
    );
    assert!(
        truncated.contains("angle 0 deg, scale 0.1"),
        "truncation diagnostic names the hatch angle and scale: {truncated}"
    );
    assert!(
        truncated.contains("increase SCALE"),
        "truncation diagnostic points at SCALE: {truncated}"
    );
    // The section_created diagnostic keeps its historical message, with the
    // capped row count (4 outline + 40 hatch + 1 label = 45).
    assert_eq!(
        outcome.diagnostics[0].message,
        section_created_message(&app, 45, 7, 0.0, 0.1)
    );
    // Four outline lines and exactly 40 hatch lines on the section layer.
    let rows = section_rows(&app);
    assert_eq!(
        rows.len(),
        44,
        "section layer holds 4 outline + 40 hatch lines"
    );
    let hatch = hatch_segments(&app);
    assert_eq!(hatch.len(), 40, "the hatch is capped at 40 lines");
    let expected_step = 12.5_f64 / std::f64::consts::SQRT_2 * 0.1;
    let ys: Vec<f64> = hatch.iter().map(|&((_, y), _)| y).collect();
    assert!((ys[0] - 0.0).abs() < 1e-9);
    for pair in ys.windows(2) {
        assert!(
            ((pair[1] - pair[0]) - expected_step).abs() < 1e-9,
            "horizontal step {} vs {expected_step}",
            pair[1] - pair[0]
        );
    }
    for &((x1, y1), (x2, y2)) in &hatch {
        assert!((y1 - y2).abs() < 1e-9, "horizontal line: {y1} vs {y2}");
        assert!((x1 - 0.0).abs() < 1e-9 && (x2 - 100.0).abs() < 1e-9);
        assert!((-1e-9..=40.0 + 1e-9).contains(&y1));
    }
    // One more offset would still cross the rectangle: the hatch really was
    // truncated rather than ending naturally.
    let next_y = ys[39] + expected_step;
    assert!(
        next_y <= 40.0 + 1e-9,
        "next candidate offset {next_y} is inside the section rectangle"
    );
}

#[test]
fn a_truncated_section_keeps_outline_label_cutmark_viewports_and_undo() {
    let (default_app, _, _) = make_section(None, None);
    let (mut app, mut session) = section_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let layout_id = app.workspace.documents[&DocumentId(1)]
        .drawing
        .layouts()
        .next()
        .expect("sheet")
        .id;
    let before_cut = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome = cut_with_scale(
        &mut app,
        &mut session,
        [0.0, 30.0],
        [100.0, 30.0],
        Some(0.0),
        Some(0.1),
    )
    .expect("section");
    assert_eq!(outcome.diagnostics.len(), 2);
    let default_rows = section_rows(&default_app);
    let truncated_rows = section_rows(&app);
    assert_eq!(
        default_rows[..4],
        truncated_rows[..4],
        "the section rectangle outline is unchanged"
    );
    let expected: Vec<i64> = (6000..6000 + truncated_rows.len() as i64).collect();
    assert_eq!(
        truncated_rows.iter().map(|row| row.4).collect::<Vec<_>>(),
        expected,
        "truncated section orders are contiguous from 6000"
    );
    assert_eq!(
        label_position(&default_app),
        label_position(&app),
        "SECTION A-A label position is unchanged"
    );
    assert_eq!(cutmark_rows(&default_app), cutmark_rows(&app));
    assert_eq!(viewports(&default_app), viewports(&app));
    execute(&mut app, &mut session, CommandId::Undo);
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    assert_eq!(drawing.layout(layout_id).expect("sheet").viewports.len(), 1);
    assert!(!drawing
        .layers()
        .any(|layer| layer.name.starts_with("SECTION_")));
    assert!(!drawing
        .layers()
        .any(|layer| layer.name.starts_with("CUTMARK_")));
    assert_eq!(
        drawing.revision(),
        Revision(before_cut.0 + 2),
        "the truncated section command and its undo each bump the revision"
    );
}
