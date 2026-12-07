#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn a_resolvable_font_is_embedded_and_a_missing_one_is_reported_without_failing_the_save()
{
    let (core, archive, files, scratch) = saving_core("one", &[FONT_NAME, MISSING_NAME], true);
    write_font(scratch.path(), FONT_NAME, FONT_BYTES);

    core.request_save()
        .expect("the save succeeds despite the miss");

    let writes = archive.writes();
    assert_eq!(writes.len(), 1, "the file was written");
    assert_eq!(files.written.borrow().len(), 1);
    let resources = &writes[0].resources;
    assert_eq!(resources.len(), 1, "exactly the one readable font");
    let ((kind, key), bytes) = resources.iter().next().expect("one entry");
    assert_eq!(*kind, cad_domain::BundledKind::Font);
    assert_eq!(bytes.as_ref(), FONT_BYTES);
    // D1: the key's stem is the first 32 hex of the payload's SHA-256.
    let expected = format!(
        "{}.ttf",
        &crate::sha256_hex(FONT_BYTES)[..cad_domain::resource::RESOURCE_KEY_HEX_LEN]
    );
    assert_eq!(key, &expected, "content-addressed key");
    assert!(cad_domain::is_valid_bundled_key(*kind, key));
    assert_eq!(
        writes[0]
            .resource_names
            .get(&(*kind, key.clone()))
            .map(String::as_str),
        Some(FONT_NAME),
        "the row carries the logical reference verbatim"
    );
    assert_eq!(
        writes[0]
            .resource_sources
            .get(&(*kind, key.clone()))
            .and_then(|source| source.as_deref()),
        Some(scratch.path().join(FONT_NAME).to_string_lossy().as_ref()),
        "the collection path is recorded for diagnostics"
    );
    assert_eq!(
        writes[0].tables.get(TableKind::Resources).map(<[_]>::len),
        Some(1),
        "one mapping row"
    );
    assert!(writes[0].header.embed_resources, "the document opted in");

    let Some(StatusMessage::ExternalText(text)) = core.last_status() else {
        panic!(
            "a save that embedded resources reports them: {:?}",
            core.last_status()
        );
    };
    assert!(text.contains("embedded=1"), "{text}");
    assert!(
        text.contains(&format!("bytes={}", FONT_BYTES.len())),
        "{text}"
    );
    assert!(
        text.contains(&format!("skip={MISSING_NAME}:resource.unavailable")),
        "the miss is named with its marker: {text}"
    );
    assert!(text.contains("path=plan.ymodel"), "{text}");
}

// ---------------------------------------------------------------------------
// C1 (c): the budget skips one entry and the save still succeeds.
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn an_over_budget_entry_is_skipped_and_reported_while_the_rest_saves() {
    let (core, archive, files, scratch) = saving_core("budget", &[FONT_NAME, MISSING_NAME], true);
    write_font(scratch.path(), FONT_NAME, FONT_BYTES);
    // A sparse file just over the per-entry cap: `set_len` never writes 32 MiB.
    let huge = std::fs::File::create(scratch.path().join(MISSING_NAME)).expect("sparse file");
    huge.set_len(crate::save::RESOURCE_BUDGET_ENTRY_BYTES + 1)
        .expect("set_len");
    drop(huge);

    core.request_save()
        .expect("an over-budget entry must not fail the save");

    assert_eq!(files.written.borrow().len(), 1, "the file was written");
    let writes = archive.writes();
    assert_eq!(writes[0].resources.len(), 1, "the small font still travels");
    let Some(StatusMessage::ExternalText(text)) = core.last_status() else {
        panic!("expected the resource report, got {:?}", core.last_status());
    };
    assert!(
        text.contains(&format!("skip={MISSING_NAME}:resource.budget.entry")),
        "{text}"
    );
}

// ---------------------------------------------------------------------------
// C1 (e): content addressing makes the second save a no-op.
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn a_second_save_does_not_advance_the_revision_again() {
    let (core, archive, files, scratch) = saving_core("idempotent", &[FONT_NAME], true);
    write_font(scratch.path(), FONT_NAME, FONT_BYTES);

    core.request_save().expect("first save");
    let after_first = {
        let controller = core.controller.borrow();
        let revision = controller.drawing().expect("drawing").revision();
        assert_eq!(
            controller
                .persistence()
                .expect("persistence")
                .saved_revision,
            revision,
            "the first save recorded the revision that embedded the font"
        );
        revision
    };

    core.request_save().expect("second save");

    let writes = archive.writes();
    assert_eq!(writes.len(), 2);
    assert_eq!(
        writes[1].revision, after_first,
        "the second save did not bump the revision for an already-present key"
    );
    assert_eq!(
        core.controller
            .borrow()
            .drawing()
            .expect("drawing")
            .revision(),
        after_first
    );
    assert_eq!(writes[1].resources.len(), 1, "the resource is still there");
    assert_eq!(
        writes[0], writes[1],
        "an unchanged document re-encodes to the same snapshot"
    );
    assert!(
        !archive.scopes()[1].tables.contains(&TableKind::Resources),
        "nothing rewrote the mapping table: the store can copy it through"
    );
    // The document is the authority: once the font is embedded, deleting the host
    // file must not make the preview (or the next save) claim it is missing.
    std::fs::remove_file(scratch.path().join(FONT_NAME)).expect("remove the source font");
    let preview = core.ymodel_resource_preview().expect("archive installed");
    let row = preview
        .entries
        .iter()
        .find(|candidate| candidate.name == FONT_NAME)
        .expect("the referenced font is listed");
    assert!(row.found(), "the bytes live in the document, not the file");
    assert!(row.embedded);
    assert_eq!(row.size, FONT_BYTES.len() as u64);
    core.request_save().expect("third save");
    let writes = archive.writes();
    assert_eq!(
        writes[2].resources.len(),
        1,
        "the embedded font survives a missing host file"
    );
    assert_eq!(
        files.written.borrow().len(),
        3,
        "every save (two, plus the one after the source file was removed) wrote"
    );
}

// ---------------------------------------------------------------------------
// C3: the preview is read-only.
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn the_preview_resolves_candidates_and_mutates_nothing() {
    let (core, archive, _files, scratch) = saving_core("preview", &[FONT_NAME, MISSING_NAME], true);
    write_font(scratch.path(), FONT_NAME, FONT_BYTES);
    // A resource this build cannot name stays a miss instead of a guess (D1).
    write_font(scratch.path(), "notes.txt", b"not a font");
    // Replacing the document drops the flag with the old document, so it is set
    // again here (D3: the flag is a document property, not a host preference).
    install(
        &core,
        font_document(&[FONT_NAME, MISSING_NAME, "notes.txt"]),
    );
    core.set_embed_resources(true).expect("policy write");

    // State *before* the read: the policy write above is a real edit, so the
    // "no side effect" claim is that the preview changes none of it.
    let (revision, scope, writes_before) = {
        let controller = core.controller.borrow();
        (
            controller.drawing().expect("drawing").revision(),
            controller.dirty_scope().clone(),
            archive.writes().len(),
        )
    };

    let preview = core
        .ymodel_resource_preview()
        .expect("the archive is installed");
    assert!(preview.policy, "the document opted in");
    assert_eq!(preview.entries.len(), 3, "one row per referenced name");
    let by_name = |name: &str| {
        preview
            .entries
            .iter()
            .find(|candidate| candidate.name == name)
            .unwrap_or_else(|| panic!("{name} is listed"))
    };
    let found = by_name(FONT_NAME);
    assert!(found.found(), "the readable font is a hit");
    assert_eq!(found.size, FONT_BYTES.len() as u64);
    assert!(found.source.is_some(), "the row says where to read it");
    let missing = by_name(MISSING_NAME);
    assert!(!missing.found());
    assert_eq!(missing.size, 0);
    assert_eq!(missing.reason, Some("resource.unavailable"));
    let unsupported = by_name("notes.txt");
    assert!(
        !unsupported.found(),
        "an unnameable extension is not embeddable"
    );
    assert_eq!(unsupported.reason, Some("resource.unsupported_kind"));

    // Side-effect free: no revision, no scope change, no archive write — even
    // when the preview is read twice.
    let _again = core.ymodel_resource_preview().expect("second read");
    let controller = core.controller.borrow();
    assert_eq!(controller.drawing().expect("drawing").revision(), revision);
    assert_eq!(controller.dirty_scope(), &scope);
    drop(controller);
    assert_eq!(
        archive.writes().len(),
        writes_before,
        "the preview never encodes"
    );
}
#[test]
pub(crate) fn the_preview_refuses_on_a_carrier_without_an_archive() {
    let scratch = Scratch::new("no-archive");
    let core = resources_core(
        Rc::new(ResourceFiles::default()),
        Some(scratch.path().to_path_buf()),
    );
    install(&core, font_document(&[FONT_NAME]));
    let error = core
        .ymodel_resource_preview()
        .expect_err("no archive means no ymodel file to describe");
    assert_eq!(error_text(&error), "unsupported-runtime: ymodel");
    assert_eq!(
        error_text(&core.set_embed_resources(true).expect_err("no archive")),
        "unsupported-runtime: ymodel",
        "the setter refuses too instead of storing an unpersistable flag"
    );
}

// ---------------------------------------------------------------------------
// C4: the recovery snapshot never packs resources.
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn a_recovery_snapshot_drops_the_documents_resources_and_says_so() {
    let (mut core, archive, _files, scratch) = saving_core("recovery", &[FONT_NAME], true);
    write_font(scratch.path(), FONT_NAME, FONT_BYTES);
    core.request_save().expect("save embeds the font");
    assert_eq!(
        archive
            .writes()
            .last()
            .map(|snapshot| snapshot.resources.len()),
        Some(1),
        "the saved document really carries the resource"
    );

    let store = Arc::new(QuietPersistence::default());
    core.set_persistence(Some(store.clone()));
    core.controller
        .borrow_mut()
        .create_line(p(0.0, 5.0), p(5.0, 5.0))
        .expect("edit makes the document dirty");
    assert!(core.controller.borrow().is_dirty());

    // A deterministic clock: the first tick arms the interval, the second is due.
    let now = Rc::new(Cell::new(0_u64));
    let clock = now.clone();
    let base = std::time::Instant::now();
    core.set_recovery_clock_for_test(Rc::new(move || {
        base + std::time::Duration::from_millis(clock.get())
    }));
    core.tick_recovery();
    now.set(RECOVERY_INTERVAL.as_millis() as u64);
    drive_recovery_until(&core, || store.saved.lock().unwrap().len() == 1);

    assert_eq!(store.saved.lock().unwrap().len(), 1, "one snapshot written");
    let encoded = archive.writes();
    let recovery = encoded.last().expect("the recovery encode");
    assert!(
        recovery.resources.is_empty(),
        "a recovery snapshot carries no resource payloads (D11)"
    );
    assert!(recovery.resource_names.is_empty() && recovery.resource_sources.is_empty());
    assert!(
        recovery.tables.get(TableKind::Resources).is_none(),
        "and no mapping table, which would name entries the archive lacks"
    );
    assert!(!recovery.header.embed_resources, "the flag is cleared too");

    let Some(StatusMessage::ExternalText(text)) = core.last_status() else {
        panic!("the omission is surfaced, got {:?}", core.last_status());
    };
    assert!(
        text.starts_with(cad_domain::ymodel::markers::RECOVERY_RESOURCES_OMITTED),
        "{text}"
    );

    // Latched: a second snapshot in the same document does not repeat the line.
    core.set_external_status("reset").expect("status");
    now.set(2 * RECOVERY_INTERVAL.as_millis() as u64);
    drive_recovery_until(&core, || store.saved.lock().unwrap().len() == 2);
    assert_eq!(store.saved.lock().unwrap().len(), 2, "a second snapshot");
    assert!(matches!(
        core.last_status(),
        Some(StatusMessage::ExternalText(text)) if text == "reset"
    ));
}
