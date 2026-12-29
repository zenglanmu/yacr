
#[test]
fn revision_table_writes_rows_replaces_its_own_band_and_undo_keeps_the_rows() {
    let mut controller = controller_with_model_line();
    run(
        &mut controller,
        CommandId::MakeDrawing,
        CommandPayload::None,
    );
    add(&mut controller, "Initial release");
    add(&mut controller, "Tightened tolerance");

    let table = |x: f64, y: f64| {
        CommandPayload::PaperTable(cad_app::PaperTablePayload::RevisionTable(
            cad_app::PaperTableInput { x, y },
        ))
    };
    run(&mut controller, CommandId::RevisionTable, table(10.0, 10.0));
    let first = revision_texts(&controller);
    assert_widths(&revision_column_widths(&controller), &[20.0, 120.0]);
    let xs = revision_grid_xs(&controller);
    assert_eq!(xs.len(), 3, "{xs:?}");
    for (index, expected) in [10.0, 30.0, 150.0].iter().enumerate() {
        assert_x(xs[index], *expected);
    }
    assert!(first.iter().any(|text| text == "REV"));
    assert!(first.iter().any(|text| text == "DESCRIPTION"));
    assert!(!first.iter().any(|text| text == "DATE"));
    assert!(!first.iter().any(|text| text == "APPROVED"));
    assert_eq!(
        first
            .iter()
            .filter(|text| text.as_str() == "Initial release")
            .count(),
        1
    );

    // A re-run replaces this command's own band instead of duplicating rows.
    run(&mut controller, CommandId::RevisionTable, table(20.0, 20.0));
    let second = revision_texts(&controller);
    assert_eq!(
        second
            .iter()
            .filter(|text| text.as_str() == "Initial release")
            .count(),
        1
    );
    assert_eq!(
        second
            .iter()
            .filter(|text| text.as_str() == "Tightened tolerance")
            .count(),
        1
    );

    // Undo restores the previous paper geometry only; the revision rows stay.
    let revisions_before = controller.session.revisions.clone();
    run(&mut controller, CommandId::Undo, CommandPayload::None);
    assert_eq!(controller.session.revisions, revisions_before);
}

#[test]
fn revision_table_with_details_writes_four_columns_and_empty_cells() {
    let mut controller = controller_with_model_line();
    run(
        &mut controller,
        CommandId::MakeDrawing,
        CommandPayload::None,
    );
    add_with(&mut controller, "Initial release", Some("2026-01-15"), None);
    add_with(
        &mut controller,
        "Tightened tolerance",
        None,
        Some("A.Reviewer"),
    );
    let table = |x: f64, y: f64| {
        CommandPayload::PaperTable(cad_app::PaperTablePayload::RevisionTable(
            cad_app::PaperTableInput { x, y },
        ))
    };
    run(&mut controller, CommandId::RevisionTable, table(10.0, 10.0));
    let texts = revision_texts(&controller);
    for header in ["REV", "DESCRIPTION", "DATE", "APPROVED"] {
        assert!(
            texts.iter().any(|text| text == header),
            "missing header {header}: {texts:?}"
        );
    }
    assert!(texts.iter().any(|text| text == "2026-01-15"));
    assert!(texts.iter().any(|text| text == "A.Reviewer"));
    assert_eq!(
        texts.iter().filter(|text| text.is_empty()).count(),
        2,
        "each row with a missing detail writes one empty TEXT cell"
    );

    // A re-run replaces only the revision band: four columns stay, rows stay
    // single and the empty cells are not duplicated.
    run(&mut controller, CommandId::RevisionTable, table(20.0, 20.0));
    let again = revision_texts(&controller);
    assert_eq!(
        again
            .iter()
            .filter(|text| text.as_str() == "2026-01-15")
            .count(),
        1
    );
    assert_eq!(
        again.iter().filter(|text| text.as_str() == "DATE").count(),
        1
    );
    assert_eq!(again.iter().filter(|text| text.is_empty()).count(), 2);

    // Undo restores the previous paper geometry only; the stored rows stay.
    let revisions_before = controller.session.revisions.clone();
    run(&mut controller, CommandId::Undo, CommandPayload::None);
    assert_eq!(controller.session.revisions, revisions_before);
    let undone = revision_texts(&controller);
    assert_eq!(
        undone
            .iter()
            .filter(|text| text.as_str() == "2026-01-15")
            .count(),
        1,
        "undo restores the first four-column table"
    );
}

#[test]
fn revision_table_refuses_an_empty_revision_set() {
    let mut controller = controller_with_model_line();
    run(
        &mut controller,
        CommandId::MakeDrawing,
        CommandPayload::None,
    );
    let document = controller.document_id;
    let viewport = controller.viewport_id;
    let error = controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: CommandId::RevisionTable,
                document,
                viewport,
                payload: CommandPayload::PaperTable(cad_app::PaperTablePayload::RevisionTable(
                    cad_app::PaperTableInput { x: 10.0, y: 10.0 },
                )),
            },
        )
        .expect_err("empty revision set");
    assert!(
        format!("{error}").contains("drawing.revisions_empty"),
        "{error}"
    );
}

#[test]
fn revision_table_short_details_keep_the_fixed_column_widths() {
    let mut controller = controller_with_model_line();
    run(
        &mut controller,
        CommandId::MakeDrawing,
        CommandPayload::None,
    );
    add_with(
        &mut controller,
        "Initial release",
        Some("2026-12-26"),
        Some("A.Reviewer"),
    );
    run(
        &mut controller,
        CommandId::RevisionTable,
        CommandPayload::PaperTable(cad_app::PaperTablePayload::RevisionTable(
            cad_app::PaperTableInput { x: 10.0, y: 10.0 },
        )),
    );
    assert_widths(
        &revision_column_widths(&controller),
        &[20.0, 120.0, 24.0, 24.0],
    );
    let xs = revision_grid_xs(&controller);
    assert_eq!(xs.len(), 5, "{xs:?}");
    for (index, expected) in [10.0, 30.0, 150.0, 174.0, 198.0].iter().enumerate() {
        assert_x(xs[index], *expected);
    }
    let positions = revision_text_positions(&controller);
    let date_header = positions
        .iter()
        .find(|(text, _)| text == "DATE")
        .expect("DATE header");
    let approved_header = positions
        .iter()
        .find(|(text, _)| text == "APPROVED")
        .expect("APPROVED header");
    let date_cell = positions
        .iter()
        .find(|(text, _)| text == "2026-12-26")
        .expect("date cell");
    let approved_cell = positions
        .iter()
        .find(|(text, _)| text == "A.Reviewer")
        .expect("approved cell");
    assert_x(date_header.1.x, xs[2] + 1.2);
    assert_x(approved_header.1.x, xs[3] + 1.2);
    assert_x(date_cell.1.x, xs[2] + 1.2);
    assert_x(approved_cell.1.x, xs[3] + 1.2);
}

#[test]
fn revision_table_a_long_date_widens_only_the_date_column() {
    let mut controller = controller_with_model_line();
    run(
        &mut controller,
        CommandId::MakeDrawing,
        CommandPayload::None,
    );
    let long_date = "202612262026122620261226";
    assert_eq!(long_date.len(), 24);
    add_with(
        &mut controller,
        "Initial release",
        Some(long_date),
        Some("A.Reviewer"),
    );
    run(
        &mut controller,
        CommandId::RevisionTable,
        CommandPayload::PaperTable(cad_app::PaperTablePayload::RevisionTable(
            cad_app::PaperTableInput { x: 10.0, y: 10.0 },
        )),
    );
    let date_width = 24.0_f64 * 3.5 * 0.6 + 2.0;
    assert_x(date_width, 52.4);
    assert_widths(
        &revision_column_widths(&controller),
        &[20.0, 120.0, date_width, 24.0],
    );
    let xs = revision_grid_xs(&controller);
    assert_x(xs[3], 10.0 + 20.0 + 120.0 + date_width);
    assert_x(xs[4], xs[3] + 24.0);
    let positions = revision_text_positions(&controller);
    let date_header = positions
        .iter()
        .find(|(text, _)| text == "DATE")
        .expect("DATE header");
    let approved_header = positions
        .iter()
        .find(|(text, _)| text == "APPROVED")
        .expect("APPROVED header");
    let date_cell = positions
        .iter()
        .find(|(text, _)| text == long_date)
        .expect("date cell");
    let approved_cell = positions
        .iter()
        .find(|(text, _)| text == "A.Reviewer")
        .expect("approved cell");
    assert_x(date_header.1.x, xs[2] + 1.2);
    assert_x(approved_header.1.x, xs[3] + 1.2);
    assert_x(date_cell.1.x, xs[2] + 1.2);
    assert_x(approved_cell.1.x, xs[3] + 1.2);
}

#[test]
fn revision_table_a_long_approver_widens_only_the_approved_column() {
    let mut controller = controller_with_model_line();
    run(
        &mut controller,
        CommandId::MakeDrawing,
        CommandPayload::None,
    );
    let long_approved = "ReviewerReviewerReviewer";
    assert_eq!(long_approved.len(), 24);
    add_with(
        &mut controller,
        "Initial release",
        Some("2026-12-26"),
        Some(long_approved),
    );
    run(
        &mut controller,
        CommandId::RevisionTable,
        CommandPayload::PaperTable(cad_app::PaperTablePayload::RevisionTable(
            cad_app::PaperTableInput { x: 10.0, y: 10.0 },
        )),
    );
    let approved_width = 24.0_f64 * 3.5 * 0.6 + 2.0;
    assert_x(approved_width, 52.4);
    assert_widths(
        &revision_column_widths(&controller),
        &[20.0, 120.0, 24.0, approved_width],
    );
    let xs = revision_grid_xs(&controller);
    assert_x(xs[3], 10.0 + 20.0 + 120.0 + 24.0);
    assert_x(xs[4], xs[3] + approved_width);
    let positions = revision_text_positions(&controller);
    let date_cell = positions
        .iter()
        .find(|(text, _)| text == "2026-12-26")
        .expect("date cell");
    let approved_header = positions
        .iter()
        .find(|(text, _)| text == "APPROVED")
        .expect("APPROVED header");
    let approved_cell = positions
        .iter()
        .find(|(text, _)| text == long_approved)
        .expect("approved cell");
    assert_x(date_cell.1.x, xs[2] + 1.2);
    assert_x(approved_header.1.x, xs[3] + 1.2);
    assert_x(approved_cell.1.x, xs[3] + 1.2);
}

#[test]
fn revision_table_long_date_and_approver_widen_both_columns_and_rerun_and_undo_keep_them() {
    let mut controller = controller_with_model_line();
    run(
        &mut controller,
        CommandId::MakeDrawing,
        CommandPayload::None,
    );
    let long_date = "202612262026122620261226";
    let long_approved = "ReviewerReviewerReviewer";
    add_with(
        &mut controller,
        "Initial release",
        Some(long_date),
        Some(long_approved),
    );
    let table = |x: f64, y: f64| {
        CommandPayload::PaperTable(cad_app::PaperTablePayload::RevisionTable(
            cad_app::PaperTableInput { x, y },
        ))
    };
    run(&mut controller, CommandId::RevisionTable, table(10.0, 10.0));
    let detail_width = 24.0_f64 * 3.5 * 0.6 + 2.0;
    assert_widths(
        &revision_column_widths(&controller),
        &[20.0, 120.0, detail_width, detail_width],
    );
    let xs = revision_grid_xs(&controller);
    assert_x(xs[4], 10.0 + 20.0 + 120.0 + detail_width + detail_width);

    run(&mut controller, CommandId::RevisionTable, table(20.0, 20.0));
    assert_widths(
        &revision_column_widths(&controller),
        &[20.0, 120.0, detail_width, detail_width],
    );
    let texts = revision_texts(&controller);
    assert_eq!(texts.iter().filter(|text| *text == "DATE").count(), 1);
    assert_eq!(
        texts.iter().filter(|text| *text == long_date).count(),
        1,
        "a re-run replaces the adaptive table instead of duplicating it"
    );
    assert_eq!(
        texts.iter().filter(|text| *text == long_approved).count(),
        1
    );

    run(&mut controller, CommandId::Undo, CommandPayload::None);
    let restored_xs = revision_grid_xs(&controller);
    assert_x(restored_xs[0], 10.0);
    assert_widths(
        &revision_column_widths(&controller),
        &[20.0, 120.0, detail_width, detail_width],
    );
}

#[test]
fn revision_table_clamps_long_detail_columns_at_64_mm() {
    let table = |x: f64, y: f64| {
        CommandPayload::PaperTable(cad_app::PaperTablePayload::RevisionTable(
            cad_app::PaperTableInput { x, y },
        ))
    };

    let mut below_cap = controller_with_model_line();
    run(&mut below_cap, CommandId::MakeDrawing, CommandPayload::None);
    let date_29 = "2".repeat(29);
    add_with(
        &mut below_cap,
        "Initial release",
        Some(&date_29),
        Some("A.Reviewer"),
    );
    run(&mut below_cap, CommandId::RevisionTable, table(10.0, 10.0));
    assert_widths(
        &revision_column_widths(&below_cap),
        &[20.0, 120.0, 29.0 * 3.5 * 0.6 + 2.0, 24.0],
    );

    let mut at_cap = controller_with_model_line();
    run(&mut at_cap, CommandId::MakeDrawing, CommandPayload::None);
    let date_30 = "2".repeat(30);
    add_with(&mut at_cap, "Initial release", Some(&date_30), None);
    run(&mut at_cap, CommandId::RevisionTable, table(10.0, 10.0));
    assert_widths(&revision_column_widths(&at_cap), &[20.0, 120.0, 64.0, 24.0]);

    let mut at_max = controller_with_model_line();
    run(&mut at_max, CommandId::MakeDrawing, CommandPayload::None);
    let date_32 = "2".repeat(32);
    let approved_32 = "R".repeat(32);
    add_with(
        &mut at_max,
        "Initial release",
        Some(&date_32),
        Some(&approved_32),
    );
    run(&mut at_max, CommandId::RevisionTable, table(10.0, 10.0));
    assert_widths(&revision_column_widths(&at_max), &[20.0, 120.0, 64.0, 64.0]);
    let xs = revision_grid_xs(&at_max);
    assert_x(xs[4], 10.0 + 20.0 + 120.0 + 64.0 + 64.0);
    let texts = revision_texts(&at_max);
    assert!(
        texts.iter().any(|text| text == &date_32),
        "an over-cap detail is clamped in width, never truncated in the cell text"
    );
    assert!(texts.iter().any(|text| text == &approved_32));
}
