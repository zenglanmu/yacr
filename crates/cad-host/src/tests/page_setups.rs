//! The named page-setup library: the host read and the save → reopen round trip.
//!
//! The store is session state that the `.ymodel` header carries
//! (`document.json` → `variables.page_setups`), so these contracts run through
//! the real command funnel, the real archive encode/decode and the real read
//! seam — never through a stubbed store.

use super::*;
use cad_app::{ExtendedCommandId, LayoutPayload};
use cad_platform::LoadedArchive;

use super::ymodel as ymodel_tests;

fn library_command(payload: LayoutPayload) -> (CommandId, CommandPayload) {
    (
        CommandId::Extended(ExtendedCommandId::PageSetup),
        CommandPayload::Layout(Box::new(payload)),
    )
}

fn core_with_open_document() -> (HostCore, Arc<ymodel_tests::FakeArchive>, Vec<u8>) {
    let files = Rc::new(ymodel_tests::YmodelFiles::default());
    let core = ymodel_tests::core_with(files.clone());
    let (snapshot, bytes) = ymodel_tests::archived_document();
    files
        .disk
        .borrow_mut()
        .insert(ymodel_tests::YMODEL_PATH.to_string(), bytes.clone());
    let archive = Arc::new(ymodel_tests::FakeArchive::new(LoadedArchive {
        snapshot: snapshot.clone(),
        manifest: ymodel_tests::manifest(snapshot.revision),
    }));
    ymodel_tests::open_ymodel(&core, archive.clone(), &bytes).expect("open");
    (core, archive, bytes)
}

/// Create one paper layout through the real command funnel and return its name.
///
/// The demo/blank drawing is model-only, and a page setup belongs to a paper
/// layout, so every contract below starts from a layout this build really
/// created (`LAYOUT NEW`), never from a hand-built table row.
fn create_layout(core: &HostCore, name: &str) -> String {
    run_controller_command(
        core,
        CommandId::Layout,
        CommandPayload::Layout(Box::new(LayoutPayload::New {
            name: name.to_string(),
        })),
    );
    name.to_string()
}

#[test]
fn page_setups_lists_saved_entries_and_the_store_cap() {
    let core = core();
    let layout = create_layout(&core, "Sheet1");
    let (id, payload) = library_command(LayoutPayload::PageSetupSave {
        name: "Plot A4".into(),
        layout,
    });
    run_controller_command(&core, id, payload);

    let list = core.page_setups();
    assert_eq!(list.cap, 32);
    assert_eq!(list.setups.len(), 1);
    let row = &list.setups[0];
    assert_eq!(row.name, "Plot A4");
    assert!(
        !row.paper_size_name.is_empty(),
        "the captured paper name is real stored data: {row:?}"
    );
    assert!(row.paper_width > 0.0 && row.paper_height > 0.0, "{row:?}");
    assert!(
        row.scale_numerator > 0.0 && row.scale_denominator > 0.0,
        "{row:?}"
    );
    assert!(
        ["mm", "in", "px"].contains(&row.paper_units.as_str()),
        "the paper unit is one of the stored tokens: {row:?}"
    );
    assert!(
        ["layout", "extents", "limits", "view", "window", "display"]
            .contains(&row.plot_type.as_str()),
        "the plot area is one of the stored tokens: {row:?}"
    );
    assert!(
        [0, 90, 180, 270].contains(&i32::from(row.rotation)),
        "the rotation is one of the four quarter turns: {row:?}"
    );
}

#[test]
fn no_document_answers_an_empty_library_with_the_real_cap() {
    let mut options = options();
    options.document_at_start = StartDocument::Empty;
    let core = HostCore::new(
        options,
        HostPlatform {
            files: Rc::new(FakeFiles::default()),
            config_store: Rc::new(FakeConfig),
            surface: Rc::new(FakeSurface),
            resources: Rc::new(UnsupportedResources),
            capabilities: capabilities(false),
        },
        RenderSessionHandle::default(),
    )
    .expect("empty host core");
    let list = core.page_setups();
    assert_eq!(list.cap, 32);
    assert!(list.setups.is_empty());
}

#[test]
fn page_setups_survive_save_and_reopen() {
    let (core, archive, bytes) = core_with_open_document();
    assert!(
        !core.controller.borrow().is_dirty(),
        "an archive with no page_setups block opens clean: the opt-in default is the baseline"
    );
    assert!(core.page_setups().setups.is_empty());
    let layout = create_layout(&core, "Sheet1");

    // The real command funnel: `PAGESETUP SAVE` writes no entity or table row,
    // so the dirty mark can only come from the header-only path.
    let (id, payload) = library_command(LayoutPayload::PageSetupSave {
        name: "Plot A4".into(),
        layout,
    });
    run_controller_command(&core, id, payload);
    assert!(
        core.controller.borrow().is_dirty(),
        "saving a named page setup dirties the drawing"
    );
    core.request_save().expect("native save");
    assert!(
        !core.controller.borrow().is_dirty(),
        "a durable save clears dirty"
    );

    let written = archive
        .saved
        .lock()
        .unwrap()
        .clone()
        .expect("the save encoded a snapshot");
    let rows = written
        .header
        .variables
        .as_object()
        .expect("variables object")
        .get("page_setups")
        .and_then(serde_json::Value::as_array)
        .expect("page_setups block written");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["name"], serde_json::Value::from("Plot A4"));
    assert!(
        rows[0]["paper"].is_string(),
        "the row carries the stored paper name: {rows:?}"
    );

    // A fresh host reopens the same archive with the library restored.
    let reopened = ymodel_tests::core_with(Rc::new(ymodel_tests::YmodelFiles::default()));
    ymodel_tests::open_ymodel(&reopened, archive, &bytes).expect("reopen");
    let list = reopened.page_setups();
    assert_eq!(list.setups.len(), 1);
    assert_eq!(list.setups[0].name, "Plot A4");
    assert_eq!(
        list.setups[0].paper_size_name,
        rows[0]["paper"].as_str().expect("stored paper name")
    );
    assert!(
        !reopened.controller.borrow().is_dirty(),
        "the reopened document is clean against its own baseline"
    );
}

#[test]
fn a_new_blank_document_clears_the_page_setups() {
    let core = core();
    let layout = create_layout(&core, "Sheet1");
    let (id, payload) = library_command(LayoutPayload::PageSetupSave {
        name: "Plot A4".into(),
        layout,
    });
    run_controller_command(&core, id, payload);
    assert_eq!(core.page_setups().setups.len(), 1);

    // `NEW` with a document open is host-owned (the platform file), so the
    // contract closes first and then creates the blank drawing — the same pair
    // the start page drives.
    core.command(CommandId::CloseDrawing, CommandPayload::None)
        .expect("CLOSE is admitted through the host funnel");
    assert!(
        core.controller.borrow().drawing().is_none(),
        "CLOSE drops the document"
    );
    core.command(CommandId::NewDrawing, CommandPayload::None)
        .expect("NEW is admitted with no document open");
    assert!(
        core.controller.borrow().drawing().is_some(),
        "NEW installs the blank drawing"
    );
    assert!(
        core.page_setups().setups.is_empty(),
        "NEW builds a fresh session and never inherits the previous library"
    );
}

#[test]
fn rename_and_delete_are_real_store_edits() {
    let core = core();
    let layout = create_layout(&core, "Sheet1");
    for name in ["Plot A4", "Plot A3"] {
        let (id, payload) = library_command(LayoutPayload::PageSetupSave {
            name: name.into(),
            layout: layout.clone(),
        });
        run_controller_command(&core, id, payload);
    }
    let (id, payload) = library_command(LayoutPayload::PageSetupRename {
        old: "Plot A4".into(),
        new: "Plot A4 final".into(),
    });
    run_controller_command(&core, id, payload);
    let names: Vec<String> = core
        .page_setups()
        .setups
        .iter()
        .map(|row| row.name.clone())
        .collect();
    assert_eq!(
        names,
        vec!["Plot A4 final".to_string(), "Plot A3".to_string()]
    );

    let (id, payload) = library_command(LayoutPayload::PageSetupDelete {
        name: "Plot A3".into(),
    });
    run_controller_command(&core, id, payload);
    let names: Vec<String> = core
        .page_setups()
        .setups
        .iter()
        .map(|row| row.name.clone())
        .collect();
    assert_eq!(names, vec!["Plot A4 final".to_string()]);

    // An unknown delete is a named refusal, not a silent no-op.
    let (id, payload) = library_command(LayoutPayload::PageSetupDelete {
        name: "missing".into(),
    });
    let error = core
        .command(id, payload)
        .expect_err("deleting an unknown page setup is refused")
        .to_string();
    assert!(error.contains("pagesetup.unknown_name"), "{error}");
}
