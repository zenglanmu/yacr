//! `SECTIONVIEW ... PATTERN ANSI31|ANSI32|ANSI37`: the hatch pattern extension.
//!
//! Omitted `pattern` and explicit `ANSI31` keep the historical single-family
//! hatch geometry, row order and diagnostics bit-for-bit. `ANSI32` draws two
//! parallel families in the hatch direction (normal spacing `3 * step`, the
//! second family shifted along the normal by `sqrt(2) * step`); `ANSI37` draws
//! the historical family 1 first and the crossing family at `angle + 90°`
//! second. Both extra patterns share the 40-line cap and truncate family 2
//! first; the outline, label, cut marker, viewports, revision and single-step
//! undo stay unchanged.

use super::*;
use crate::tests::inquiry::app_from_builder;
use crate::SectionPattern;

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

fn cut_with(
    app: &mut Application,
    session: &mut SessionState,
    angle: Option<f64>,
    scale: Option<f64>,
    view_scale: Option<f64>,
    pattern: Option<SectionPattern>,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::SectionView,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::SectionView(crate::SectionViewInput {
                start: [0.0, 30.0],
                end: [100.0, 30.0],
                hatch_angle_deg: angle,
                hatch_scale: scale,
                view_scale,
                pattern,
            }),
        },
    )
}

fn make_section(
    angle: Option<f64>,
    scale: Option<f64>,
    view_scale: Option<f64>,
    pattern: Option<SectionPattern>,
) -> (Application, SessionState, CommandOutcome) {
    let (mut app, mut session) = section_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let outcome =
        cut_with(&mut app, &mut session, angle, scale, view_scale, pattern).expect("section");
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

fn assert_close(actual: f64, expected: f64, what: &str) {
    assert!(
        (actual - expected).abs() < 1e-9,
        "{what}: {actual} vs {expected}"
    );
}

#[test]
fn omitted_and_explicit_ansi31_keep_the_historical_hatch_geometry_and_diagnostics() {
    let (default_app, _, default_outcome) = make_section(None, None, None, None);
    let (explicit_app, _, explicit_outcome) =
        make_section(None, None, None, Some(SectionPattern::Ansi31));
    assert_eq!(
        section_rows(&default_app),
        section_rows(&explicit_app),
        "omitted pattern and PATTERN ANSI31 must draw identical section lines"
    );
    assert_eq!(
        default_outcome.diagnostics, explicit_outcome.diagnostics,
        "omitted pattern and PATTERN ANSI31 keep the same diagnostics"
    );
    assert_eq!(default_outcome.diagnostics.len(), 1);
    assert_eq!(
        default_outcome.diagnostics[0].code,
        "drawing.section_created"
    );
    // Historical default: 11 hatch lines (the c = -100 corner line is
    // degenerate and skipped), first c = -87.5, last c = 37.5.
    let hatch = hatch_segments(&default_app);
    assert_eq!(hatch.len(), 11, "100x40 rectangle at spacing 12.5");
    assert_close(hatch[0].0 .0, 87.5, "first hatch start x");
    assert_close(hatch[0].0 .1, 0.0, "first hatch start y");
    assert_close(hatch[0].1 .0, 100.0, "first hatch end x");
    assert_close(hatch[0].1 .1, 12.5, "first hatch end y");
    let last = hatch[10];
    assert_close(last.0 .0, 0.0, "last hatch start x");
    assert_close(last.0 .1, 37.5, "last hatch start y");
    assert_close(last.1 .0, 2.5, "last hatch end x");
    assert_close(last.1 .1, 40.0, "last hatch end y");
    for &((x1, y1), (x2, y2)) in &hatch {
        assert!((y2 - x2 - (y1 - x1)).abs() < 1e-9, "slope +1");
    }

    // The non-45 path with an explicit angle/scale also matches None exactly.
    let (default_30, _, _) = make_section(Some(30.0), Some(2.0), Some(0.5), None);
    let (ansi31_30, _, _) = make_section(
        Some(30.0),
        Some(2.0),
        Some(0.5),
        Some(SectionPattern::Ansi31),
    );
    assert_eq!(
        section_rows(&default_30),
        section_rows(&ansi31_30),
        "omitted pattern equals ANSI31 for ANGLE 30 SCALE 2 VIEWSCALE 0.5"
    );
}

#[test]
fn ansi32_draws_two_parallel_families_at_three_times_step_with_sqrt2_phase() {
    let (app, _, outcome) = make_section(None, None, None, Some(SectionPattern::Ansi32));
    assert_eq!(outcome.diagnostics.len(), 1, "under the cap");
    assert_eq!(outcome.diagnostics[0].code, "drawing.section_created");
    let hatch = hatch_segments(&app);
    // step = 12.5 / sqrt(2); family spacing = 3 * step (c step 37.5); family 2
    // is shifted by sqrt(2) * step (c shift 12.5 * sqrt(2)). Family 1's first
    // corner line (c = -100) is degenerate and skipped; family 2 has 4 lines.
    let expected_c = [
        -62.5_f64,
        -25.0,
        12.5,
        -100.0 + 12.5 * std::f64::consts::SQRT_2,
        -62.5 + 12.5 * std::f64::consts::SQRT_2,
        -25.0 + 12.5 * std::f64::consts::SQRT_2,
        12.5 + 12.5 * std::f64::consts::SQRT_2,
    ];
    assert_eq!(hatch.len(), expected_c.len(), "3 + 4 parallel lines");
    for (index, &((x1, y1), (x2, y2))) in hatch.iter().enumerate() {
        // Both families run in the hatch direction (45°, slope +1): ANSI32 is
        // parallel, never crossing.
        assert!(
            (y2 - x2 - (y1 - x1)).abs() < 1e-9,
            "line {index} is parallel to 45°: ({x1},{y1})->({x2},{y2})"
        );
        assert!(x2 > x1, "line {index} runs left to right");
        assert_close(y1 - x1, expected_c[index], &format!("line {index} c"));
        for (x, y) in [(x1, y1), (x2, y2)] {
            assert!(
                (-1e-9..=100.0 + 1e-9).contains(&x) && (-1e-9..=40.0 + 1e-9).contains(&y),
                "endpoint ({x}, {y}) outside the section rectangle"
            );
        }
    }
    // The first three lines are family 1 at c step 37.5; the next four are
    // family 2, also at c step 37.5, shifted by 12.5 * sqrt(2).
    assert_close(expected_c[1] - expected_c[0], 37.5, "family 1 c step");
    assert_close(expected_c[2] - expected_c[1], 37.5, "family 1 c step");
    assert_close(expected_c[4] - expected_c[3], 37.5, "family 2 c step");
    // The family 1 corner line at c = -100 was skipped, so compare the
    // family 2 origin against that rectangle-normal start.
    assert_close(
        expected_c[3] - (-100.0_f64),
        12.5 * std::f64::consts::SQRT_2,
        "family 2 phase from offset_low",
    );
}

#[test]
fn ansi32_composes_with_angle_scale_and_viewscale_without_touching_the_view() {
    let (base_app, _, _) = make_section(Some(30.0), Some(2.0), Some(0.5), None);
    let (pattern_app, _, outcome) = make_section(
        Some(30.0),
        Some(2.0),
        Some(0.5),
        Some(SectionPattern::Ansi32),
    );
    assert_eq!(outcome.diagnostics.len(), 1);
    // Outline, label, cut marker and viewport transforms are unchanged.
    assert_eq!(
        section_rows(&base_app)[..4],
        section_rows(&pattern_app)[..4],
        "the section rectangle outline is unchanged"
    );
    assert_eq!(label_position(&base_app), label_position(&pattern_app));
    assert_eq!(cutmark_rows(&base_app), cutmark_rows(&pattern_app));
    assert_eq!(viewports(&base_app), viewports(&pattern_app));
    // Only the hatch changes: every ANSI32 line follows the 30° hatch angle.
    let hatch = hatch_segments(&pattern_app);
    assert_eq!(hatch.len(), 3, "1 family-1 + 2 family-2 lines");
    assert_ne!(
        hatch_segments(&base_app),
        hatch,
        "the pattern changed the hatch"
    );
    let expected = 30.0_f64.to_radians();
    for &((x1, y1), (x2, y2)) in &hatch {
        let angle = (y2 - y1).atan2(x2 - x1);
        assert!(
            (angle - expected).abs() < 1e-9,
            "ANSI32 line direction {angle} vs {expected}"
        );
        for (x, y) in [(x1, y1), (x2, y2)] {
            assert!(
                (-1e-9..=100.0 + 1e-9).contains(&x) && (-1e-9..=40.0 + 1e-9).contains(&y),
                "endpoint ({x}, {y}) outside the section rectangle"
            );
        }
    }
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("hatch 30 deg, scale 2"),
        "{}",
        outcome.diagnostics[0].message
    );
}

#[test]
fn ansi37_draws_the_single_family_then_the_crossing_family_at_angle_plus_90() {
    let (ansi31_app, _, _) = make_section(None, None, None, None);
    let (app, _, outcome) = make_section(None, None, None, Some(SectionPattern::Ansi37));
    let single = hatch_segments(&ansi31_app);
    let hatch = hatch_segments(&app);
    assert_eq!(single.len(), 11);
    // Family 1 is the historical single family, line for line, in order.
    // Family 2's first corner line (offset at (100,40)) is degenerate and
    // skipped, leaving 11 lines at 135°.
    assert_eq!(hatch.len(), 11 + 11, "11 at 45° + 11 at 135°");
    assert_eq!(
        hatch[..11],
        single[..],
        "ANSI37 family 1 is the ANSI31 hatch verbatim"
    );
    // Family 2 crosses at 135° (angle 45 + 90), so the slope is -1.
    let expected_second = 135.0_f64.to_radians();
    for (index, &((x1, y1), (x2, y2))) in hatch[11..].iter().enumerate() {
        let angle = (y2 - y1).atan2(x2 - x1);
        assert!(
            (angle - expected_second).abs() < 1e-9,
            "family 2 line {index} direction {angle} vs {expected_second}"
        );
        assert!(
            (y2 + x2 - (y1 + x1)).abs() < 1e-9,
            "family 2 line {index} slope -1"
        );
        for (x, y) in [(x1, y1), (x2, y2)] {
            assert!(
                (-1e-9..=100.0 + 1e-9).contains(&x) && (-1e-9..=40.0 + 1e-9).contains(&y),
                "endpoint ({x}, {y}) outside the section rectangle"
            );
        }
    }
    // Under the cap: one section_created diagnostic, unchanged wording.
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "drawing.section_created");
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("hatch 45 deg, scale 1"),
        "{}",
        outcome.diagnostics[0].message
    );
    // 4 outline + 22 hatch model rows, one contiguous order band (the paper
    // label follows at the next order).
    let rows = section_rows(&app);
    assert_eq!(
        rows.len(),
        4 + 22,
        "section layer rows excluding the paper label"
    );
    let expected_orders: Vec<i64> = (6000..6000 + rows.len() as i64).collect();
    assert_eq!(
        rows.iter().map(|row| row.4).collect::<Vec<_>>(),
        expected_orders,
        "hatch orders stay contiguous after the outline"
    );
}

#[test]
fn ansi37_caps_both_families_at_forty_lines_and_appends_the_truncated_diagnostic() {
    let (app, _, outcome) = make_section(Some(0.0), Some(0.25), None, Some(SectionPattern::Ansi37));
    let step = 12.5_f64 / std::f64::consts::SQRT_2 * 0.25;
    let hatch = hatch_segments(&app);
    assert_eq!(hatch.len(), 40, "the two families share the 40-line cap");
    // Family 1 (angle 0) fills 19 horizontal lines at y = k * step.
    let family1 = 19;
    for (k, &((x1, y1), (x2, y2))) in hatch[..family1].iter().enumerate() {
        assert_close(y1, k as f64 * step, "family 1 y");
        assert_close(y2, k as f64 * step, "family 1 y");
        assert_close(x1, 0.0, "family 1 left");
        assert_close(x2, 100.0, "family 1 right");
    }
    // Family 2 (angle 90) fills the remaining 21 vertical lines at
    // x = 100 - j * step (its offsets start at the lowest normal offset -100).
    for (j, &((x1, y1), (x2, y2))) in hatch[family1..].iter().enumerate() {
        assert_close(x1, 100.0 - j as f64 * step, "family 2 x");
        assert_close(x2, 100.0 - j as f64 * step, "family 2 x");
        assert_close(y1, 0.0, "family 2 bottom");
        assert_close(y2, 40.0, "family 2 top");
    }
    assert_eq!(outcome.diagnostics.len(), 2);
    assert_eq!(outcome.diagnostics[0].code, "drawing.section_created");
    assert_eq!(
        outcome.diagnostics[1].code,
        "drawing.section_hatch_truncated"
    );
    let truncated = &outcome.diagnostics[1].message;
    assert!(truncated.contains("capped at 40"), "{truncated}");
    assert!(truncated.contains("angle 0 deg, scale 0.25"), "{truncated}");
    assert!(truncated.contains("increase SCALE"), "{truncated}");
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("(45 rows, hatch 0 deg, scale 0.25)"),
        "{}",
        outcome.diagnostics[0].message
    );
    // 4 outline + 40 hatch + 1 label = 45 model rows on the section layer.
    assert_eq!(section_rows(&app).len(), 4 + 40);
    // The next family-2 candidate still lies inside the rectangle.
    let next = 100.0 - 21.0 * step;
    assert!(next > 0.0 && next < 100.0, "next vertical x={next}");
}

#[test]
fn ansi32_caps_the_second_family_at_forty_lines_and_appends_the_truncated_diagnostic() {
    let (app, _, outcome) = make_section(Some(0.0), Some(0.05), None, Some(SectionPattern::Ansi32));
    let step = 12.5_f64 / std::f64::consts::SQRT_2 * 0.05;
    let family_step = 3.0 * step;
    let phase = std::f64::consts::SQRT_2 * step;
    let hatch = hatch_segments(&app);
    assert_eq!(hatch.len(), 40, "the two families share the 40-line cap");
    // Family 1 (angle 0) fills 31 horizontal lines at y = k * 3 * step.
    let family1 = 31;
    for (k, &((x1, y1), (x2, y2))) in hatch[..family1].iter().enumerate() {
        assert_close(y1, k as f64 * family_step, "family 1 y");
        assert_close(y2, k as f64 * family_step, "family 1 y");
        assert_close(x1, 0.0, "family 1 left");
        assert_close(x2, 100.0, "family 1 right");
    }
    // Family 2 is parallel (still angle 0), shifted by sqrt(2) * step along
    // the normal; only its first 9 lines fit before the cap.
    for (k, &((x1, y1), (x2, y2))) in hatch[family1..].iter().enumerate() {
        assert_close(y1, phase + k as f64 * family_step, "family 2 y");
        assert_close(y2, phase + k as f64 * family_step, "family 2 y");
        assert_close(x1, 0.0, "family 2 left");
        assert_close(x2, 100.0, "family 2 right");
    }
    assert_eq!(outcome.diagnostics.len(), 2);
    assert_eq!(
        outcome.diagnostics[1].code,
        "drawing.section_hatch_truncated"
    );
    let truncated = &outcome.diagnostics[1].message;
    assert!(truncated.contains("capped at 40"), "{truncated}");
    assert!(truncated.contains("angle 0 deg, scale 0.05"), "{truncated}");
    // The next family-2 candidate still lies inside the rectangle.
    let next = phase + 9.0 * family_step;
    assert!(next > 0.0 && next < 40.0, "next family-2 y={next}");
}

#[test]
fn pattern_sections_undo_in_one_step_and_keep_viewports_markers_and_labels() {
    for pattern in [SectionPattern::Ansi32, SectionPattern::Ansi37] {
        let (mut app, mut session) = section_app();
        execute(&mut app, &mut session, CommandId::MakeDrawing);
        let layout_id = app.workspace.documents[&DocumentId(1)]
            .drawing
            .layouts()
            .next()
            .expect("sheet")
            .id;
        let before_cut = app.workspace.documents[&DocumentId(1)].drawing.revision();
        cut_with(&mut app, &mut session, None, None, None, Some(pattern)).expect("section");
        let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
        let sheet = drawing.layout(layout_id).expect("sheet");
        assert_eq!(sheet.viewports.len(), 2, "base + section viewports");
        let section = drawing
            .layers()
            .find(|layer| layer.name.starts_with("SECTION_"))
            .expect("section layer");
        let overlap = drawing
            .layers()
            .find(|layer| layer.name.starts_with("CUTMARK_"))
            .expect("cut marker layer");
        assert!(drawing.entities().any(|entity| matches!(
            &entity.geometry,
            SemanticGeometry::Text { text, .. } if text == "SECTION A-A"
        )));
        let hatch_count = drawing
            .entities()
            .filter(|entity| entity.layer == section.id && entity.space == SpaceId::Model)
            .count()
            - 4;
        match pattern {
            SectionPattern::Ansi32 => assert_eq!(hatch_count, 7, "ANSI32 default hatch"),
            SectionPattern::Ansi37 => assert_eq!(hatch_count, 22, "ANSI37 default hatch"),
            SectionPattern::Ansi31 => unreachable!("ANSI31 covered elsewhere"),
        }
        assert_eq!(
            sheet.viewports[0].layer_overrides.get(&section.id),
            Some(&true),
            "the parent view hides the section layer"
        );
        assert_eq!(
            sheet.viewports[1].layer_overrides.get(&section.id),
            None,
            "the section viewport shows the section layer"
        );
        assert_eq!(
            sheet.viewports[1].layer_overrides.get(&overlap.id),
            Some(&true),
            "the section viewport hides the parent cut marker"
        );
        // One command bumps the revision once, one undo restores the sheet.
        assert_eq!(
            drawing.revision(),
            Revision(before_cut.0 + 1),
            "the patterned section is a single command step"
        );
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
            "the patterned section command and its undo each bump the revision"
        );
    }
}
