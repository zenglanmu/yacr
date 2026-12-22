//! Page-setup name binding: `PAGESETUP APPLY|MODIFY|RENAME|DELETE` and the
//! typed record form against the layout's `page_setup_name`.
//!
//! `APPLY` copies the named row (device/style included) onto a layout and binds
//! it; `MODIFY` updates the named row and propagates to every bound layout in
//! one transaction/undo step; `RENAME` rewrites bound names; `DELETE` refuses a
//! bound name. Every refusal writes nothing (no revision, no undo step, the
//! library and every plot row unchanged).

#![allow(unused_imports, unused_macros)]
use super::*;

fn attempt(
    app: &mut Application,
    session: &mut SessionState,
    payload: LayoutPayload,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(
            CommandId::Extended(ExtendedCommandId::PageSetup),
            layout_payload(payload),
        ),
    )
}

fn execute(
    app: &mut Application,
    session: &mut SessionState,
    payload: LayoutPayload,
) -> CommandOutcome {
    attempt(app, session, payload).expect("PAGESETUP named-library operation")
}

fn apply(layout: &str, name: &str) -> LayoutPayload {
    LayoutPayload::PageSetupApply {
        name: name.into(),
        layout: layout.into(),
    }
}

fn seed_setup(session: &mut SessionState, name: &str) -> cad_db::NamedPageSetup {
    let mut setup = cad_db::NamedPageSetup::from_plot_record(&plot_settings(1), name).unwrap();
    setup.device_name = Some("DWG To PDF.pc3".into());
    setup.plot_style_sheet = Some("monochrome.ctb".into());
    session.page_setups.save(setup.clone());
    setup
}

fn bound(app: &Application, layout: u128) -> Option<String> {
    drawing(app)
        .plot_settings(LayoutId(layout))
        .and_then(|record| record.page_setup_name.clone())
}

#[test]
pub(crate) fn pagesetup_apply_copies_the_library_row_and_binds_the_layout() {
    let (mut app, mut session) = fixture(&[(1, "Sheet1")], true);
    seed_setup(&mut session, "Plot A3");
    let previous = drawing(&app).plot_settings(LayoutId(1)).cloned();
    let start = revision(&app);

    let outcome = execute(&mut app, &mut session, apply("Sheet1", "Plot A3"));
    assert_eq!(codes(&outcome), vec!["pagesetup.applied"]);
    assert_eq!(revision(&app), Revision(start.0 + 1), "one revision");
    assert!(app.can_undo(&DOC), "one undo step");

    let stored = drawing(&app)
        .plot_settings(LayoutId(1))
        .expect("row")
        .clone();
    assert_eq!(stored.page_setup_name.as_deref(), Some("Plot A3"));
    assert_eq!(stored.device_name.as_deref(), Some("DWG To PDF.pc3"));
    assert_eq!(stored.plot_style_sheet.as_deref(), Some("monochrome.ctb"));
    assert_eq!(stored.paper_size_name, "ISO_A4");
    assert_eq!(stored.margins, cad_db::PlotMargins::uniform(5.0));
    assert_eq!(stored.provenance, cad_db::PlotProvenance::Authored);

    undo(&mut app, &mut session);
    assert_eq!(drawing(&app).plot_settings(LayoutId(1)).cloned(), previous);
    assert_eq!(bound(&app, 1), None);
    redo(&mut app, &mut session);
    assert_eq!(
        drawing(&app).plot_settings(LayoutId(1)).cloned(),
        Some(stored)
    );
}

#[test]
pub(crate) fn pagesetup_apply_refuses_unknown_name_and_layout_without_writes() {
    let (mut app, mut session) = fixture(&[(1, "Sheet1")], true);
    seed_setup(&mut session, "Plot A3");
    let before = drawing(&app).plot_settings(LayoutId(1)).cloned();
    let start = revision(&app);

    for (payload, expected) in [
        (apply("Sheet1", "Missing"), "pagesetup.unknown_name"),
        (apply("Missing", "Plot A3"), "layout.unknown"),
    ] {
        let error = refusal(attempt(&mut app, &mut session, payload));
        assert!(error.contains(expected), "expected {expected}, got {error}");
    }
    assert_eq!(revision(&app), start, "refusals write nothing");
    assert!(!app.can_undo(&DOC), "refusals add no undo step");
    assert_eq!(drawing(&app).plot_settings(LayoutId(1)).cloned(), before);
    assert!(session.page_setups.resolve("Plot A3").is_some());
}

#[test]
pub(crate) fn pagesetup_modify_updates_the_named_row_and_every_bound_layout_in_one_undo_step() {
    let (mut app, mut session) = fixture(&[(1, "Sheet1"), (2, "Sheet2"), (3, "Sheet3")], true);
    seed_setup(&mut session, "Plot A3");
    for layout in ["Sheet1", "Sheet3"] {
        execute(&mut app, &mut session, apply(layout, "Plot A3"));
    }
    let start = revision(&app);
    let before_one = drawing(&app).plot_settings(LayoutId(1)).cloned();
    let before_two = drawing(&app).plot_settings(LayoutId(2)).cloned();
    let before_three = drawing(&app).plot_settings(LayoutId(3)).cloned();

    let outcome = execute(
        &mut app,
        &mut session,
        LayoutPayload::PageSetupModify {
            name: "Plot A3".into(),
            paper: PaperSetup {
                name: "A5".into(),
                width: 148.0,
                height: 210.0,
            },
            scale: Some((1.0, 2.0)),
            rotation: PlotRotation::Degrees90,
        },
    );
    assert_eq!(codes(&outcome), vec!["pagesetup.modified"]);
    assert_eq!(
        revision(&app),
        Revision(start.0 + 1),
        "propagation to several layouts is one revision"
    );
    let library = session.page_setups.resolve("Plot A3").expect("named row");
    assert_eq!(library.paper_size_name, "A5");
    assert_eq!((library.paper_width, library.paper_height), (148.0, 210.0));
    assert_eq!(
        (library.scale_numerator, library.scale_denominator),
        (1.0, 2.0)
    );
    assert_eq!(library.rotation, PlotRotation::Degrees90);
    // The grammar's fields change; the captured values it does not carry stay.
    assert_eq!(library.margins, cad_db::PlotMargins::uniform(5.0));
    assert_eq!(library.device_name.as_deref(), Some("DWG To PDF.pc3"));
    assert_eq!(library.plot_style_sheet.as_deref(), Some("monochrome.ctb"));

    for id in [1u128, 3] {
        let record = drawing(&app).plot_settings(LayoutId(id)).expect("row");
        assert_eq!(record.paper_size_name, "A5");
        assert_eq!((record.paper_width, record.paper_height), (148.0, 210.0));
        assert_eq!(record.scale_denominator, 2.0);
        assert_eq!(record.rotation, PlotRotation::Degrees90);
        assert_eq!(record.device_name.as_deref(), Some("DWG To PDF.pc3"));
        assert_eq!(record.plot_style_sheet.as_deref(), Some("monochrome.ctb"));
        assert_eq!(record.page_setup_name.as_deref(), Some("Plot A3"));
    }
    assert_eq!(
        drawing(&app).plot_settings(LayoutId(2)).cloned(),
        before_two,
        "an unbound layout is untouched"
    );

    undo(&mut app, &mut session);
    assert_eq!(
        drawing(&app).plot_settings(LayoutId(1)).cloned(),
        before_one
    );
    assert_eq!(
        drawing(&app).plot_settings(LayoutId(3)).cloned(),
        before_three
    );
    assert_eq!(bound(&app, 1).as_deref(), Some("Plot A3"));
    assert_eq!(bound(&app, 3).as_deref(), Some("Plot A3"));
}

#[test]
pub(crate) fn pagesetup_modify_refuses_unknown_name_and_bad_numbers_without_writes() {
    let (mut app, mut session) = fixture(&[(1, "Sheet1")], true);
    seed_setup(&mut session, "Plot A3");
    let before = drawing(&app).plot_settings(LayoutId(1)).cloned();
    let start = revision(&app);
    let modify = |name: &str, paper: &str, width: f64, scale: Option<(f64, f64)>| {
        LayoutPayload::PageSetupModify {
            name: name.into(),
            paper: PaperSetup {
                name: paper.into(),
                width,
                height: 210.0,
            },
            scale,
            rotation: PlotRotation::None,
        }
    };
    for (payload, expected) in [
        (
            modify("Missing", "A5", 148.0, None),
            "pagesetup.unknown_name",
        ),
        (
            modify("Plot A3", " ", 148.0, None),
            "pagesetup.invalid_paper",
        ),
        (
            modify("Plot A3", "A5", 148.0, Some((0.0, 1.0))),
            "pagesetup.invalid_scale",
        ),
    ] {
        let error = refusal(attempt(&mut app, &mut session, payload));
        assert!(error.contains(expected), "expected {expected}, got {error}");
    }
    assert_eq!(revision(&app), start, "refusals write nothing");
    assert!(!app.can_undo(&DOC));
    assert_eq!(drawing(&app).plot_settings(LayoutId(1)).cloned(), before);
    assert_eq!(
        session
            .page_setups
            .resolve("Plot A3")
            .expect("row")
            .paper_size_name,
        "ISO_A4"
    );
}

#[test]
pub(crate) fn pagesetup_rename_updates_bound_layouts_and_refuses_duplicates() {
    let (mut app, mut session) = fixture(&[(1, "Sheet1"), (2, "Sheet2")], true);
    seed_setup(&mut session, "First");
    seed_setup(&mut session, "Second");
    execute(&mut app, &mut session, apply("Sheet1", "First"));
    let before_two = drawing(&app).plot_settings(LayoutId(2)).cloned();

    // A rename with no bound layouts writes no drawing revision and no undo step.
    let start = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        LayoutPayload::PageSetupRename {
            old: "Second".into(),
            new: "Second final".into(),
        },
    );
    assert_eq!(codes(&outcome), vec!["pagesetup.renamed"]);
    assert_eq!(revision(&app), start);
    assert!(outcome.changes.is_none());

    let start = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        LayoutPayload::PageSetupRename {
            old: "First".into(),
            new: "First final".into(),
        },
    );
    assert_eq!(codes(&outcome), vec!["pagesetup.renamed"]);
    assert_eq!(revision(&app), Revision(start.0 + 1), "one revision");
    assert_eq!(bound(&app, 1).as_deref(), Some("First final"));
    assert_eq!(
        drawing(&app).plot_settings(LayoutId(2)).cloned(),
        before_two
    );
    let names: Vec<String> = session
        .page_setups
        .setups()
        .map(|setup| setup.name.clone())
        .collect();
    assert_eq!(
        names,
        vec!["First final".to_string(), "Second final".to_string()]
    );

    // A duplicate or unknown rename is refused and writes nothing.
    let start = revision(&app);
    for (payload, expected) in [
        (
            LayoutPayload::PageSetupRename {
                old: "Second final".into(),
                new: "first final".into(),
            },
            "pagesetup.name_duplicate",
        ),
        (
            LayoutPayload::PageSetupRename {
                old: "Missing".into(),
                new: "Other".into(),
            },
            "pagesetup.unknown_name",
        ),
    ] {
        let error = refusal(attempt(&mut app, &mut session, payload));
        assert!(error.contains(expected), "expected {expected}, got {error}");
    }
    assert_eq!(revision(&app), start, "refusals write nothing");
    assert_eq!(bound(&app, 1).as_deref(), Some("First final"));
}

#[test]
pub(crate) fn pagesetup_delete_refuses_a_bound_setup_and_deletes_an_unbound_one() {
    let (mut app, mut session) = fixture(&[(1, "Sheet1")], true);
    seed_setup(&mut session, "Bound");
    seed_setup(&mut session, "Free");
    execute(&mut app, &mut session, apply("Sheet1", "Bound"));
    let before = drawing(&app).plot_settings(LayoutId(1)).cloned();
    let start = revision(&app);

    let error = refusal(attempt(
        &mut app,
        &mut session,
        LayoutPayload::PageSetupDelete {
            name: "Bound".into(),
        },
    ));
    assert!(error.contains("pagesetup.in_use"), "{error}");
    assert_eq!(revision(&app), start, "the refusal writes nothing");
    assert_eq!(drawing(&app).plot_settings(LayoutId(1)).cloned(), before);
    assert!(session.page_setups.resolve("Bound").is_some());

    let outcome = execute(
        &mut app,
        &mut session,
        LayoutPayload::PageSetupDelete {
            name: "Free".into(),
        },
    );
    assert_eq!(codes(&outcome), vec!["pagesetup.deleted"]);
    assert!(session.page_setups.resolve("Free").is_none());
    assert!(session.page_setups.resolve("Bound").is_some());

    let error = refusal(attempt(
        &mut app,
        &mut session,
        LayoutPayload::PageSetupDelete {
            name: "Missing".into(),
        },
    ));
    assert!(error.contains("pagesetup.unknown_name"), "{error}");
}

#[test]
pub(crate) fn a_typed_pagesetup_clears_the_binding_and_save_does_not_propagate() {
    let (mut app, mut session) = fixture(&[(1, "Sheet1"), (2, "Sheet2")], true);
    seed_setup(&mut session, "Plot A3");
    for layout in ["Sheet1", "Sheet2"] {
        execute(&mut app, &mut session, apply(layout, "Plot A3"));
    }
    assert_eq!(bound(&app, 1).as_deref(), Some("Plot A3"));
    assert_eq!(bound(&app, 2).as_deref(), Some("Plot A3"));

    // The typed record form authors the layout by hand and clears its binding,
    // keeping the stored device/style names.
    execute(
        &mut app,
        &mut session,
        LayoutPayload::PageSetup {
            layout: "Sheet1".into(),
            paper: PaperSetup {
                name: "A5".into(),
                width: 148.0,
                height: 210.0,
            },
            scale: None,
            rotation: PlotRotation::None,
            plot_type: None,
        },
    );
    let one = drawing(&app)
        .plot_settings(LayoutId(1))
        .cloned()
        .expect("row");
    assert_eq!(one.paper_size_name, "A5");
    assert_eq!(one.page_setup_name, None);
    assert_eq!(one.device_name.as_deref(), Some("DWG To PDF.pc3"));

    // SAVE overwrites the library row from Sheet1 (A5) but never propagates to
    // the still-bound Sheet2, whose row keeps its captured values and binding.
    let outcome = execute(
        &mut app,
        &mut session,
        LayoutPayload::PageSetupSave {
            name: "Plot A3".into(),
            layout: "Sheet1".into(),
        },
    );
    assert_eq!(codes(&outcome), vec!["pagesetup.saved_overwrite"]);
    assert_eq!(
        session
            .page_setups
            .resolve("Plot A3")
            .expect("overwritten row")
            .paper_size_name,
        "A5"
    );
    let two = drawing(&app)
        .plot_settings(LayoutId(2))
        .cloned()
        .expect("row");
    assert_eq!(two.paper_size_name, "ISO_A4");
    assert_eq!(two.page_setup_name.as_deref(), Some("Plot A3"));
    assert_eq!(bound(&app, 1), None);
}

#[test]
pub(crate) fn named_library_save_apply_modify_preserve_plot_area_and_margins() {
    let (mut app, mut session) = fixture(&[(1, "Sheet1"), (2, "Sheet2")], true);
    // Give the capture source a non-default plot area; the fixture's stored
    // margins are the non-zero `uniform(5.0)`.
    execute(
        &mut app,
        &mut session,
        LayoutPayload::PageSetup {
            layout: "Sheet1".into(),
            paper: PaperSetup {
                name: "A4".into(),
                width: 210.0,
                height: 297.0,
            },
            scale: None,
            rotation: PlotRotation::None,
            plot_type: Some(cad_db::PlotType::Limits),
        },
    );

    // SAVE captures the whole effective record, plot area and margins included.
    execute(
        &mut app,
        &mut session,
        LayoutPayload::PageSetupSave {
            name: "Limits A4".into(),
            layout: "Sheet1".into(),
        },
    );
    let captured = session
        .page_setups
        .resolve("Limits A4")
        .expect("saved row")
        .clone();
    assert_eq!(captured.plot_type, cad_db::PlotType::Limits);
    assert_eq!(captured.margins, cad_db::PlotMargins::uniform(5.0));

    // APPLY copies the captured plot area and margins onto another layout.
    execute(&mut app, &mut session, apply("Sheet2", "Limits A4"));
    let applied = drawing(&app)
        .plot_settings(LayoutId(2))
        .cloned()
        .expect("row");
    assert_eq!(applied.plot_type, cad_db::PlotType::Limits);
    assert_eq!(applied.margins, cad_db::PlotMargins::uniform(5.0));
    assert_eq!(applied.page_setup_name.as_deref(), Some("Limits A4"));

    // MODIFY changes only paper/scale/rotation: the named row, its bound layout
    // and the propagated row keep the plot area and margins.
    execute(
        &mut app,
        &mut session,
        LayoutPayload::PageSetupModify {
            name: "Limits A4".into(),
            paper: PaperSetup {
                name: "A5".into(),
                width: 148.0,
                height: 210.0,
            },
            scale: Some((1.0, 2.0)),
            rotation: PlotRotation::Degrees90,
        },
    );
    let modified = session
        .page_setups
        .resolve("Limits A4")
        .expect("row")
        .clone();
    assert_eq!(modified.plot_type, cad_db::PlotType::Limits);
    assert_eq!(modified.margins, cad_db::PlotMargins::uniform(5.0));
    let propagated = drawing(&app)
        .plot_settings(LayoutId(2))
        .cloned()
        .expect("row");
    assert_eq!(propagated.plot_type, cad_db::PlotType::Limits);
    assert_eq!(propagated.margins, cad_db::PlotMargins::uniform(5.0));
    assert_eq!(propagated.paper_size_name, "A5");
    assert_eq!(propagated.rotation, PlotRotation::Degrees90);
    assert_eq!(propagated.page_setup_name.as_deref(), Some("Limits A4"));

    // The propagation is still one undo step; undo restores the applied row.
    undo(&mut app, &mut session);
    assert_eq!(
        drawing(&app).plot_settings(LayoutId(2)).cloned(),
        Some(applied)
    );
}
