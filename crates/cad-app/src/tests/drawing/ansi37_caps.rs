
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
fn ansi32_caps_forty_candidate_lines_and_keeps_every_dash_segment() {
    let (app, _, outcome) = make_section(Some(0.0), Some(0.05), None, Some(SectionPattern::Ansi32));
    let step = 12.5_f64 / std::f64::consts::SQRT_2 * 0.05;
    let family_step = 3.0 * step;
    let phase = std::f64::consts::SQRT_2 * step;
    let period = 1.5 * step;
    let hatch = hatch_segments(&app);
    // 40 candidate lines share the cap; every candidate line is split into
    // 151 dashes (dash=step, gap=step/2, all full inside [0, 100]).
    assert_eq!(
        hatch.len(),
        40 * 151,
        "40 candidate lines with 151 dashes each"
    );
    let mut groups: Vec<(f64, Vec<((f64, f64), (f64, f64))>)> = Vec::new();
    for segment in hatch {
        let ((_, y1), (_, y2)) = segment;
        assert_close(y1, y2, "horizontal dash");
        if groups
            .last()
            .is_some_and(|(group_y, _)| (y1 - *group_y).abs() < 1e-9)
        {
            groups.last_mut().unwrap().1.push(segment);
        } else {
            groups.push((y1, vec![segment]));
        }
    }
    assert_eq!(
        groups.len(),
        crate::app_drawing_section_hatch::HATCH_CAP,
        "exactly 40 candidate lines are emitted"
    );
    // Family 1 (angle 0) fills 31 horizontal lines at y = k * 3 * step;
    // family 2 is parallel, shifted by sqrt(2) * step along the normal, and
    // only its first 9 lines fit before the cap.
    let family1 = 31;
    for (index, (group_y, dashes)) in groups.iter().enumerate() {
        let expected_y = if index < family1 {
            index as f64 * family_step
        } else {
            phase + (index - family1) as f64 * family_step
        };
        assert_close(*group_y, expected_y, &format!("candidate line {index} y"));
        assert_eq!(dashes.len(), 151, "line {index} dash count");
        for (j, &((x1, y1), (x2, y2))) in dashes.iter().enumerate() {
            assert_close(y1, *group_y, "dash y1");
            assert_close(y2, *group_y, "dash y2");
            assert_close(
                x1,
                j as f64 * period,
                &format!("line {index} dash {j} start"),
            );
            assert_close(
                x2,
                j as f64 * period + step,
                &format!("line {index} dash {j} end"),
            );
        }
    }
    assert_eq!(outcome.diagnostics.len(), 2);
    assert_eq!(outcome.diagnostics[0].code, "drawing.section_created");
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("(6045 rows, hatch 0 deg, scale 0.05)"),
        "{}",
        outcome.diagnostics[0].message
    );
    assert_eq!(
        outcome.diagnostics[1].code,
        "drawing.section_hatch_truncated"
    );
    assert_eq!(
        outcome.diagnostics[1].message,
        "SECTIONVIEW: the hatch was capped at 40 lines (angle 0 deg, scale 0.05); \
         increase SCALE to draw fewer, longer-spaced lines"
    );
    // The next family-2 candidate still lies inside the rectangle.
    let next = phase + 9.0 * family_step;
    assert!(next > 0.0 && next < 40.0, "next family-2 y={next}");
    assert_eq!(section_rows(&app).len(), 4 + 40 * 151);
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
            SectionPattern::Ansi32 => assert_eq!(hatch_count, 28, "ANSI32 default dashes"),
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
