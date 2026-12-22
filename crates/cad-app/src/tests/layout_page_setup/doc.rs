#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) const DOC: DocumentId = DocumentId(1);
pub(crate) fn command(id: CommandId, payload: CommandPayload) -> Command {
    Command {
        schema_version: 1,
        id,
        document: DOC,
        viewport: ViewportId(1),
        payload,
    }
}
pub(crate) fn layout_payload(payload: LayoutPayload) -> CommandPayload {
    CommandPayload::Layout(Box::new(payload))
}
pub(crate) fn point(x: f64, y: f64) -> Point3 {
    Point3 { x, y, z: 0.0 }
}
/// A stored A4 page setup for one layout (210 x 297 mm, no rotation).
pub(crate) fn plot_settings(layout: u128) -> cad_db::PlotSettingsRecord {
    cad_db::PlotSettingsRecord {
        layout: LayoutId(layout),
        paper_size_name: "ISO_A4".into(),
        paper_width: 210.0,
        paper_height: 297.0,
        margins: cad_db::PlotMargins::uniform(5.0),
        rotation: PlotRotation::None,
        scale_numerator: 1.0,
        scale_denominator: 1.0,
        plot_type: cad_db::PlotType::Layout,
        paper_units: cad_db::PlotPaperUnits::Millimeters,
        device_name: None,
        plot_style_sheet: None,
        page_setup_name: None,
        provenance: cad_db::PlotProvenance::Imported,
    }
}
/// A document with layer `0` and the given paper layouts (each with one stored
/// A4 page setup when `store_plots`, otherwise no stored row).
pub(crate) fn fixture(layouts: &[(u128, &str)], store_plots: bool) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    for (id, name) in layouts {
        builder
            .insert_layout(Layout {
                id: LayoutId(*id),
                name: (*name).into(),
                viewports: Vec::new(),
            })
            .unwrap();
        if store_plots {
            builder.set_plot_settings(plot_settings(*id)).unwrap();
        }
    }
    let drawing = builder.finish().unwrap();
    let mut app = Application::new();
    app.workspace.documents.insert(
        DOC,
        Document {
            id: DOC,
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([0u8; 32]),
            units: UnitContext::drawing_units(),
            resource_keys: Vec::new(),
            compat: Vec::new(),
            sources: Vec::new(),
            persistence: crate::PersistenceState::untitled(),
        },
    );
    app.workspace.viewports.insert(
        ViewportId(1),
        Viewport::new(ViewportId(1), DOC, [800.0, 600.0]),
    );
    (app, SessionState::new(DOC, AppMode::Work))
}
pub(crate) fn drawing(app: &Application) -> &cad_db::DrawingDatabase {
    app.workspace.documents[&DOC].drawing.as_ref()
}
pub(crate) fn revision(app: &Application) -> Revision {
    drawing(app).revision()
}
pub(crate) fn undo(app: &mut Application, session: &mut SessionState) {
    app.execute(session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo replays the recorded step");
}
pub(crate) fn redo(app: &mut Application, session: &mut SessionState) {
    app.execute(session, command(CommandId::Redo, CommandPayload::None))
        .expect("redo replays the recorded step");
}
pub(crate) fn refusal(result: CadResult<CommandOutcome>) -> String {
    match result {
        Err(error) => error.to_string(),
        Ok(outcome) => panic!("expected a refusal, got {:?}", outcome.diagnostics),
    }
}
pub(crate) fn codes(outcome: &CommandOutcome) -> Vec<&str> {
    outcome
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code.as_str())
        .collect()
}
#[test]
pub(crate) fn pagesetup_payload_writes_one_revision_and_undo_restores_the_previous_row() {
    let (mut app, mut session) = fixture(&[(1, "Sheet1"), (2, "Sheet2")], true);
    let previous = drawing(&app).plot_settings(LayoutId(1)).cloned();
    let start = revision(&app);

    let outcome = app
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
                    scale: Some((1.0, 50.0)),
                    rotation: PlotRotation::Degrees90,
                    plot_type: None,
                }),
            ),
        )
        .expect("PAGESETUP writes the typed page setup");
    assert_eq!(codes(&outcome), vec!["pagesetup.applied"]);
    assert!(outcome.changes.is_some());
    assert_eq!(revision(&app), Revision(start.0 + 1), "one revision");
    assert!(app.can_undo(&DOC), "one undo step");

    let stored = drawing(&app)
        .plot_settings(LayoutId(1))
        .expect("the row was written")
        .clone();
    assert_eq!(stored.layout, LayoutId(1));
    assert_eq!(stored.paper_size_name, "A3");
    assert_eq!((stored.paper_width, stored.paper_height), (420.0, 297.0));
    assert_eq!(stored.scale_numerator, 1.0);
    assert_eq!(stored.scale_denominator, 50.0);
    assert_eq!(stored.rotation, PlotRotation::Degrees90);
    assert_eq!(stored.plot_type, cad_db::PlotType::Layout);
    assert_eq!(stored.paper_units, cad_db::PlotPaperUnits::Millimeters);
    assert_eq!(
        stored.margins,
        cad_db::PlotMargins::uniform(5.0),
        "the record form preserves the layout's stored margins"
    );
    assert_eq!(stored.provenance, cad_db::PlotProvenance::Authored);

    undo(&mut app, &mut session);
    assert_eq!(drawing(&app).plot_settings(LayoutId(1)).cloned(), previous);

    redo(&mut app, &mut session);
    assert_eq!(
        drawing(&app).plot_settings(LayoutId(1)).cloned(),
        Some(stored)
    );
}

#[test]
pub(crate) fn pagesetup_writes_180_and_270_as_exact_quarter_turns() {
    let (mut app, mut session) = fixture(&[(1, "Sheet1")], true);
    for (rotation, degrees, rotated_size) in [
        (PlotRotation::Degrees180, 180.0, (210.0, 297.0)),
        (PlotRotation::Degrees270, 270.0, (297.0, 210.0)),
    ] {
        let outcome = app
            .execute(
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
                        scale: Some((1.0, 1.0)),
                        rotation,
                        plot_type: None,
                    }),
                ),
            )
            .expect("PAGESETUP writes 180 and 270");
        assert!(codes(&outcome).contains(&"pagesetup.applied"));
        let stored = drawing(&app)
            .plot_settings(LayoutId(1))
            .expect("the row exists");
        assert_eq!(stored.rotation, rotation);
        assert_eq!(stored.rotation.to_degrees(), degrees);
        assert_eq!(stored.rotated_size(), rotated_size);
        // The applied diagnostic reports the sheet size after rotation, so a
        // 270° write visibly swaps the presented axes.
        let message = &outcome.diagnostics[0].message;
        assert!(
            message.contains(&format!("{} x {}", rotated_size.0, rotated_size.1)),
            "{rotation:?}: {message}"
        );
    }
}
#[test]
pub(crate) fn pagesetup_dash_alias_writes_the_same_record_and_refuses_invalid_input() {
    let (mut app, mut session) = fixture(&[(1, "Sheet1")], true);
    let previous = drawing(&app).plot_settings(LayoutId(1)).cloned();
    let start = revision(&app);

    let outcome = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::DashPageSetup),
                layout_payload(LayoutPayload::PageSetup {
                    layout: "Sheet1".into(),
                    paper: PaperSetup {
                        name: "Letter".into(),
                        width: 215.9,
                        height: 279.4,
                    },
                    scale: Some((2.0, 1.0)),
                    rotation: PlotRotation::None,
                    plot_type: None,
                }),
            ),
        )
        .expect("-PAGESETUP shares the typed write path");
    assert_eq!(codes(&outcome), vec!["pagesetup.applied"]);
    assert_eq!(revision(&app), Revision(start.0 + 1), "one revision");
    assert_eq!(
        drawing(&app)
            .plot_settings(LayoutId(1))
            .unwrap()
            .paper_size_name,
        "Letter"
    );
    undo(&mut app, &mut session);
    assert_eq!(drawing(&app).plot_settings(LayoutId(1)).cloned(), previous);

    // Every refusal is named and writes nothing: no revision, no undo step and
    // the stored row is untouched.
    let start = revision(&app);
    for (payload, expected) in [
        (
            LayoutPayload::PageSetup {
                layout: "Missing".into(),
                paper: PaperSetup {
                    name: "A4".into(),
                    width: 210.0,
                    height: 297.0,
                },
                scale: None,
                rotation: PlotRotation::None,
                plot_type: None,
            },
            "layout.unknown",
        ),
        (
            LayoutPayload::PageSetup {
                layout: "Sheet1".into(),
                paper: PaperSetup {
                    name: " ".into(),
                    width: 210.0,
                    height: 297.0,
                },
                scale: None,
                rotation: PlotRotation::None,
                plot_type: None,
            },
            "pagesetup.invalid_paper",
        ),
        (
            LayoutPayload::PageSetup {
                layout: "Sheet1".into(),
                paper: PaperSetup {
                    name: "A4".into(),
                    width: 0.0,
                    height: 297.0,
                },
                scale: None,
                rotation: PlotRotation::None,
                plot_type: None,
            },
            "pagesetup.invalid_paper",
        ),
        (
            LayoutPayload::PageSetup {
                layout: "Sheet1".into(),
                paper: PaperSetup {
                    name: "A4".into(),
                    width: 210.0,
                    height: 297.0,
                },
                scale: Some((0.0, 1.0)),
                rotation: PlotRotation::None,
                plot_type: None,
            },
            "pagesetup.invalid_scale",
        ),
    ] {
        let error = refusal(app.execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::PageSetup),
                layout_payload(payload),
            ),
        ));
        assert!(error.contains(expected), "expected {expected}, got {error}");
    }
    assert_eq!(revision(&app), start, "refusals write nothing");
    assert!(!app.can_undo(&DOC), "refusals add no undo step");
}
#[test]
pub(crate) fn psetupin_copies_a_stored_record_and_refuses_a_source_without_one() {
    let (mut app, mut session) = fixture(&[(1, "Sheet1"), (2, "Sheet2")], true);
    let source = drawing(&app).plot_settings(LayoutId(1)).cloned().unwrap();
    let target_before = drawing(&app).plot_settings(LayoutId(2)).cloned();
    let start = revision(&app);

    let outcome = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::PageSetupIn),
                layout_payload(LayoutPayload::PageSetupIn {
                    source: "Sheet1".into(),
                    target: "Sheet2".into(),
                }),
            ),
        )
        .expect("PSETUPIN copies a stored page setup");
    assert_eq!(codes(&outcome), vec!["psetupin.applied"]);
    assert!(outcome.diagnostics[0].message.contains("Sheet1"));
    assert!(outcome.diagnostics[0].message.contains("Sheet2"));
    assert_eq!(revision(&app), Revision(start.0 + 1));
    let copied = drawing(&app)
        .plot_settings(LayoutId(2))
        .expect("the target row was written")
        .clone();
    assert_eq!(copied.layout, LayoutId(2), "re-keyed to the target");
    assert_eq!(copied.paper_size_name, source.paper_size_name);
    assert_eq!(copied.paper_width, source.paper_width);
    assert_eq!(copied.provenance, cad_db::PlotProvenance::Authored);

    undo(&mut app, &mut session);
    assert_eq!(
        drawing(&app).plot_settings(LayoutId(2)).cloned(),
        target_before
    );

    // A layout with no stored row cannot be an import source: the A4 fallback
    // is never synthesized into a real record.
    let (mut app, mut session) = fixture(&[(1, "Sheet1"), (2, "Sheet2")], false);
    let start = revision(&app);
    let error = refusal(app.execute(
        &mut session,
        command(
            CommandId::Extended(ExtendedCommandId::PageSetupIn),
            layout_payload(LayoutPayload::PageSetupIn {
                source: "Sheet1".into(),
                target: "Sheet2".into(),
            }),
        ),
    ));
    assert!(error.contains("psetupin.no_source"), "{error}");
    assert_eq!(revision(&app), start);
    assert!(!app.can_undo(&DOC));
    assert!(drawing(&app).plot_settings(LayoutId(2)).is_none());
}

#[test]
pub(crate) fn pagesetup_keeps_stored_plot_device_and_style_names() {
    // A PAGESETUP write changes paper/scale/rotation only. The read-only device
    // and plot-style names stored on the row are not part of that grammar, so
    // they must survive instead of being silently dropped.
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layout(Layout {
            id: LayoutId(1),
            name: "Sheet1".into(),
            viewports: Vec::new(),
        })
        .unwrap();
    let mut imported = plot_settings(1);
    imported.device_name = Some("DWG To PDF.pc3".into());
    imported.plot_style_sheet = Some("monochrome.ctb".into());
    builder.set_plot_settings(imported).unwrap();
    let built = builder.finish().unwrap();

    let (mut app, mut session) = fixture(&[(1, "Sheet1")], false);
    app.workspace
        .documents
        .get_mut(&DOC)
        .expect("the fixture document")
        .drawing = Arc::new(built);

    app.execute(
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
                scale: Some((1.0, 50.0)),
                rotation: PlotRotation::Degrees90,
                plot_type: None,
            }),
        ),
    )
    .expect("PAGESETUP writes the typed page setup");

    let stored = drawing(&app)
        .plot_settings(LayoutId(1))
        .expect("the row exists");
    assert_eq!(stored.paper_size_name, "A3");
    assert_eq!(stored.device_name.as_deref(), Some("DWG To PDF.pc3"));
    assert_eq!(stored.plot_style_sheet.as_deref(), Some("monochrome.ctb"));
}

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
