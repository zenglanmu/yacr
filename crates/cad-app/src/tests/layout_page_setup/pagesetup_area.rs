
#[test]
pub(crate) fn pagesetup_area_overrides_plot_type_and_preserves_margins_through_undo() {
    let (mut app, mut session) = fixture(&[(1, "Sheet1")], true);
    let original = drawing(&app).plot_settings(LayoutId(1)).cloned();
    let start = revision(&app);

    // With AREA the record adopts the requested plot area while keeping the
    // stored margins (the grammar carries no margins).
    let first = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::PageSetup),
                layout_payload(LayoutPayload::PageSetup {
                    layout: "Sheet1".into(),
                    paper: PaperSetup {
                        name: "A3".into(),
                        width: 420.0,
                        height: 297.0,
                    },
                    scale: None,
                    rotation: PlotRotation::None,
                    plot_type: Some(cad_db::PlotType::Extents),
                }),
            ),
        )
        .expect("PAGESETUP AREA writes the plot type");
    assert_eq!(codes(&first), vec!["pagesetup.applied"]);
    assert_eq!(revision(&app), Revision(start.0 + 1), "one revision");
    let after_first = drawing(&app)
        .plot_settings(LayoutId(1))
        .cloned()
        .expect("row");
    assert_eq!(after_first.plot_type, cad_db::PlotType::Extents);
    assert_eq!(after_first.margins, cad_db::PlotMargins::uniform(5.0));
    assert_eq!(after_first.paper_size_name, "A3");
    assert_eq!(after_first.provenance, cad_db::PlotProvenance::Authored);

    // Without AREA the stored plot area is preserved too.
    app.execute(
        &mut session,
        command(
            CommandId::Extended(ExtendedCommandId::PageSetup),
            layout_payload(LayoutPayload::PageSetup {
                layout: "Sheet1".into(),
                paper: PaperSetup {
                    name: "A4".into(),
                    width: 210.0,
                    height: 297.0,
                },
                scale: None,
                rotation: PlotRotation::None,
                plot_type: None,
            }),
        ),
    )
    .expect("PAGESETUP without AREA keeps the stored plot area");
    let after_second = drawing(&app)
        .plot_settings(LayoutId(1))
        .cloned()
        .expect("row");
    assert_eq!(after_second.plot_type, cad_db::PlotType::Extents);
    assert_eq!(after_second.margins, cad_db::PlotMargins::uniform(5.0));
    assert_eq!(after_second.paper_size_name, "A4");

    undo(&mut app, &mut session);
    assert_eq!(
        drawing(&app).plot_settings(LayoutId(1)).cloned(),
        Some(after_first.clone())
    );
    undo(&mut app, &mut session);
    assert_eq!(drawing(&app).plot_settings(LayoutId(1)).cloned(), original);
    redo(&mut app, &mut session);
    assert_eq!(
        drawing(&app).plot_settings(LayoutId(1)).cloned(),
        Some(after_first)
    );
    redo(&mut app, &mut session);
    assert_eq!(
        drawing(&app).plot_settings(LayoutId(1)).cloned(),
        Some(after_second)
    );
}

#[test]
pub(crate) fn pagesetup_new_record_defaults_to_layout_then_keeps_the_written_area() {
    let (mut app, mut session) = fixture(&[(1, "Sheet1")], false);
    assert!(drawing(&app).plot_settings(LayoutId(1)).is_none());

    app.execute(
        &mut session,
        command(
            CommandId::Extended(ExtendedCommandId::PageSetup),
            layout_payload(LayoutPayload::PageSetup {
                layout: "Sheet1".into(),
                paper: PaperSetup {
                    name: "A4".into(),
                    width: 210.0,
                    height: 297.0,
                },
                scale: None,
                rotation: PlotRotation::None,
                plot_type: None,
            }),
        ),
    )
    .expect("PAGESETUP writes a new record");
    let created = drawing(&app)
        .plot_settings(LayoutId(1))
        .cloned()
        .expect("row");
    assert_eq!(created.plot_type, cad_db::PlotType::Layout);
    assert!(created.margins.is_zero());

    app.execute(
        &mut session,
        command(
            CommandId::Extended(ExtendedCommandId::PageSetup),
            layout_payload(LayoutPayload::PageSetup {
                layout: "Sheet1".into(),
                paper: PaperSetup {
                    name: "A4".into(),
                    width: 210.0,
                    height: 297.0,
                },
                scale: None,
                rotation: PlotRotation::None,
                plot_type: Some(cad_db::PlotType::Limits),
            }),
        ),
    )
    .expect("PAGESETUP AREA updates the new record");
    let limits = drawing(&app)
        .plot_settings(LayoutId(1))
        .cloned()
        .expect("row");
    assert_eq!(limits.plot_type, cad_db::PlotType::Limits);
    assert!(limits.margins.is_zero());

    app.execute(
        &mut session,
        command(
            CommandId::Extended(ExtendedCommandId::PageSetup),
            layout_payload(LayoutPayload::PageSetup {
                layout: "Sheet1".into(),
                paper: PaperSetup {
                    name: "A4".into(),
                    width: 210.0,
                    height: 297.0,
                },
                scale: None,
                rotation: PlotRotation::None,
                plot_type: None,
            }),
        ),
    )
    .expect("omitted AREA preserves the record's plot area");
    let kept = drawing(&app)
        .plot_settings(LayoutId(1))
        .cloned()
        .expect("row");
    assert_eq!(kept.plot_type, cad_db::PlotType::Limits);
    assert!(kept.margins.is_zero());
}
