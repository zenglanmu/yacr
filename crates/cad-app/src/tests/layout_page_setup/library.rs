//! The named page-setup library writes (`PAGESETUP SAVE|RENAME|DELETE`).
//!
//! These are header-only document edits: the library lives in
//! `document.json` (`variables.page_setups`), so a library write records no
//! revision, no `ChangeSet` and no undo step, and never touches a layout's own
//! `PLOTSETTINGS` row. Applying a library entry stays the typed
//! `PAGESETUP <layout> <paper> …` write, covered by the sibling contracts.

#![allow(unused_imports, unused_macros)]
use super::*;

fn library(command: LayoutPayload) -> CommandPayload {
    layout_payload(command)
}

#[test]
pub(crate) fn pagesetup_library_save_captures_the_layout_record_without_touching_it() {
    let (mut app, mut session) = fixture(&[(1, "Sheet1"), (2, "Sheet2")], true);
    let start = revision(&app);
    let stored = drawing(&app).plot_settings(LayoutId(1)).cloned();

    let outcome = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::PageSetup),
                library(LayoutPayload::PageSetupSave {
                    name: "Plot A4".into(),
                    layout: "Sheet1".into(),
                }),
            ),
        )
        .expect("PAGESETUP SAVE");
    assert_eq!(codes(&outcome), vec!["pagesetup.saved"]);

    // The library entry carries the layout's stored fields.
    let setups: Vec<cad_db::NamedPageSetup> = session.page_setups.setups().cloned().collect();
    assert_eq!(setups.len(), 1);
    let setup = &setups[0];
    assert_eq!(setup.name, "Plot A4");
    let record = stored.expect("the fixture stores an A4 record");
    assert_eq!(setup.paper_size_name, record.paper_size_name);
    assert_eq!(setup.paper_width, record.paper_width);
    assert_eq!(setup.paper_height, record.paper_height);
    assert_eq!(setup.margins, record.margins);
    assert_eq!(setup.rotation, record.rotation);
    assert_eq!(setup.scale_numerator, record.scale_numerator);
    assert_eq!(setup.scale_denominator, record.scale_denominator);
    assert_eq!(setup.plot_type, record.plot_type);
    assert_eq!(setup.paper_units, record.paper_units);

    // The layout's own record is untouched: capturing is not applying.
    assert_eq!(
        drawing(&app).plot_settings(LayoutId(1)),
        Some(&record),
        "a library capture never rewrites the layout's PLOTSETTINGS row"
    );
    assert_eq!(
        revision(&app),
        start,
        "a header-only library write records no drawing revision"
    );
}

#[test]
pub(crate) fn pagesetup_library_save_overwrites_by_name_and_moves_to_newest() {
    let (mut app, mut session) = fixture(&[(1, "Sheet1"), (2, "Sheet2")], true);
    // Give Sheet2 a distinct A3 record through the ordinary layout write.
    app.execute(
        &mut session,
        command(
            CommandId::Extended(ExtendedCommandId::PageSetup),
            layout_payload(LayoutPayload::PageSetup {
                layout: "Sheet2".into(),
                paper: PaperSetup {
                    name: "A3".into(),
                    width: 420.0,
                    height: 297.0,
                },
                scale: None,
                rotation: PlotRotation::None,
                plot_type: None,
            }),
        ),
    )
    .expect("PAGESETUP Sheet2 A3");

    for (name, layout) in [("First", "Sheet1"), ("Second", "Sheet2")] {
        app.execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::PageSetup),
                library(LayoutPayload::PageSetupSave {
                    name: name.into(),
                    layout: layout.into(),
                }),
            ),
        )
        .expect("save");
    }
    let outcome = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::PageSetup),
                library(LayoutPayload::PageSetupSave {
                    name: "first".into(),
                    layout: "Sheet2".into(),
                }),
            ),
        )
        .expect("overwrite");
    assert_eq!(
        codes(&outcome),
        vec!["pagesetup.saved_overwrite"],
        "an existing name is replaced, case-insensitively"
    );

    let names: Vec<String> = session
        .page_setups
        .setups()
        .map(|setup| setup.name.clone())
        .collect();
    assert_eq!(
        names,
        vec!["Second".to_string(), "first".to_string()],
        "a replacement moves to the newest position (the Plot dialog's Add rule)"
    );
    let replaced = session.page_setups.resolve("First").expect("resolved");
    assert_eq!(replaced.paper_size_name, "A3");
    assert_eq!(replaced.paper_width, 420.0);
}

fn import_source(names: &[&str]) -> Vec<cad_db::NamedPageSetup> {
    let (app, _) = fixture(&[(1, "Sheet1")], true);
    let record = drawing(&app)
        .plot_settings(LayoutId(1))
        .cloned()
        .expect("the fixture stores an A4 record");
    names
        .iter()
        .map(|name| cad_db::NamedPageSetup::from_plot_record(&record, name).expect("source row"))
        .collect()
}

#[test]
pub(crate) fn pagesetup_import_merges_atomically_and_requires_redefine_for_a_collision() {
    let (mut app, mut session) = fixture(&[(1, "Sheet1")], true);
    let source = import_source(&["Plot A4", "Plot A3"]);

    // A collision without `REDEFINE` refuses the whole request before writing.
    app.execute(
        &mut session,
        command(
            CommandId::Extended(ExtendedCommandId::PageSetup),
            library(LayoutPayload::PageSetupSave {
                name: "Plot A4".into(),
                layout: "Sheet1".into(),
            }),
        ),
    )
    .expect("seed the destination library");
    let before: Vec<String> = session
        .page_setups
        .setups()
        .map(|setup| setup.name.clone())
        .collect();
    let conflict = session
        .page_setups
        .import_from(&source, &["Plot A3".into(), "plot a4".into()], false)
        .expect_err("a same-name import without redefine is refused");
    let conflict = format!("{conflict:?}");
    assert!(
        conflict.contains("pagesetupimport.name_exists"),
        "{conflict}"
    );
    let after: Vec<String> = session
        .page_setups
        .setups()
        .map(|setup| setup.name.clone())
        .collect();
    assert_eq!(
        after, before,
        "the refusal writes nothing, not even Plot A3"
    );

    // Explicit selection adds only the requested new row.
    let added = session
        .page_setups
        .import_from(&source, &["Plot A3".into()], false)
        .expect("a new name imports");
    assert_eq!(added.added, vec!["Plot A3".to_string()]);
    assert!(added.redefined.is_empty());

    // `REDEFINE` replaces the colliding entry (case-insensitively, using the
    // source spelling) and moves it to the newest position.
    let redefined = session
        .page_setups
        .import_from(&source, &["plot a4".into()], true)
        .expect("redefine replaces the existing row");
    assert_eq!(redefined.redefined, vec!["Plot A4".to_string()]);
    assert!(redefined.added.is_empty());
    let names: Vec<String> = session
        .page_setups
        .setups()
        .map(|setup| setup.name.clone())
        .collect();
    assert_eq!(names, vec!["Plot A3".to_string(), "Plot A4".to_string()]);

    // `*` selects the whole source in source save order.
    let all = session
        .page_setups
        .import_from(&source, &["*".into()], true)
        .expect("wildcard redefine import");
    assert_eq!(
        all.redefined,
        vec!["Plot A4".to_string(), "Plot A3".to_string()]
    );
    let names: Vec<String> = session
        .page_setups
        .setups()
        .map(|setup| setup.name.clone())
        .collect();
    assert_eq!(names, vec!["Plot A4".to_string(), "Plot A3".to_string()]);

    // Unknown, duplicate-in-request, mixed wildcard and empty source refusals
    // all leave the library unchanged.
    let snapshot = names.clone();
    for (source_rows, requested, expected) in [
        (
            source.clone(),
            vec!["Missing".to_string()],
            "pagesetupimport.unknown_name",
        ),
        (
            source.clone(),
            vec!["Plot A4".to_string(), "plot a4".to_string()],
            "pagesetupimport.duplicate_name",
        ),
        (
            source.clone(),
            vec!["*".to_string(), "Plot A4".to_string()],
            "pagesetupimport.wildcard_mixed",
        ),
        (
            Vec::new(),
            vec!["*".to_string()],
            "pagesetupimport.empty_source",
        ),
    ] {
        let error = session
            .page_setups
            .import_from(&source_rows, &requested, false)
            .expect_err(expected);
        let text = format!("{error:?}");
        assert!(text.contains(expected), "expected {expected}, got {text}");
        let current: Vec<String> = session
            .page_setups
            .setups()
            .map(|setup| setup.name.clone())
            .collect();
        assert_eq!(current, snapshot, "{expected} writes nothing");
    }
}

#[test]
pub(crate) fn pagesetup_import_refuses_capacity_without_dropping_the_oldest_entry() {
    let (mut app, mut session) = fixture(&[(1, "Sheet1")], true);
    let source = import_source(&["Overflow"]);
    let template = source[0].clone();
    for index in 0..crate::PAGE_SETUP_CAP {
        let mut row = template.clone();
        row.name = format!("Existing {index}");
        session.page_setups.save(row);
    }
    assert_eq!(session.page_setups.len(), crate::PAGE_SETUP_CAP);
    let error = session
        .page_setups
        .import_from(&source, &["Overflow".into()], false)
        .expect_err("a full library refuses a new import");
    let text = format!("{error:?}");
    assert!(text.contains("pagesetupimport.capacity"), "{text}");
    assert_eq!(session.page_setups.len(), crate::PAGE_SETUP_CAP);
    assert!(
        session.page_setups.resolve("Existing 0").is_some(),
        "the oldest entry is kept, never silently dropped"
    );
    assert!(session.page_setups.resolve("Overflow").is_none());
    let _ = (&mut app, &mut session);
}

#[test]
pub(crate) fn psetupin_import_payload_is_a_named_refusal_on_an_app_only_path() {
    let (mut app, mut session) = fixture(&[(1, "Sheet1")], true);
    let start = revision(&app);
    for payload in [
        LayoutPayload::PageSetupImportList {
            source: "/tmp/source.ymodel".into(),
        },
        LayoutPayload::PageSetupImport {
            source: "/tmp/source.ymodel".into(),
            names: vec!["Plot A4".into()],
            redefine: false,
        },
    ] {
        let error = refusal(app.execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::PageSetupIn),
                library(payload),
            ),
        ));
        assert!(error.contains("psetupin.host_required"), "{error}");
    }
    assert_eq!(revision(&app), start, "the refusal writes nothing");
    assert!(session.page_setups.is_empty());
}

#[test]
pub(crate) fn pagesetup_library_save_from_a_layout_without_a_record_captures_the_default_page() {
    let (mut app, mut session) = fixture(&[(1, "Sheet1")], false);
    let outcome = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::PageSetup),
                library(LayoutPayload::PageSetupSave {
                    name: "Default".into(),
                    layout: "Sheet1".into(),
                }),
            ),
        )
        .expect("save from a layout with no stored record");
    assert_eq!(codes(&outcome), vec!["pagesetup.saved"]);
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("documented default page"),
        "the report names the fallback instead of claiming a stored record: {}",
        outcome.diagnostics[0].message
    );
    let setup = session.page_setups.resolve("Default").expect("resolved");
    assert_eq!(setup.paper_width, 210.0);
    assert_eq!(setup.paper_height, 297.0);
}

#[test]
pub(crate) fn pagesetup_library_refuses_an_unknown_layout_and_a_bad_name() {
    let (mut app, mut session) = fixture(&[(1, "Sheet1")], true);
    let unknown = refusal(app.execute(
        &mut session,
        command(
            CommandId::Extended(ExtendedCommandId::PageSetup),
            library(LayoutPayload::PageSetupSave {
                name: "Plot".into(),
                layout: "Nope".into(),
            }),
        ),
    ));
    assert!(unknown.contains("layout.unknown"), "{unknown}");

    let empty = refusal(app.execute(
        &mut session,
        command(
            CommandId::Extended(ExtendedCommandId::PageSetup),
            library(LayoutPayload::PageSetupSave {
                name: "   ".into(),
                layout: "Sheet1".into(),
            }),
        ),
    ));
    assert!(empty.contains("pagesetup.name_empty"), "{empty}");
    assert!(session.page_setups.is_empty());
}

#[test]
pub(crate) fn pagesetup_library_renames_in_place_and_removes_entries() {
    let (mut app, mut session) = fixture(&[(1, "Sheet1")], true);
    for name in ["First", "Second"] {
        app.execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::PageSetup),
                library(LayoutPayload::PageSetupSave {
                    name: name.into(),
                    layout: "Sheet1".into(),
                }),
            ),
        )
        .expect("save");
    }
    let outcome = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::PageSetup),
                library(LayoutPayload::PageSetupRename {
                    old: "First".into(),
                    new: "First final".into(),
                }),
            ),
        )
        .expect("rename");
    assert_eq!(codes(&outcome), vec!["pagesetup.renamed"]);
    let names: Vec<String> = session
        .page_setups
        .setups()
        .map(|setup| setup.name.clone())
        .collect();
    assert_eq!(
        names,
        vec!["First final".to_string(), "Second".to_string()],
        "a rename preserves the position in save order"
    );

    let duplicate = refusal(app.execute(
        &mut session,
        command(
            CommandId::Extended(ExtendedCommandId::PageSetup),
            library(LayoutPayload::PageSetupRename {
                old: "Second".into(),
                new: "first final".into(),
            }),
        ),
    ));
    assert!(
        duplicate.contains("pagesetup.name_duplicate"),
        "{duplicate}"
    );

    let missing = refusal(app.execute(
        &mut session,
        command(
            CommandId::Extended(ExtendedCommandId::PageSetup),
            library(LayoutPayload::PageSetupRename {
                old: "missing".into(),
                new: "other".into(),
            }),
        ),
    ));
    assert!(missing.contains("pagesetup.unknown_name"), "{missing}");

    let outcome = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::PageSetup),
                library(LayoutPayload::PageSetupDelete {
                    name: "Second".into(),
                }),
            ),
        )
        .expect("delete");
    assert_eq!(codes(&outcome), vec!["pagesetup.deleted"]);
    assert_eq!(session.page_setups.len(), 1);

    let gone = refusal(app.execute(
        &mut session,
        command(
            CommandId::Extended(ExtendedCommandId::PageSetup),
            library(LayoutPayload::PageSetupDelete {
                name: "Second".into(),
            }),
        ),
    ));
    assert!(gone.contains("pagesetup.unknown_name"), "{gone}");
}
