
#[test]
fn sheetformat_refuses_a_sheet_without_a_standard_border_line() {
    // Title-block and view-region template lines only: none of the twenty
    // standard border segments is drawn, so no format is recognised and the
    // command refuses before writing.
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_layout(Layout {
        id: LayoutId(1),
        name: "Manual".into(),
        viewports: Vec::new(),
    })
    .unwrap();
    for (index, (a, c)) in [
        // A4 view-region frame bottom and title-block outer bottom lines.
        ((30.0, 60.0), (277.0, 60.0)),
        ((167.0, 10.0), (287.0, 10.0)),
    ]
    .into_iter()
    .enumerate()
    {
        let id = EntityId(index as u128 + 1);
        b.insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(id.0),
                type_key: "AcDbLine".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id,
            layer: LayerId(0),
            space: SpaceId::Paper(LayoutId(1)),
            geometry: SemanticGeometry::Line {
                start: p3(a.0, a.1, 0.0),
                end: p3(c.0, c.1, 0.0),
            },
            draw_order: index as i64,
        })
        .unwrap();
    }
    let (mut app, mut session, _) = app_from_builder(b);
    session.active_space = SpaceId::Paper(LayoutId(1));
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    assert_eq!(
        crate::current_sheet_format(drawing(&app), LayoutId(1)),
        None,
        "non-border template lines do not identify a format"
    );

    let error =
        sheetformat(&mut app, &mut session, crate::SheetFormat::A3).expect_err("no standard frame");
    let text = format!("{error}");
    assert!(text.contains("drawing.sheet_frame_missing"), "{text}");
    assert!(text.contains("no standard frame"), "{text}");
    assert_eq!(revision(&app), before_revision);
    assert_eq!(undo_depth(&app), before_undo);
    assert_eq!(segments(&app, LayoutId(1)).len(), 2, "nothing was written");
}

#[test]
fn sheetformat_requires_an_active_paper_sheet() {
    let (mut app, mut session) = sheet_app(rectangle(10));
    make(&mut app, &mut session);
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    session.active_space = SpaceId::Model;
    let error =
        sheetformat(&mut app, &mut session, crate::SheetFormat::A3).expect_err("no active sheet");
    let text = format!("{error}");
    assert!(text.contains("drawing.no_sheet"), "{text}");
    assert_eq!(revision(&app), before_revision);
    assert_eq!(undo_depth(&app), before_undo);
}

#[test]
fn sheetformat_refuses_a_locked_layer_zero_without_writing() {
    let (mut app, mut session) = sheet_app(rectangle(10));
    make(&mut app, &mut session);
    let layout = active_layout(&session);
    lock_layer_zero(&mut app);
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    let before_entities = drawing(&app).entity_count();

    let error =
        sheetformat(&mut app, &mut session, crate::SheetFormat::A3).expect_err("locked layer 0");
    let text = format!("{error}");
    assert!(text.contains("layer.locked"), "{text}");
    assert_eq!(revision(&app), before_revision, "zero writes");
    assert_eq!(undo_depth(&app), before_undo);
    assert_eq!(drawing(&app).entity_count(), before_entities);
    all_present(&app, layout, &a4_template());
    none_present(&app, layout, &a3_border());
}

#[test]
fn sheetformat_undo_restores_the_a4_frame_lines_and_anchor_positions() {
    let (mut app, mut session) = sheet_app(rectangle(10));
    make(&mut app, &mut session);
    let layout = active_layout(&session);
    set_title(&mut app, &mut session, "My Part");
    let before_revision = revision(&app);
    sheetformat(&mut app, &mut session, crate::SheetFormat::A3).expect("SHEETFORMAT A3");
    assert!(has_segment(&app, layout, a3_border()[0]));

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
    all_present(&app, layout, &a4_border());
    all_present(&app, layout, &a4_view_frame());
    all_present(&app, layout, &a4_title_block());
    assert_eq!(segments(&app, layout).len(), 14);
    none_present(&app, layout, &a3_border());
    none_present(&app, layout, &a3_view_frame());
    assert_eq!(
        text_at(&app, layout, 170.0, 33.0).as_deref(),
        Some("My Part")
    );
    assert_eq!(
        text_at(&app, layout, 233.0, 33.0).as_deref(),
        Some("SHEET 1/1")
    );
    assert!(text_at(&app, layout, 170.0, 15.0)
        .as_deref()
        .is_some_and(|text| text.starts_with("SCALE 1:")));
    assert_eq!(
        crate::app_drawing_sheet::sheet_size(drawing(&app), layout),
        (297.0, 210.0)
    );
}

#[test]
fn drawtitle_after_sheetformat_uses_the_new_format_anchors() {
    let (mut app, mut session) = sheet_app(rectangle(10));
    make(&mut app, &mut session);
    let layout = active_layout(&session);
    sheetformat(&mut app, &mut session, crate::SheetFormat::A3).expect("SHEETFORMAT A3");
    set_title(&mut app, &mut session, "My Part");
    execute(
        &mut app,
        &mut session,
        CommandId::DrawTitle,
        CommandPayload::DrawingTitle(crate::DrawingTitleInput {
            field: "sheet".into(),
            value: "SHEET 2/2".into(),
        }),
    )
    .expect("DRAWTITLE sheet");
    set_scale(&mut app, &mut session, "SCALE 1:5");

    let fields = crate::drawing_title_fields(drawing(&app), layout);
    assert_eq!(
        fields.len(),
        8,
        "all eight fields are found at the A3 anchors"
    );
    assert_eq!(fields[0].value, "My Part");
    assert_eq!(fields[1].value, "SHEET 2/2");
    assert_eq!(fields[2].value, "SCALE 1:5");
    assert_eq!(fields[3].field, "project");
    assert_eq!(fields[3].value, "PROJECT");
    assert_eq!(fields[4].field, "author");
    assert_eq!(fields[4].value, "AUTHOR");
    assert_eq!(fields[5].field, "project_number");
    assert_eq!(fields[5].value, "PROJECT NO.");
    assert_eq!(fields[6].field, "client");
    assert_eq!(fields[6].value, "CLIENT");
    assert_eq!(fields[7].field, "issue_date");
    assert_eq!(fields[7].value, "ISSUE DATE");
    assert_eq!(
        text_at(&app, layout, 293.0, 33.0).as_deref(),
        Some("My Part")
    );
    assert_eq!(
        text_at(&app, layout, 356.0, 33.0).as_deref(),
        Some("SHEET 2/2")
    );
    assert_eq!(
        text_at(&app, layout, 293.0, 15.0).as_deref(),
        Some("SCALE 1:5")
    );
    assert_eq!(text_at(&app, layout, 356.0, 15.0).as_deref(), Some("PROJECT"));
    assert_eq!(text_at(&app, layout, 356.0, 24.0).as_deref(), Some("AUTHOR"));
    assert_eq!(
        text_at(&app, layout, 293.0, 42.0).as_deref(),
        Some("PROJECT NO.")
    );
    assert_eq!(text_at(&app, layout, 293.0, 24.0).as_deref(), Some("CLIENT"));
    assert_eq!(
        text_at(&app, layout, 356.0, 42.0).as_deref(),
        Some("ISSUE DATE")
    );
    assert_eq!(text_at(&app, layout, 170.0, 33.0), None);
}

#[test]
fn sheetformat_a3_to_a4_is_the_reverse_migration() {
    let (mut app, mut session) = sheet_app(rectangle(10));
    make_with_format(&mut app, &mut session, crate::SheetFormat::A3);
    let layout = active_layout(&session);
    assert_eq!(
        crate::app_drawing_sheet::sheet_size(drawing(&app), layout),
        (420.0, 297.0)
    );
    set_title(&mut app, &mut session, "REVERSE");

    sheetformat(&mut app, &mut session, crate::SheetFormat::A4).expect("SHEETFORMAT A4");

    none_present(&app, layout, &a3_border());
    none_present(&app, layout, &a3_view_frame());
    none_present(&app, layout, &a3_title_block());
    all_present(&app, layout, &a4_border());
    all_present(&app, layout, &a4_view_frame());
    all_present(&app, layout, &a4_title_block());
    assert_eq!(
        segments(&app, layout).len(),
        14,
        "all 14 template lines are the A4 template"
    );
    assert_eq!(
        crate::app_drawing_sheet::sheet_size(drawing(&app), layout),
        (297.0, 210.0)
    );
    assert_eq!(
        text_at(&app, layout, 170.0, 33.0).as_deref(),
        Some("REVERSE")
    );
    assert_eq!(
        text_at(&app, layout, 233.0, 33.0).as_deref(),
        Some("SHEET 1/1")
    );
    assert!(text_at(&app, layout, 170.0, 15.0)
        .as_deref()
        .is_some_and(|text| text.starts_with("SCALE 1:")));
    assert_eq!(
        text_at(&app, layout, 233.0, 15.0).as_deref(),
        Some("PROJECT")
    );
    assert_eq!(
        text_at(&app, layout, 233.0, 24.0).as_deref(),
        Some("AUTHOR")
    );
}

#[test]
fn sheetformat_changes_only_the_active_sheet_of_a_multi_sheet_drawing() {
    let (mut app, mut session) = sheet_app(rectangle(10));
    make(&mut app, &mut session);
    execute(
        &mut app,
        &mut session,
        CommandId::NewSheet,
        CommandPayload::None,
    )
    .expect("NEWSHEET");
    let second = active_layout(&session);
    let layouts: Vec<LayoutId> = drawing(&app).layouts().map(|layout| layout.id).collect();
    assert_eq!(layouts.len(), 2);
    let first = layouts[0];
    assert_ne!(first, second);

    sheetformat(&mut app, &mut session, crate::SheetFormat::A3).expect("SHEETFORMAT A3");

    assert_eq!(
        active_layout(&session),
        second,
        "the active sheet stays active"
    );
    all_present(&app, second, &a3_border());
    all_present(&app, second, &a3_view_frame());
    all_present(&app, second, &a3_title_block());
    none_present(&app, second, &a4_border());
    none_present(&app, second, &a4_view_frame());
    all_present(&app, first, &a4_border());
    all_present(&app, first, &a4_view_frame());
    all_present(&app, first, &a4_title_block());
    none_present(&app, first, &a3_border());
    none_present(&app, first, &a3_view_frame());
    assert_eq!(
        crate::app_drawing_sheet::sheet_size(drawing(&app), second),
        (420.0, 297.0)
    );
    assert_eq!(
        crate::app_drawing_sheet::sheet_size(drawing(&app), first),
        (297.0, 210.0)
    );
    assert_eq!(
        text_at(&app, first, 170.0, 33.0).as_deref(),
        Some("YACR DRAWING")
    );
    assert_eq!(
        text_at(&app, second, 293.0, 33.0).as_deref(),
        Some("YACR DRAWING")
    );
    assert_eq!(
        text_at(&app, second, 356.0, 33.0).as_deref(),
        Some("SHEET 2/2")
    );
}

#[test]
fn sheetformat_skips_a_title_text_the_user_moved_off_its_anchor() {
    let (mut app, mut session) = sheet_app(rectangle(10));
    make(&mut app, &mut session);
    let layout = active_layout(&session);
    // Move the Title row away from its A4 anchor, as a user drag would.
    {
        let document = app
            .workspace
            .documents
            .get_mut(&DocumentId(1))
            .expect("document");
        let drawing = Arc::make_mut(&mut document.drawing);
        let title_id = drawing
            .entities()
            .find_map(|entity| match &entity.geometry {
                SemanticGeometry::Text { position, .. }
                    if (position.x - 170.0).abs() <= 1e-9 && (position.y - 33.0).abs() <= 1e-9 =>
                {
                    Some(entity.id)
                }
                _ => None,
            })
            .expect("A4 title row");
        let mut moved = drawing.entity(title_id).expect("title entity").clone();
        if let SemanticGeometry::Text { position, .. } = &mut moved.geometry {
            *position = p3(20.0, 20.0, 0.0);
        }
        let mut staged = drawing
            .begin_drawing_transaction("fixture move", TransactionId(902))
            .expect("fixture transaction");
        staged.update_entity(moved).expect("fixture update");
        staged.commit().expect("fixture commit");
    }

    let outcome = sheetformat(&mut app, &mut session, crate::SheetFormat::A3).expect("SHEETFORMAT");
    assert_eq!(
        outcome.objects.len(),
        21,
        "14 new lines plus the seven title texts still at their anchors"
    );
    assert_eq!(
        text_at(&app, layout, 20.0, 20.0).as_deref(),
        Some("YACR DRAWING"),
        "the user-moved title row is left alone"
    );
    assert_eq!(text_at(&app, layout, 293.0, 33.0), None);
    assert_eq!(
        text_at(&app, layout, 356.0, 33.0).as_deref(),
        Some("SHEET 1/1")
    );
    assert!(text_at(&app, layout, 293.0, 15.0)
        .as_deref()
        .is_some_and(|text| text.starts_with("SCALE 1:")));
    assert_eq!(text_at(&app, layout, 356.0, 15.0).as_deref(), Some("PROJECT"));
    assert_eq!(text_at(&app, layout, 356.0, 24.0).as_deref(), Some("AUTHOR"));
    assert_eq!(
        text_at(&app, layout, 293.0, 42.0).as_deref(),
        Some("PROJECT NO.")
    );
    assert_eq!(text_at(&app, layout, 293.0, 24.0).as_deref(), Some("CLIENT"));
    assert_eq!(
        text_at(&app, layout, 356.0, 42.0).as_deref(),
        Some("ISSUE DATE")
    );
}

#[test]
fn sheetformat_skips_a_missing_old_view_frame_line_and_writes_the_target_frame() {
    let (mut app, mut session) = sheet_app(rectangle(10));
    make(&mut app, &mut session);
    let layout = active_layout(&session);
    // Remove one A4 view-region frame line, as a user edit would. The old frame
    // is then incomplete for migration matching, but the border is still whole
    // so format detection succeeds.
    {
        let document = app
            .workspace
            .documents
            .get_mut(&DocumentId(1))
            .expect("document");
        let drawing = Arc::make_mut(&mut document.drawing);
        let missing = a4_view_frame()[0];
        let line_id = drawing
            .entities()
            .find_map(|entity| {
                if entity.space != SpaceId::Paper(layout) {
                    return None;
                }
                match &entity.geometry {
                    SemanticGeometry::Line { start, end } => {
                        seg_eq(((start.x, start.y), (end.x, end.y)), missing).then_some(entity.id)
                    }
                    _ => None,
                }
            })
            .expect("A4 view frame line");
        let mut staged = drawing
            .begin_drawing_transaction("fixture remove", TransactionId(903))
            .expect("fixture transaction");
        staged.delete_entity(line_id).expect("fixture delete");
        staged.commit().expect("fixture commit");
    }
    assert!(
        !has_segment(&app, layout, a4_view_frame()[0]),
        "the old view frame line is gone before SHEETFORMAT"
    );

    let outcome = sheetformat(&mut app, &mut session, crate::SheetFormat::A3).expect("SHEETFORMAT");

    assert_eq!(
        outcome.objects.len(),
        22,
        "the target always writes 14 lines plus the eight moved title texts"
    );
    none_present(&app, layout, &a4_view_frame());
    all_present(&app, layout, &a3_view_frame());
    all_present(&app, layout, &a3_border());
    all_present(&app, layout, &a3_title_block());
    assert_eq!(
        segments(&app, layout).len(),
        14,
        "a missing old line is skipped and the target still writes 14 lines"
    );
    for (seg, order) in a3_view_frame().into_iter().zip(4i64..8) {
        let entity = line_entity_at(&app, layout, seg);
        assert_eq!(entity.layer, LayerId(0), "{seg:?}");
        assert_eq!(entity.space, SpaceId::Paper(layout), "{seg:?}");
        assert_eq!(entity.draw_order, order, "{seg:?}");
    }
}
