#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn save_is_always_the_native_archive_whatever_the_source_was() {
    // ADR-0041 D1: SAVE no longer switches purpose on the source extension. Every
    // document saves to `SaveYmodel` as `<stem>.ymodel`; the lossy formats moved
    // to EXPORT. Each case carries an archive, because without one SAVE refuses
    // before opening a picker (see the next test).
    let with_archive = |files: Rc<YmodelFiles>| {
        let core = core_with(files);
        let (snapshot, _) = archived_document();
        let revision = snapshot.revision;
        core.set_document_archive(Some(Arc::new(FakeArchive::new(LoadedArchive {
            snapshot,
            manifest: manifest(revision),
        }))));
        core
    };

    for (source, expected_name) in [
        (Some("/tmp/plan.dwg"), "plan.ymodel"),
        (Some("/tmp/plan.dxf"), "plan.ymodel"),
        (Some(YMODEL_PATH), "plan.ymodel"),
        (None, "yacr-demo.ymodel"),
    ] {
        let files = Rc::new(YmodelFiles::default());
        let core = with_archive(files.clone());
        if let Some(source) = source {
            *core.source_target.borrow_mut() = Some(FileTarget::from_path(source));
        }
        core.request_save()
            .expect("the native save opens its picker");
        let saves = files.saves.borrow();
        assert_eq!(saves.len(), 1, "{source:?}: exactly one picker call");
        assert_eq!(saves[0].0, SavePurpose::SaveYmodel, "{source:?}: purpose");
        assert_eq!(saves[0].1, expected_name, "{source:?}: suggested name");
    }
}
#[test]
pub(crate) fn a_ymodel_save_without_an_archive_refuses_by_name() {
    // ADR-0041 D1 + the carrier rule: with SAVE bound to the native archive, a
    // carrier that has none (Web, Android, Windows, macOS) must refuse with the
    // stable marker **before** opening a picker — never silently export another
    // format. This is the shared contract those carriers inherit.
    let files = Rc::new(YmodelFiles::default());
    let core = core_with(files.clone());
    *core.source_target.borrow_mut() = Some(target());

    let error = core
        .request_save()
        .expect_err("no archive means SAVE refuses, not a fallback export");
    assert_eq!(
        crate::policy::UNSUPPORTED_YMODEL,
        "unsupported-runtime: ymodel"
    );
    assert!(
        matches!(&error, CadError::Unsupported(reason) if reason.as_str() == "unsupported-runtime: ymodel"),
        "the refusal is the stable marker: {error:?}"
    );
    assert!(
        files.saves.borrow().is_empty(),
        "no picker is opened for a save that cannot be written"
    );
    assert!(files.written.borrow().is_empty(), "nothing is written");
    let status = core.last_status().expect("status");
    let (key, args) = catalog(&status);
    assert_eq!(key, "save.export_failed");
    assert_eq!(
        args.get("reason").map(String::as_str),
        Some("unsupported-runtime: ymodel")
    );
}
#[test]
pub(crate) fn import_report_and_source_rows_survive_a_save_and_reopen() {
    // ADR-0037 D11/D14: `tables/compat.json` and `tables/sources.json` are
    // host-owned document metadata. They must travel with the archive and come
    // back on the installed document, exactly like the database tables do.
    let files = Rc::new(YmodelFiles::default());
    let core = core_with(files.clone());
    let (snapshot, bytes) = archived_document();
    let opened_revision = snapshot.revision;
    files
        .disk
        .borrow_mut()
        .insert(YMODEL_PATH.to_string(), bytes.clone());
    let archive = Arc::new(FakeArchive::new(LoadedArchive {
        snapshot,
        manifest: manifest(opened_revision),
    }));
    open_ymodel(&core, archive.clone(), &bytes).expect("open");

    let compat = serde_json::json!({
        "connector": "dxf",
        "direction": "import",
        "level": "L1",
        "counts": null,
        "completeness": {"kind": "partial", "reasons": ["spline flags dropped"]},
        "capabilities": [],
        "entries": [],
    });
    let source = serde_json::json!({
        "source_id": "uuid:0",
        "identifier": "plan.dxf",
        "kind": "drawing",
        "checksum": null,
        "retained": false,
        "connector": "dxf",
        "open_revision": null,
    });
    {
        let mut controller = core.controller.borrow_mut();
        let document_id = controller.document_id;
        let document = controller
            .application
            .workspace
            .documents
            .get_mut(&document_id)
            .expect("the opened document");
        document.compat = vec![compat.clone()];
        document.sources = vec![source.clone()];
    }

    core.request_save().expect("save");

    // The snapshot the archive was asked to encode carries both rows.
    let saved = archive
        .saved
        .lock()
        .unwrap()
        .clone()
        .expect("the write captured a snapshot");
    assert_eq!(
        saved.tables.get(cad_db::TableKind::Compat),
        Some(&[compat.clone()][..])
    );
    assert_eq!(
        saved.tables.get(cad_db::TableKind::Sources),
        Some(&[source.clone()][..])
    );

    // Reopen the bytes the save just wrote: the rows are installed on the new
    // document (they never enter `cad-db`).
    let reopened = b"FAKE-YMODEL-BYTE-STREAM".to_vec();
    open_ymodel(&core, archive, &reopened).expect("reopen");
    let controller = core.controller.borrow();
    let document = controller
        .application
        .workspace
        .documents
        .get(&controller.document_id)
        .expect("the reopened document");
    assert_eq!(document.compat, vec![compat]);
    assert_eq!(document.sources, vec![source]);
    assert_eq!(
        document.drawing.entity_count(),
        1,
        "the database content is unaffected by the metadata tables"
    );
}
