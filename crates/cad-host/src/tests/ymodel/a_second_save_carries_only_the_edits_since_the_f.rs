#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn a_second_save_carries_only_the_edits_since_the_first_one() {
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
    assert!(
        core.controller.borrow().dirty_scope().is_empty(),
        "a freshly opened document has nothing outstanding"
    );

    // First edit, then save.
    core.controller
        .borrow_mut()
        .create_line(p(0.0, 5.0), p(5.0, 5.0))
        .expect("first edit");
    core.request_save().expect("first save");
    assert!(
        core.controller.borrow().dirty_scope().is_empty(),
        "the scope is empty right after a durable save"
    );

    // Second edit: the accumulated set must be exactly this commit's scope, not
    // a union with the first (already saved) edit.
    let second = core
        .controller
        .borrow_mut()
        .create_line(p(0.0, 7.0), p(7.0, 7.0))
        .expect("second edit");
    let second_scope = second
        .changes
        .as_ref()
        .expect("a committed edit publishes its change set")
        .scope
        .clone();
    assert!(!second_scope.is_empty(), "the second edit is real");
    {
        let controller = core.controller.borrow();
        assert_eq!(
            controller.dirty_scope(),
            &second_scope,
            "only the second edit's scope is accumulated"
        );
    }
    core.request_save().expect("second save");
    assert!(
        core.controller.borrow().dirty_scope().is_empty(),
        "the second save clears it again"
    );

    let writes = archive.writes.lock().unwrap();
    assert_eq!(writes.len(), 2);
    assert_eq!(
        writes[1].dirty, second_scope,
        "the second write is narrowed by the second edit's scope only"
    );
}
#[test]
pub(crate) fn a_save_stamps_document_times_and_a_reopen_preserves_them() {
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
    assert_eq!(
        core.controller
            .borrow()
            .drawing()
            .expect("drawing")
            .document_times(),
        cad_db::DocumentTimes::default(),
        "the pre-timestamp archive stores no instants"
    );

    core.request_save().expect("first save");
    let stored = core
        .controller
        .borrow()
        .drawing()
        .expect("drawing")
        .document_times();
    assert!(
        stored.created_at.is_some(),
        "the first save stamps creation"
    );
    assert_eq!(
        stored.updated_at, stored.created_at,
        "the first save is both creation and last update"
    );
    let saved = archive
        .saved
        .lock()
        .unwrap()
        .clone()
        .expect("the save encoded a snapshot");
    assert_eq!(
        saved.header.variables["document_times"],
        serde_json::json!({
            "created_at": stored.created_at,
            "updated_at": stored.updated_at,
        }),
        "the written bytes carry the same instants as the live document"
    );

    let reopened_files = Rc::new(YmodelFiles::default());
    let reopened = core_with(reopened_files.clone());
    let saved_revision = saved.revision;
    let reopen_archive = Arc::new(FakeArchive::new(LoadedArchive {
        snapshot: saved,
        manifest: manifest(saved_revision),
    }));
    open_ymodel(&reopened, reopen_archive, b"SAVED").expect("reopen");
    assert_eq!(
        reopened
            .controller
            .borrow()
            .drawing()
            .expect("drawing")
            .document_times(),
        stored,
        "the opened document reports the instants the archive carried"
    );
}
#[test]
pub(crate) fn a_layer_rename_marks_the_layers_table_and_survives_a_save_and_reopen() {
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

    // A layer write path publishes an **empty** change list (no entity rows) and
    // only its scope says which table went stale.
    let (document_id, viewport_id) = {
        let controller = core.controller.borrow();
        (controller.document_id, controller.viewport_id)
    };
    core.controller
        .borrow_mut()
        .execute(Command {
            schema_version: 1,
            id: CommandId::RenameLayer,
            document: document_id,
            viewport: viewport_id,
            payload: CommandPayload::RenameLayer {
                layer: "0".into(),
                name: "WALLS".into(),
            },
        })
        .expect("the rename applies");
    assert!(
        core.controller
            .borrow()
            .dirty_scope()
            .tables
            .contains(&cad_db::TableKind::Layers),
        "a layer rename must dirty the layer table even with no entity changes"
    );

    let renamed_revision = {
        let controller = core.controller.borrow();
        let revision = controller.drawing().expect("drawing").revision();
        assert!(revision.0 > opened_revision.0, "the rename is a revision");
        revision
    };
    core.request_save().expect("save");
    {
        let writes = archive.writes.lock().unwrap();
        assert_eq!(writes.len(), 1);
        assert_eq!(writes[0].snapshot_revision, renamed_revision);
        assert!(
            writes[0].dirty.tables.contains(&cad_db::TableKind::Layers),
            "the layer table is named in the encoded dirty set"
        );
    }

    // Reopen the file the save just wrote: the renamed table row is there.
    let reopened = b"FAKE-YMODEL-BYTE-STREAM".to_vec();
    open_ymodel(&core, archive.clone(), &reopened).expect("reopen");
    let controller = core.controller.borrow();
    let drawing = controller.drawing().expect("reopened drawing");
    assert!(
        drawing.layers().any(|layer| layer.name == "WALLS"),
        "the renamed layer survived the save/reopen round trip"
    );
    assert!(
        !drawing.layers().any(|layer| layer.name == "0"),
        "the old name is gone from the reopened document"
    );
    assert!(
        controller.dirty_scope().is_empty(),
        "reopening starts with no accumulated scope"
    );
}
#[test]
pub(crate) fn opening_a_document_clears_the_accumulated_scope() {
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
    open_ymodel(&core, archive, &bytes).expect("open");
    core.controller
        .borrow_mut()
        .create_line(p(0.0, 2.0), p(2.0, 2.0))
        .expect("edit");
    assert!(
        !core.controller.borrow().dirty_scope().is_empty(),
        "the edit accumulated a scope"
    );

    // The scope described the replaced content; a New must not carry it over.
    core.controller
        .borrow_mut()
        .new_blank_document()
        .expect("a blank document replaces the edited one");
    assert!(
        core.controller.borrow().dirty_scope().is_empty(),
        "New starts with no accumulated scope"
    );
}
#[test]
pub(crate) fn a_save_as_keeps_the_source_archive_and_the_accumulated_scope() {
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
    let created = core
        .controller
        .borrow_mut()
        .create_line(p(0.0, 3.0), p(3.0, 3.0))
        .expect("edit");
    let new_entity = created.objects.first().expect("the new entity id").0;

    // Save As: a different, not-yet-existing target. The platform would hand this
    // back from the picker; the fake returns it instead of the source.
    let copy = FileTarget {
        display_name: "copy.ymodel".to_string(),
        opaque: "/tmp/copy.ymodel".to_string(),
    };
    *files.save_as.borrow_mut() = Some(copy.clone());
    core.request_save()
        .expect("the Save As runs inside the gesture");

    let writes = archive.writes.lock().unwrap();
    assert_eq!(writes.len(), 1);
    assert_eq!(
        writes[0].previous.as_deref(),
        Some(bytes.as_slice()),
        "a Save As carries the document's own archive, never the destination's"
    );
    assert!(
        !writes[0].dirty.is_empty(),
        "the accumulated scope travels with the Save As"
    );
    assert!(
        writes[0]
            .dirty
            .touches_shard(ModelKey::ModelSpace, Shard::of(new_entity)),
        "the edit's shard is in the dirty set, got {:?}",
        writes[0].dirty
    );
    drop(writes);

    let written = files.written.borrow();
    assert_eq!(written.len(), 1, "one file written");
    assert_eq!(
        written[0].0, "copy.ymodel",
        "the Save As target was written"
    );
    drop(written);

    let controller = core.controller.borrow();
    assert!(
        controller.dirty_scope().is_empty(),
        "the Save As is durable, so the scope is cleared"
    );
    assert_eq!(
        controller
            .persistence()
            .expect("persistence")
            .archive_bytes
            .as_deref(),
        Some(b"FAKE-YMODEL-BYTE-STREAM".as_slice()),
        "the saved bytes become the next base"
    );
}
#[test]
pub(crate) fn a_native_save_refuses_an_externally_modified_target() {
    let files = Rc::new(YmodelFiles::default());
    let core = core_with(files.clone());
    let (snapshot, bytes) = archived_document();
    let opened_revision = snapshot.revision;
    files
        .disk
        .borrow_mut()
        .insert(YMODEL_PATH.to_string(), bytes.clone());
    let archive = Arc::new(FakeArchive::new(LoadedArchive {
        snapshot: snapshot.clone(),
        manifest: manifest(opened_revision),
    }));
    open_ymodel(&core, archive.clone(), &bytes).expect("open");
    core.controller
        .borrow_mut()
        .create_line(p(0.0, 1.0), p(1.0, 1.0))
        .expect("edit");

    // Somebody else wrote the file between open and save.
    let external = b"SOMEONE-ELSE-WROTE-THIS".to_vec();
    files
        .disk
        .borrow_mut()
        .insert(YMODEL_PATH.to_string(), external.clone());

    core.request_save()
        .expect("the save funnel grades a status");

    assert!(
        archive.writes.lock().unwrap().is_empty(),
        "a conflicting save must not even encode"
    );
    assert!(
        files.written.borrow().is_empty(),
        "a conflicting save must not write the target"
    );
    assert_eq!(
        files.disk.borrow().get(YMODEL_PATH),
        Some(&external),
        "the externally modified file is left alone"
    );
    let status = core.last_status().expect("a graded status");
    let (key, args) = catalog(&status);
    assert_eq!(key, "save.export_failed");
    assert!(
        args.get("reason")
            .is_some_and(|reason| reason.contains("ymodel.conflict")),
        "the conflict marker is the reason, got {:?}",
        args.get("reason")
    );
    assert!(
        core.controller.borrow().is_dirty(),
        "a refused save leaves the document dirty"
    );
}
