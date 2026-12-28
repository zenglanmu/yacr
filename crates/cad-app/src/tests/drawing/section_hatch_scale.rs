//! `SECTIONVIEW ... SCALE <factor>`: the hatch spacing is multiplied by the
//! scale factor through `SectionViewInput::hatch_scale`; omitting it (or
//! giving 1.0) keeps the historical section geometry bit-for-bit, and every
//! other scale only changes the hatch lines (outline, label, viewports and the
//! parent cut marker stay identical).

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

#[test]
fn omitted_scale_and_scale_one_are_bit_identical_to_the_default_hatch() {
    let (default_app, _, default_outcome) = make_section(None, None);
    let (scale_one_app, _, scale_one_outcome) = make_section(None, Some(1.0));
    let (angle_45_scale_one_app, _, _) = make_section(Some(45.0), Some(1.0));
    assert_eq!(
        section_rows(&default_app),
        section_rows(&scale_one_app),
        "omitted scale and SCALE 1 must draw identical section lines"
    );
    assert_eq!(
        section_rows(&default_app),
        section_rows(&angle_45_scale_one_app),
        "ANGLE 45 SCALE 1 must equal the default section"
    );
    for outcome in [&default_outcome, &scale_one_outcome] {
        assert_eq!(outcome.diagnostics[0].code, "drawing.section_created");
        assert!(
            outcome.diagnostics[0]
                .message
                .contains("hatch 45 deg, scale 1"),
            "{}",
            outcome.diagnostics[0].message
        );
    }
    // The generic branch at scale 1 is also bit-identical to the omitted scale.
    let (angle_30_app, _, _) = make_section(Some(30.0), None);
    let (angle_30_scale_one_app, _, _) = make_section(Some(30.0), Some(1.0));
    assert_eq!(
        section_rows(&angle_30_app),
        section_rows(&angle_30_scale_one_app),
        "SCALE 1 must not perturb the generic hatch family"
    );
    // The historical 45° family: 11 lines with slope +1 (100x40 at spacing 12.5).
    let hatch = hatch_segments(&default_app);
    assert_eq!(hatch.len(), 11);
    for &((x1, y1), (x2, y2)) in &hatch {
        assert!((y2 - x2 - (y1 - x1)).abs() < 1e-9, "slope +1");
        assert!(x2 > x1);
    }
}

#[test]
fn scale_two_without_angle_doubles_the_45_degree_hatch_spacing() {
    let (app, _, outcome) = make_section(None, Some(2.0));
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("hatch 45 deg, scale 2"),
        "{}",
        outcome.diagnostics[0].message
    );
    let hatch = hatch_segments(&app);
    // Generic 45° family at `step = (spacing/sqrt(2)) * 2`: intercepts
    // `y - x = c` step by 25 (spacing 12.5 × 2); the two corner-tangent lines
    // (c = -100 and c = 40) clip to zero length, leaving five segments.
    assert_eq!(hatch.len(), 5, "doubled spacing on the 100x40 rectangle");
    let centers: Vec<f64> = hatch.iter().map(|&((x, y), _)| y - x).collect();
    for &((x1, y1), (x2, y2)) in &hatch {
        assert!(x2 > x1, "non-degenerate segment");
        assert!((y2 - x2 - (y1 - x1)).abs() < 1e-9, "45 degree line");
        for (x, y) in [(x1, y1), (x2, y2)] {
            assert!(
                (-1e-9..=100.0 + 1e-9).contains(&x) && (-1e-9..=40.0 + 1e-9).contains(&y),
                "endpoint ({x}, {y}) outside the section rectangle"
            );
        }
    }
    let spacing = 100.0_f64.max(40.0) / 8.0;
    let expected_normal = spacing / std::f64::consts::SQRT_2 * 2.0;
    for pair in centers.windows(2) {
        let normal_distance = (pair[1] - pair[0]).abs() / 2.0_f64.sqrt();
        assert!(
            (normal_distance - expected_normal).abs() < 1e-9,
            "normal step {normal_distance} vs {expected_normal}"
        );
    }
    let (default_app, _, _) = make_section(None, None);
    let default_hatch = hatch_segments(&default_app);
    assert_ne!(
        hatch.len(),
        default_hatch.len(),
        "SCALE 2 actually changes the hatch count"
    );
}

#[test]
fn angle_zero_scale_two_doubles_the_horizontal_hatch_spacing() {
    let (app, _, outcome) = make_section(Some(0.0), Some(2.0));
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("hatch 0 deg, scale 2"),
        "{}",
        outcome.diagnostics[0].message
    );
    let hatch = hatch_segments(&app);
    // Horizontal family at `step = (spacing/sqrt(2)) * 2 = 25 / sqrt(2)`:
    // y = 0, 17.68, 35.36 (three lines: 0 + 2*step still below 40).
    assert_eq!(hatch.len(), 3, "doubled spacing on the 100x40 rectangle");
    let expected_step = 12.5_f64 / std::f64::consts::SQRT_2 * 2.0;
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
    let (default_app, _, _) = make_section(Some(0.0), None);
    let default_hatch = hatch_segments(&default_app);
    assert_eq!(default_hatch.len(), 5, "unscaled angle 0 has five lines");
}

#[test]
fn angle_30_scale_half_halves_the_hatch_spacing() {
    let (app, _, outcome) = make_section(Some(30.0), Some(0.5));
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("hatch 30 deg, scale 0.5"),
        "{}",
        outcome.diagnostics[0].message
    );
    let hatch = hatch_segments(&app);
    // Generic 30° family at `step = (spacing/sqrt(2)) * 0.5`; the two
    // corner-tangent extremes clip to zero length, leaving 19 of the 20
    // candidate offsets.
    assert_eq!(hatch.len(), 19);
    let expected = 30.0_f64.to_radians();
    let normal = (-expected.sin(), expected.cos());
    let expected_step = 12.5_f64 / std::f64::consts::SQRT_2 * 0.5;
    let offsets: Vec<f64> = hatch
        .iter()
        .map(|&((x, y), _)| normal.0 * x + normal.1 * y)
        .collect();
    for pair in offsets.windows(2) {
        assert!(
            ((pair[1] - pair[0]) - expected_step).abs() < 1e-9,
            "normal step {} vs {expected_step}",
            pair[1] - pair[0]
        );
    }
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
    }
    assert!(hatch.len() <= 40, "stays under HATCH_CAP");
    let (default_app, _, _) = make_section(Some(30.0), None);
    let default_hatch = hatch_segments(&default_app);
    assert_eq!(default_hatch.len(), 9, "unscaled angle 30 has nine lines");
}

#[test]
fn the_scale_changes_only_the_hatch_lines() {
    let (default_app, _, _) = make_section(None, None);
    let (scaled_app, _, _) = make_section(None, Some(2.0));
    let default_rows = section_rows(&default_app);
    let scaled_rows = section_rows(&scaled_app);
    assert_eq!(
        default_rows[..4],
        scaled_rows[..4],
        "the section rectangle outline is unchanged"
    );
    assert!(!hatch_segments(&default_app).is_empty());
    assert!(!hatch_segments(&scaled_app).is_empty());
    assert_ne!(
        hatch_segments(&default_app),
        hatch_segments(&scaled_app),
        "the hatch spacing actually changed"
    );
    // Outline orders stay 6000..6003 and the whole section layer is one
    // contiguous `6000 + index` band.
    for (rows, label) in [(&default_rows, "default"), (&scaled_rows, "scaled")] {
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
        label_position(&scaled_app),
        "SECTION A-A label position is unchanged"
    );
    assert_eq!(cutmark_rows(&default_app), cutmark_rows(&scaled_app));
    assert_eq!(viewports(&default_app), viewports(&scaled_app));
}

#[test]
fn a_tiny_scale_truncates_the_hatch_at_the_cap() {
    // Horizontal family at `step = (12.5/sqrt(2)) * 0.1` would cross the
    // 40-unit height with ~45 lines; the `HATCH_CAP + 4` guard stops after
    // exactly 40 hatch lines (4 outline lines are already in `segments`).
    let (app, _, outcome) = make_section(Some(0.0), Some(0.1));
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("hatch 0 deg, scale 0.1"),
        "{}",
        outcome.diagnostics[0].message
    );
    assert_eq!(
        outcome.diagnostics.len(),
        2,
        "a capped hatch reports the truncation diagnostic after section_created"
    );
    assert_eq!(
        outcome.diagnostics[1].code,
        "drawing.section_hatch_truncated"
    );
    let hatch = hatch_segments(&app);
    assert_eq!(hatch.len(), 40, "the cap truncates extra hatch lines");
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
    assert!(hatch.len() <= 40, "never exceeds HATCH_CAP");
}

#[test]
fn an_invalid_hatch_scale_is_refused_without_writing() {
    for scale in [
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        0.0,
        -0.5,
        1000.5,
    ] {
        let (mut app, mut session) = section_app();
        execute(&mut app, &mut session, CommandId::MakeDrawing);
        let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
        let error = cut_with_scale(
            &mut app,
            &mut session,
            [0.0, 30.0],
            [100.0, 30.0],
            None,
            Some(scale),
        )
        .expect_err("invalid hatch scale");
        assert!(
            format!("{error}").contains("drawing.section_argument"),
            "{error}"
        );
        let after = app.workspace.documents[&DocumentId(1)].drawing.revision();
        assert_eq!(after, before, "a refused scale must not write the drawing");
    }
    // The inclusive upper bound is accepted by the host.
    let (mut app, mut session) = section_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    cut_with_scale(
        &mut app,
        &mut session,
        [0.0, 30.0],
        [100.0, 30.0],
        None,
        Some(1000.0),
    )
    .expect("the upper bound 1000 is accepted");
}

#[test]
fn a_scaled_section_undoes_in_one_step() {
    let (mut app, mut session) = section_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let layout_id = app.workspace.documents[&DocumentId(1)]
        .drawing
        .layouts()
        .next()
        .expect("sheet")
        .id;
    let before_cut = app.workspace.documents[&DocumentId(1)].drawing.revision();
    cut_with_scale(
        &mut app,
        &mut session,
        [0.0, 30.0],
        [100.0, 30.0],
        None,
        Some(2.0),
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
