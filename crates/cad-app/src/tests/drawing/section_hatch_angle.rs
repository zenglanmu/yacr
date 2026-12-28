//! `SECTIONVIEW ... ANGLE <deg>`: the hatch direction is selectable through
//! `SectionViewInput::hatch_angle_deg`; omitting the angle (or giving 45°)
//! keeps the historical 45° hatch coordinates exactly. The angle is normalized
//! modulo 180 (`-30` and `150` are the same line family; `180` equals `0`).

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

fn make_section(angle: Option<f64>) -> (Application, SessionState, CommandOutcome) {
    let (mut app, mut session) = section_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let outcome =
        cut_with_angle(&mut app, &mut session, [0.0, 30.0], [100.0, 30.0], angle).expect("section");
    (app, session, outcome)
}

fn cut_with_angle(
    app: &mut Application,
    session: &mut SessionState,
    start: [f64; 2],
    end: [f64; 2],
    angle: Option<f64>,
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
                hatch_scale: None,
                view_scale: None,
                pattern: None,
            }),
        },
    )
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

#[test]
fn omitted_and_45_degree_hatch_are_the_same_historical_45_geometry() {
    let (default_app, _, default_outcome) = make_section(None);
    let (explicit_app, _, explicit_outcome) = make_section(Some(45.0));
    assert_eq!(
        section_rows(&default_app),
        section_rows(&explicit_app),
        "omitted angle and ANGLE 45 must draw identical section lines"
    );
    assert_eq!(
        default_outcome.diagnostics[0].code,
        "drawing.section_created"
    );
    assert!(
        default_outcome.diagnostics[0]
            .message
            .contains("hatch 45 deg"),
        "{}",
        default_outcome.diagnostics[0].message
    );
    assert!(
        explicit_outcome.diagnostics[0]
            .message
            .contains("hatch 45 deg"),
        "{}",
        explicit_outcome.diagnostics[0].message
    );
    // The historical 45° family: all hatch lines have slope +1 (`y - x = c`).
    let hatch = hatch_segments(&default_app);
    assert_eq!(hatch.len(), 11, "100x40 rectangle at spacing 12.5");
    for &((x1, y1), (x2, y2)) in &hatch {
        assert!((y2 - x2 - (y1 - x1)).abs() < 1e-9, "slope +1");
        assert!(x2 > x1);
    }
}

#[test]
fn angle_0_draws_a_horizontal_hatch_family() {
    let (app, _, outcome) = make_section(Some(0.0));
    assert!(
        outcome.diagnostics[0].message.contains("hatch 0 deg"),
        "{}",
        outcome.diagnostics[0].message
    );
    let hatch = hatch_segments(&app);
    assert_eq!(
        hatch.len(),
        5,
        "40 high rectangle at normal step 12.5/sqrt2"
    );
    for &((x1, y1), (x2, y2)) in &hatch {
        assert!((y1 - y2).abs() < 1e-9, "horizontal line: {y1} vs {y2}");
        assert!((x1 - 0.0).abs() < 1e-9 && (x2 - 100.0).abs() < 1e-9);
        assert!((-1e-9..=40.0 + 1e-9).contains(&y1));
    }
    assert!(hatch.len() <= 40, "stays under HATCH_CAP");
}

#[test]
fn angle_90_draws_a_vertical_hatch_family() {
    let (app, _, outcome) = make_section(Some(90.0));
    assert!(
        outcome.diagnostics[0].message.contains("hatch 90 deg"),
        "{}",
        outcome.diagnostics[0].message
    );
    let hatch = hatch_segments(&app);
    assert_eq!(
        hatch.len(),
        12,
        "100 wide rectangle at normal step 12.5/sqrt2"
    );
    for &((x1, y1), (x2, y2)) in &hatch {
        assert!((x1 - x2).abs() < 1e-9, "vertical line: {x1} vs {x2}");
        assert!((y1 - 0.0).abs() < 1e-9 && (y2 - 40.0).abs() < 1e-9);
        assert!((-1e-9..=100.0 + 1e-9).contains(&x1));
    }
    assert!(hatch.len() <= 40, "stays under HATCH_CAP");
}

#[test]
fn angle_30_lines_run_at_30_degrees_and_stay_inside_the_rectangle() {
    let (app, _, _) = make_section(Some(30.0));
    let hatch = hatch_segments(&app);
    assert_eq!(hatch.len(), 9);
    let expected = 30.0_f64.to_radians();
    for &((x1, y1), (x2, y2)) in &hatch {
        let dx = x2 - x1;
        let dy = y2 - y1;
        assert!(dx.hypot(dy) > 1e-9, "non-degenerate hatch segment");
        let angle = dy.atan2(dx);
        assert!(
            (angle - expected).abs() < 1e-9,
            "hatch direction {angle} vs {expected}"
        );
        for (x, y) in [(x1, y1), (x2, y2)] {
            assert!(
                (-1e-9..=100.0 + 1e-9).contains(&x) && (-1e-9..=40.0 + 1e-9).contains(&y),
                "endpoint ({x}, {y}) outside the section rectangle"
            );
        }
        let on_boundary = x1.abs() < 1e-9
            || (x1 - 100.0).abs() < 1e-9
            || y1.abs() < 1e-9
            || (y1 - 40.0).abs() < 1e-9
            || x2.abs() < 1e-9
            || (x2 - 100.0).abs() < 1e-9
            || y2.abs() < 1e-9
            || (y2 - 40.0).abs() < 1e-9;
        assert!(on_boundary, "an endpoint is clipped to the rectangle edge");
    }
    assert!(hatch.len() <= 40, "stays under HATCH_CAP");
}

#[test]
fn angles_normalize_modulo_180_degrees() {
    // The pure normalization: [0, 180), 180 == 0, -30 == 150, 225 == 45.
    let normalize = crate::app_drawing_section::normalized_hatch_angle;
    assert_eq!(normalize(45.0), 45.0);
    assert_eq!(normalize(-30.0), 150.0);
    assert_eq!(normalize(150.0), 150.0);
    assert_eq!(normalize(180.0), 0.0);
    assert_eq!(normalize(360.0), 0.0);
    assert_eq!(normalize(225.0), 45.0);
    assert_eq!(normalize(-180.0), 0.0);
    assert_eq!(normalize(-0.0), 0.0);
    assert!(normalize(-0.0).is_sign_positive());

    let (minus_30, _, _) = make_section(Some(-30.0));
    let (plus_150, _, _) = make_section(Some(150.0));
    assert_eq!(
        section_rows(&minus_30),
        section_rows(&plus_150),
        "-30 and 150 are the same line family"
    );

    let (zero, _, _) = make_section(Some(0.0));
    let (full_turn, _, _) = make_section(Some(180.0));
    assert_eq!(
        section_rows(&zero),
        section_rows(&full_turn),
        "180 is the same line family as 0"
    );

    let (forty_five, _, _) = make_section(Some(45.0));
    let (plus_full_turn, _, _) = make_section(Some(225.0));
    assert_eq!(
        section_rows(&forty_five),
        section_rows(&plus_full_turn),
        "225 is the same line family as 45"
    );
}

#[test]
fn the_angle_changes_only_the_hatch_lines() {
    let (default_app, _, _) = make_section(None);
    let (rotated_app, _, _) = make_section(Some(30.0));
    let default_rows = section_rows(&default_app);
    let rotated_rows = section_rows(&rotated_app);
    assert_eq!(
        default_rows[..4],
        rotated_rows[..4],
        "the section rectangle outline is unchanged"
    );
    assert!(!hatch_segments(&default_app).is_empty());
    assert!(!hatch_segments(&rotated_app).is_empty());
    assert_ne!(
        hatch_segments(&default_app),
        hatch_segments(&rotated_app),
        "the hatch direction actually changed"
    );
    // Outline orders stay 6000..6003 and the whole section layer is one
    // contiguous `6000 + index` band.
    for (rows, label) in [(&default_rows, "default"), (&rotated_rows, "rotated")] {
        let expected: Vec<i64> = (6000..6000 + rows.len() as i64).collect();
        assert_eq!(
            rows.iter().map(|row| row.4).collect::<Vec<_>>(),
            expected,
            "{label} section orders are contiguous from 6000"
        );
    }
    // Label, cut marker and both viewports are identical.
    assert_eq!(
        label_position(&default_app),
        label_position(&rotated_app),
        "SECTION A-A label position is unchanged"
    );
    let cutmark = |app: &Application| -> Vec<(f64, f64, f64, f64, i64)> {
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
    };
    assert_eq!(cutmark(&default_app), cutmark(&rotated_app));
    let viewports = |app: &Application| -> Vec<(Vec<Point3>, Transform3)> {
        let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
        let sheet = drawing.layouts().next().expect("sheet");
        sheet
            .viewports
            .iter()
            .map(|viewport| (viewport.clip.clone(), viewport.model_to_paper))
            .collect()
    };
    assert_eq!(viewports(&default_app), viewports(&rotated_app));
}

#[test]
fn a_non_finite_hatch_angle_is_refused_without_writing() {
    for angle in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let (mut app, mut session) = section_app();
        execute(&mut app, &mut session, CommandId::MakeDrawing);
        let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
        let error = cut_with_angle(
            &mut app,
            &mut session,
            [0.0, 30.0],
            [100.0, 30.0],
            Some(angle),
        )
        .expect_err("non-finite angle");
        assert!(
            format!("{error}").contains("drawing.section_argument"),
            "{error}"
        );
        let after = app.workspace.documents[&DocumentId(1)].drawing.revision();
        assert_eq!(after, before);
    }
}

#[test]
fn an_angled_section_undoes_in_one_step() {
    let (mut app, mut session) = section_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let layout_id = app.workspace.documents[&DocumentId(1)]
        .drawing
        .layouts()
        .next()
        .expect("sheet")
        .id;
    let before_cut = app.workspace.documents[&DocumentId(1)].drawing.revision();
    cut_with_angle(
        &mut app,
        &mut session,
        [0.0, 30.0],
        [100.0, 30.0],
        Some(30.0),
    )
    .expect("section");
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
        "the section command and its undo each bump the revision"
    );
}
