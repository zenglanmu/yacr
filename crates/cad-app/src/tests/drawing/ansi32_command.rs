
fn cut_with_scale(
    app: &mut Application,
    session: &mut SessionState,
    max_x: f64,
    max_y: f64,
    angle_deg: f64,
    scale: f64,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::SectionView,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::SectionView(crate::SectionViewInput {
                start: [0.0, max_y / 2.0],
                end: [max_x, max_y / 2.0],
                hatch_angle_deg: Some(angle_deg),
                hatch_scale: Some(scale),
                view_scale: None,
                pattern: Some(SectionPattern::Ansi32),
            }),
        },
    )
}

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

fn hatch_segments(app: &Application) -> Vec<HatchSegment> {
    section_rows(app)
        .into_iter()
        .skip(4)
        .map(|(x1, y1, x2, y2, _)| ((x1, y1), (x2, y2)))
        .collect()
}

#[test]
fn ansi32_command_keeps_the_truncated_diagnostic_and_dash_segments_under_the_cap() {
    // Under the cap: 7 candidate lines x 16 dashes = 112 segments, no
    // `drawing.section_hatch_truncated` diagnostic.
    let (mut app, mut session) = section_app([100.0, 60.0, 40.0]);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let outcome = cut_with_scale(&mut app, &mut session, 100.0, 60.0, 0.0, 0.5).expect("section");
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "drawing.section_created");
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("hatch 0 deg, scale 0.5"),
        "{}",
        outcome.diagnostics[0].message
    );
    let hatch = hatch_segments(&app);
    assert_eq!(hatch.len(), 7 * 16, "112 dash segments");
    assert!(hatch.len() > HATCH_CAP, "dash segments exceed the line cap");
    let step = 12.5 / std::f64::consts::SQRT_2 * 0.5;
    let family_step = 3.0 * step;
    let phase = std::f64::consts::SQRT_2 * step;
    let groups = grouped_lines(&hatch);
    assert_eq!(groups.len(), 7, "candidate lines, not dashes, count");
    for (line, (y, dashes)) in groups.iter().enumerate() {
        let expected_y = if line < 4 {
            line as f64 * family_step
        } else {
            phase + (line - 4) as f64 * family_step
        };
        assert_close(*y, expected_y, &format!("candidate line {line} y"));
        assert_eq!(dashes.len(), 16, "line {line} dash count");
    }
    assert!(outcome
        .diagnostics
        .iter()
        .all(|diagnostic| diagnostic.code != "drawing.section_hatch_truncated"));
    assert_eq!(outcome.diagnostics[0].code, "drawing.section_created");

    // Over the cap: 38 family-1 candidates + 2 family-2 candidates = 40
    // candidate lines x 8 dashes = 320 segments, with the unchanged
    // `drawing.section_hatch_truncated` code and message.
    let (mut app, mut session) = section_app([10.0, 60.0, 100.0]);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let outcome = cut_with_scale(&mut app, &mut session, 10.0, 60.0, 0.0, 0.1).expect("section");
    assert_eq!(outcome.diagnostics.len(), 2);
    assert_eq!(outcome.diagnostics[0].code, "drawing.section_created");
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("(325 rows, hatch 0 deg, scale 0.1)"),
        "{}",
        outcome.diagnostics[0].message
    );
    assert_eq!(
        outcome.diagnostics[1].code,
        "drawing.section_hatch_truncated"
    );
    assert_eq!(
        outcome.diagnostics[1].message,
        "SECTIONVIEW: the hatch was capped at 40 lines (angle 0 deg, scale 0.1); \
         increase SCALE to draw fewer, longer-spaced lines"
    );
    let hatch = hatch_segments(&app);
    assert_eq!(hatch.len(), 40 * 8, "320 dash segments");
    let step = 12.5 / std::f64::consts::SQRT_2 * 0.1;
    let family_step = 3.0 * step;
    let phase = std::f64::consts::SQRT_2 * step;
    let groups = grouped_lines(&hatch);
    assert_eq!(groups.len(), HATCH_CAP, "40 candidate lines");
    for (line, (y, dashes)) in groups.iter().enumerate() {
        let expected_y = if line < 38 {
            line as f64 * family_step
        } else {
            phase + (line - 38) as f64 * family_step
        };
        assert_close(*y, expected_y, &format!("candidate line {line} y"));
        assert_eq!(dashes.len(), 8, "line {line} dash count");
    }
    let next = phase + 2.0 * family_step;
    assert!(next > 0.0 && next < 100.0, "next candidate y={next}");
    assert_eq!(section_rows(&app).len(), 4 + 40 * 8);
}

#[test]
fn ansi31_and_ansi37_keep_their_historical_geometry() {
    let ansi31 = section_hatch(
        (0.0, 100.0),
        (0.0, 40.0),
        45.0,
        1.0,
        Some(SectionPattern::Ansi31),
    );
    let omitted = section_hatch((0.0, 100.0), (0.0, 40.0), 45.0, 1.0, None);
    assert!(!ansi31.truncated);
    assert_eq!(ansi31.segments, omitted.segments);
    assert_eq!(ansi31.segments[..4], outline(0.0, 100.0, 0.0, 40.0));
    let single = &ansi31.segments[4..];
    assert_eq!(single.len(), 11, "historical default single family");
    assert_eq!(single[0], ((87.5, 0.0), (100.0, 12.5)));
    assert_eq!(single[10], ((0.0, 37.5), (2.5, 40.0)));
    for &((x1, y1), (x2, y2)) in single {
        assert!((y2 - x2 - (y1 - x1)).abs() < EPS, "ANSI31 line slope +1");
    }
    let ansi37 = section_hatch(
        (0.0, 100.0),
        (0.0, 40.0),
        45.0,
        1.0,
        Some(SectionPattern::Ansi37),
    );
    assert!(!ansi37.truncated);
    assert_eq!(ansi37.segments[..4], ansi31.segments[..4]);
    assert_eq!(ansi37.segments.len(), 4 + 22, "11 + 11 crossing lines");
    assert_eq!(&ansi37.segments[4..15], single);
    for &((x1, y1), (x2, y2)) in &ansi37.segments[15..] {
        assert!(
            (y2 + x2 - (y1 + x1)).abs() < EPS,
            "ANSI37 crossing family slope -1"
        );
    }
}
