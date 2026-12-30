
#[test]
fn a_partial_border_still_identifies_the_a3_format() {
    let a3 = border(SheetFormat::A3);
    for missing in 0..4 {
        let (mut app, mut session) = sheet_app(rectangle(10));
        make_with_format(&mut app, &mut session, SheetFormat::A3);
        let layout = active_layout(&session);
        delete_lines(&mut app, layout, &[a3[missing]]);
        assert_eq!(
            crate::current_sheet_format(drawing(&app), layout),
            Some(SheetFormat::A3),
            "A3 missing border {missing}"
        );
        assert_eq!(
            sheet_size(drawing(&app), layout),
            (420.0, 297.0),
            "A3 missing border {missing}"
        );
        let kept: Vec<Seg> = a3
            .iter()
            .enumerate()
            .filter(|(index, _)| *index != missing)
            .map(|(_, seg)| *seg)
            .collect();
        all_present(&app, layout, &kept);
        none_present(&app, layout, &[a3[missing]]);
    }
    for first in 0..4 {
        for second in (first + 1)..4 {
            let (mut app, mut session) = sheet_app(rectangle(10));
            make_with_format(&mut app, &mut session, SheetFormat::A3);
            let layout = active_layout(&session);
            delete_lines(&mut app, layout, &[a3[first], a3[second]]);
            assert_eq!(
                crate::current_sheet_format(drawing(&app), layout),
                Some(SheetFormat::A3),
                "A3 missing borders {first} and {second}"
            );
            assert_eq!(
                sheet_size(drawing(&app), layout),
                (420.0, 297.0),
                "A3 missing borders {first} and {second}"
            );
        }
    }
    for kept in 0..4 {
        let (mut app, mut session) = sheet_app(rectangle(10));
        make_with_format(&mut app, &mut session, SheetFormat::A3);
        let layout = active_layout(&session);
        let removed: Vec<Seg> = (0..4)
            .filter(|index| *index != kept)
            .map(|index| a3[index])
            .collect();
        delete_lines(&mut app, layout, &removed);
        assert_eq!(
            crate::current_sheet_format(drawing(&app), layout),
            Some(SheetFormat::A3),
            "A3 with only border {kept}"
        );
        assert!(has_segment(&app, layout, a3[kept]));
        none_present(&app, layout, &removed);
    }
    // Two A3 border edges beat one A4 border edge: the unique maximum wins.
    let (app, _) = layout_app(&[
        border(SheetFormat::A3)[0],
        border(SheetFormat::A3)[2],
        border(SheetFormat::A4)[3],
    ]);
    assert_eq!(
        crate::current_sheet_format(drawing(&app), LayoutId(1)),
        Some(SheetFormat::A3),
        "two A3 border edges beat one A4 border edge"
    );
}

#[test]
fn every_single_template_border_edge_identifies_its_format_in_either_direction() {
    for format in SheetFormat::ALL {
        for edge in border(format) {
            let (app, _) = layout_app(&[(edge.1, edge.0)]);
            assert_eq!(
                crate::current_sheet_format(drawing(&app), LayoutId(1)),
                Some(format),
                "reversed edge {edge:?} is only a {} border",
                format.token()
            );
        }
    }
}

#[test]
fn sheetformat_migrates_a_sheet_whose_border_is_incomplete() {
    let (mut app, mut session) = sheet_app(rectangle(10));
    make_with_format(&mut app, &mut session, SheetFormat::A3);
    let layout = active_layout(&session);
    set_title(&mut app, &mut session, "PARTIAL");
    set_scale(&mut app, &mut session, "SCALE 2:1");
    execute(
        &mut app,
        &mut session,
        CommandId::DrawView,
        CommandPayload::DrawingView(crate::DrawingViewInput {
            direction: "FRONT".into(),
            scale: 1.0,
            rotate: None,
            hidden: false,
        }),
    )
    .expect("DRAWVIEW FRONT");
    let custom: Seg = ((60.0, 120.0), (100.0, 140.0));
    add_paper_line(&mut app, layout, custom);
    let view_layer = drawing(&app)
        .layers()
        .find(|layer| layer.name == "VIEW_FRONT")
        .expect("VIEW_FRONT layer")
        .id;
    let view_lines_before = front_view_lines(&app, view_layer);
    assert!(!view_lines_before.is_empty());
    let viewports_before = viewport_clips(&app, layout);
    assert_eq!(viewports_before.len(), 2, "MAKEDRAWING + DRAWVIEW FRONT");
    let a3_border = border(SheetFormat::A3);
    delete_lines(&mut app, layout, &[a3_border[0], a3_border[2]]);
    assert_eq!(
        crate::current_sheet_format(drawing(&app), layout),
        Some(SheetFormat::A3),
        "A3 with its bottom and top borders missing"
    );
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);

    let outcome = sheetformat(&mut app, &mut session, SheetFormat::A2).expect("SHEETFORMAT A2");
    assert_eq!(
        revision(&app),
        Revision(before_revision.0 + 1),
        "one revision"
    );
    assert_eq!(undo_depth(&app), before_undo + 1, "one undo step");
    assert_eq!(
        outcome.objects.len(),
        22,
        "14 target template lines plus the 8 title texts"
    );
    assert!(outcome.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "drawing.sheet_format"
            && diagnostic.message.contains("A3 -> A2")
            && diagnostic
                .message
                .contains("14 border, view-frame and title-block lines replaced")
    }));

    let a2 = template(SheetFormat::A2);
    let a3 = template(SheetFormat::A3);
    none_present(&app, layout, &a3);
    all_present(&app, layout, &a2);
    assert_eq!(
        paper_lines(&app, layout).len(),
        15,
        "14 target template lines plus the custom layer-0 paper line"
    );
    for (index, (seg, expected_order)) in a2.iter().zip(0i64..14).enumerate() {
        let entity = line_entity_at(&app, layout, *seg);
        assert_eq!(entity.layer, LayerId(0), "line {index}");
        assert_eq!(entity.space, SpaceId::Paper(layout), "line {index}");
        assert_eq!(entity.object.type_key, "AcDbLine", "line {index}");
        assert_eq!(entity.draw_order, expected_order, "line {index}");
    }
    assert!(has_segment(&app, layout, custom), "non-template line kept");
    assert_eq!(
        front_view_lines(&app, view_layer),
        view_lines_before,
        "projected view lines keep their coordinates"
    );
    assert_eq!(
        viewport_clips(&app, layout),
        viewports_before,
        "viewports keep their coordinates"
    );
    let fields = crate::drawing_title_fields(drawing(&app), layout);
    assert_eq!(
        fields
            .iter()
            .map(|field| (field.field.as_str(), field.value.as_str()))
            .collect::<Vec<_>>(),
        vec![
            ("title", "PARTIAL"),
            ("sheet", "SHEET 1/1"),
            ("scale", "SCALE 2:1"),
            ("project", "PROJECT"),
            ("author", "AUTHOR"),
            ("project_number", "PROJECT NO."),
            ("client", "CLIENT"),
            ("issue_date", "ISSUE DATE")
        ]
    );
    assert_eq!(
        text_at(&app, layout, 467.0, 33.0).as_deref(),
        Some("PARTIAL")
    );
    assert_eq!(
        text_at(&app, layout, 530.0, 33.0).as_deref(),
        Some("SHEET 1/1")
    );
    assert_eq!(
        text_at(&app, layout, 467.0, 15.0).as_deref(),
        Some("SCALE 2:1")
    );
    assert_eq!(text_at(&app, layout, 530.0, 15.0).as_deref(), Some("PROJECT"));
    assert_eq!(text_at(&app, layout, 530.0, 24.0).as_deref(), Some("AUTHOR"));
    assert_eq!(
        text_at(&app, layout, 467.0, 42.0).as_deref(),
        Some("PROJECT NO.")
    );
    assert_eq!(text_at(&app, layout, 467.0, 24.0).as_deref(), Some("CLIENT"));
    assert_eq!(
        text_at(&app, layout, 530.0, 42.0).as_deref(),
        Some("ISSUE DATE")
    );
    assert_eq!(text_at(&app, layout, 293.0, 33.0), None);
    assert_eq!(text_at(&app, layout, 356.0, 33.0), None);
    assert_eq!(text_at(&app, layout, 293.0, 15.0), None);
    assert_eq!(text_at(&app, layout, 356.0, 15.0), None);
    assert_eq!(text_at(&app, layout, 356.0, 24.0), None);
    assert_eq!(sheet_size(drawing(&app), layout), (594.0, 420.0));
    assert_eq!(
        crate::current_sheet_format(drawing(&app), layout),
        Some(SheetFormat::A2)
    );

    // One undo restores the old partial A3 frame (still missing its two
    // borders), the custom line, the views/viewports and the title positions.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(
        revision(&app),
        Revision(before_revision.0 + 2),
        "SHEETFORMAT and its undo each advance the revision"
    );
    let kept_a3: Vec<Seg> = a3
        .iter()
        .copied()
        .filter(|seg| *seg != a3_border[0] && *seg != a3_border[2])
        .collect();
    all_present(&app, layout, &kept_a3);
    none_present(&app, layout, &[a3_border[0], a3_border[2]]);
    none_present(&app, layout, &a2);
    assert_eq!(
        paper_lines(&app, layout).len(),
        13,
        "12 restored template lines plus the custom line"
    );
    assert!(has_segment(&app, layout, custom));
    assert_eq!(sheet_size(drawing(&app), layout), (420.0, 297.0));
    assert_eq!(
        crate::current_sheet_format(drawing(&app), layout),
        Some(SheetFormat::A3)
    );
    assert_eq!(
        text_at(&app, layout, 293.0, 33.0).as_deref(),
        Some("PARTIAL")
    );
    assert_eq!(
        text_at(&app, layout, 356.0, 33.0).as_deref(),
        Some("SHEET 1/1")
    );
    assert_eq!(
        text_at(&app, layout, 293.0, 15.0).as_deref(),
        Some("SCALE 2:1")
    );
    assert_eq!(
        text_at(&app, layout, 356.0, 15.0).as_deref(),
        Some("PROJECT")
    );
    assert_eq!(
        text_at(&app, layout, 356.0, 24.0).as_deref(),
        Some("AUTHOR")
    );
    assert_eq!(text_at(&app, layout, 467.0, 33.0), None);
    assert_eq!(text_at(&app, layout, 530.0, 33.0), None);
    assert_eq!(text_at(&app, layout, 467.0, 15.0), None);
    assert_eq!(front_view_lines(&app, view_layer), view_lines_before);
    assert_eq!(viewport_clips(&app, layout), viewports_before);
}

#[test]
fn sheetformat_same_format_repairs_a_partial_frame_and_another_run_is_unchanged() {
    let (mut app, mut session) = sheet_app(rectangle(10));
    make_with_format(&mut app, &mut session, SheetFormat::A3);
    let layout = active_layout(&session);
    let missing = border(SheetFormat::A3)[0];
    delete_lines(&mut app, layout, &[missing]);
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    let before_entities = drawing(&app).entity_count();
    assert_eq!(paper_lines(&app, layout).len(), 13);

    let outcome = sheetformat(&mut app, &mut session, SheetFormat::A3).expect("repair A3");
    assert!(
        outcome.changes.is_some(),
        "the partial same-format sheet is cleaned and completed"
    );
    assert_eq!(
        outcome.objects.len(),
        14,
        "14 target lines; the eight default title texts already sit at the A3 anchors"
    );
    assert_eq!(
        revision(&app),
        Revision(before_revision.0 + 1),
        "one revision"
    );
    assert_eq!(undo_depth(&app), before_undo + 1, "one undo step");
    assert!(outcome.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "drawing.sheet_format"
            && diagnostic.message.contains("A3 -> A3")
            && diagnostic
                .message
                .contains("14 border, view-frame and title-block lines replaced")
            && diagnostic.message.contains("0 title text rows moved")
    }));
    assert!(
        has_segment(&app, layout, missing),
        "the missing border line is restored"
    );
    all_present(&app, layout, &template(SheetFormat::A3));
    assert_eq!(paper_lines(&app, layout).len(), 14);
    assert_eq!(drawing(&app).entity_count(), before_entities + 1);
    assert_eq!(
        crate::current_sheet_format(drawing(&app), layout),
        Some(SheetFormat::A3)
    );

    // Once repaired the sheet is clean: another same-format command is a
    // zero-write no-op.
    let clean_revision = revision(&app);
    let clean_undo = undo_depth(&app);
    let clean_outcome = sheetformat(&mut app, &mut session, SheetFormat::A3).expect("unchanged A3");
    assert!(clean_outcome.changes.is_none());
    assert!(clean_outcome.objects.is_empty());
    assert_eq!(revision(&app), clean_revision);
    assert_eq!(undo_depth(&app), clean_undo);
    assert!(clean_outcome.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "drawing.sheet_format_unchanged"
            && diagnostic.message.contains("already A3")
    }));

    // One undo restores the partial frame and its original entity count.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(undo_depth(&app), before_undo);
    assert!(
        !has_segment(&app, layout, missing),
        "undo restores the partial frame"
    );
    assert_eq!(paper_lines(&app, layout).len(), 13);
    assert_eq!(drawing(&app).entity_count(), before_entities);
}

#[test]
fn sheetformat_refuses_a_sheet_with_only_non_border_lines() {
    let (mut app, mut session) = sheet_app(rectangle(10));
    make_with_format(&mut app, &mut session, SheetFormat::A3);
    let layout = active_layout(&session);
    let custom: Seg = ((60.0, 120.0), (100.0, 140.0));
    add_paper_line(&mut app, layout, custom);
    delete_lines(&mut app, layout, &border(SheetFormat::A3));
    assert_eq!(
        crate::current_sheet_format(drawing(&app), layout),
        None,
        "no border template line remains"
    );
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    let before_entities = drawing(&app).entity_count();

    let error = sheetformat(&mut app, &mut session, SheetFormat::A2).expect_err("no border line");
    let text = format!("{error}");
    assert!(text.contains("drawing.sheet_frame_missing"), "{text}");
    assert_eq!(revision(&app), before_revision, "zero writes");
    assert_eq!(undo_depth(&app), before_undo);
    assert_eq!(drawing(&app).entity_count(), before_entities);
    assert_eq!(
        paper_lines(&app, layout).len(),
        11,
        "10 remaining template lines plus the custom line"
    );
    assert!(has_segment(&app, layout, custom));
    let non_border: Vec<Seg> = template(SheetFormat::A3)[4..14].to_vec();
    all_present(&app, layout, &non_border);
}

#[test]
fn ambiguous_residual_borders_are_not_recognized_and_sheetformat_refuses() {
    // A3 top border plus A4 bottom border: one matched border segment each.
    let (mut app, mut session) =
        layout_app(&[border(SheetFormat::A3)[2], border(SheetFormat::A4)[0]]);
    assert_eq!(
        crate::current_sheet_format(drawing(&app), LayoutId(1)),
        None,
        "one A3 edge plus one A4 edge ties"
    );
    let before_revision = revision(&app);
    let before_entities = drawing(&app).entity_count();
    let error = sheetformat(&mut app, &mut session, SheetFormat::A2).expect_err("ambiguous");
    let text = format!("{error}");
    assert!(text.contains("drawing.sheet_frame_missing"), "{text}");
    assert_eq!(revision(&app), before_revision);
    assert_eq!(undo_depth(&app), 0);
    assert_eq!(drawing(&app).entity_count(), before_entities);
    assert_eq!(paper_lines(&app, LayoutId(1)).len(), 2);

    // Two border edges of A3 and two of A4 tie as well; A4 view-frame and
    // title-block lines present in the layout never break the tie.
    let a4 = template(SheetFormat::A4);
    let mut segments = vec![
        border(SheetFormat::A3)[0],
        border(SheetFormat::A3)[2],
        border(SheetFormat::A4)[1],
        border(SheetFormat::A4)[3],
    ];
    segments.extend_from_slice(&a4[4..14]);
    let (app, _) = layout_app(&segments);
    assert_eq!(
        crate::current_sheet_format(drawing(&app), LayoutId(1)),
        None,
        "two A3 edges plus two A4 edges tie even with A4 non-border lines"
    );
}

#[test]
fn multiple_complete_frames_report_the_first_format_in_all_order() {
    let mut segments: Vec<Seg> = border(SheetFormat::A3).to_vec();
    segments.extend(border(SheetFormat::A4));
    let (app, _) = layout_app(&segments);
    assert_eq!(
        crate::current_sheet_format(drawing(&app), LayoutId(1)),
        Some(SheetFormat::A4),
        "A4 is first in SheetFormat::ALL even when the A3 frame was drawn first"
    );

    let mut segments: Vec<Seg> = border(SheetFormat::A2).to_vec();
    segments.extend(border(SheetFormat::A3));
    let (app, _) = layout_app(&segments);
    assert_eq!(
        crate::current_sheet_format(drawing(&app), LayoutId(1)),
        Some(SheetFormat::A3),
        "A3 is first in SheetFormat::ALL when A4 is absent"
    );

    let mut segments: Vec<Seg> = border(SheetFormat::A3).to_vec();
    segments.extend(border(SheetFormat::A4));
    let (mut app, mut session) = layout_app(&segments);
    let outcome = sheetformat(&mut app, &mut session, SheetFormat::A4).expect("repair A4");
    // Recognised as A4 (first complete frame in ALL order) but not clean: only
    // the two borders are drawn and the A3 border is residue, so the migration
    // replaces them with the complete A4 template.
    assert!(outcome.changes.is_some(), "one validated transaction");
    assert_eq!(
        outcome.objects.len(),
        14,
        "the complete A4 template lines; the fixture has no title texts"
    );
    assert!(outcome.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "drawing.sheet_format"
            && diagnostic.message.contains("A4 -> A4")
            && diagnostic.message.contains("0 title text rows moved")
    }));
    assert_eq!(paper_lines(&app, LayoutId(1)).len(), 14);
    all_present(&app, LayoutId(1), &template(SheetFormat::A4));
    none_present(&app, LayoutId(1), &border(SheetFormat::A3));
}

#[test]
fn partial_border_recognition_agrees_with_the_derived_sheet_width() {
    let (mut app, mut session) = sheet_app(rectangle(10));
    make_with_format(&mut app, &mut session, SheetFormat::A3);
    let layout = active_layout(&session);
    delete_lines(&mut app, layout, &[border(SheetFormat::A3)[0]]);
    assert_eq!(
        crate::current_sheet_format(drawing(&app), layout),
        Some(SheetFormat::A3)
    );
    assert_eq!(sheet_size(drawing(&app), layout), (420.0, 297.0));
    assert_eq!(
        crate::drawing_title::sheet_width(drawing(&app), layout),
        420.0,
        "the r156 sheet_size drives the title anchor width"
    );
    let fields = crate::drawing_title_fields(drawing(&app), layout);
    assert_eq!(
        fields
            .iter()
            .map(|field| field.field.as_str())
            .collect::<Vec<_>>(),
        vec![
            "title",
            "sheet",
            "scale",
            "project",
            "author",
            "project_number",
            "client",
            "issue_date"
        ]
    );
}
