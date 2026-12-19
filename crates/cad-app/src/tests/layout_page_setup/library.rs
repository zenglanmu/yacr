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
