#![allow(unused_imports, unused_macros)]
use super::*;

/// The document's in-memory compatibility table (`Document.compat`).
///
/// Save As appends the export report after a durable write; the next `.ymodel`
/// save persists these rows. Read through the same public fields the ymodel
/// tests use.
pub(crate) fn document_compat(core: &HostCore) -> Vec<serde_json::Value> {
    let controller = core.controller.borrow();
    controller
        .application
        .workspace
        .documents
        .get(&controller.document_id)
        .map(|document| document.compat.clone())
        .unwrap_or_default()
}

// --- file contracts: open/save/plot -----------------------------------------
#[test]
pub(crate) fn a_synchronous_export_completes_inside_the_gesture() {
    let files = Rc::new(SyncSaveFiles::default());
    let core = core_with_caps(files.clone(), capabilities(false));
    // A document opened from a `.dxf`: SAVE would be the native archive, so the
    // lossy DXF write is the explicit EXPORT command now (ADR-0041 D1/D2).
    *core.source_target.borrow_mut() = Some(FileTarget::from_path("/tmp/plan.dxf"));
    // EXPORT: the synchronous platform synthesizes the target in `begin_save`, so
    // the export must run inside the gesture.
    core.request_export().unwrap();
    assert!(
        !core.save_pending.get(),
        "the synchronous target is drained"
    );
    assert!(
        core.pending_save.borrow().is_none(),
        "a completed save leaves no pending interaction"
    );
    let written = files.written.borrow();
    assert_eq!(written.len(), 1, "exactly one file is written");
    assert!(
        written[0].0.ends_with(".dxf"),
        "the export names a .dxf target: {}",
        written[0].0
    );
    assert!(
        written[0].1.windows(7).any(|window| window == b"SECTION"),
        "the written save is an ASCII DXF document"
    );
    let status = core.last_status().expect("the export grades a status");
    let (key, args) = catalog(&status);
    assert_eq!(key, "save.exported");
    assert_eq!(args.get("path"), Some(&written[0].0));
    drop(written);

    // Plot on a document with no paper layout: the funnel still completes in the
    // gesture and grades the explicit no-layout failure, never picker-waiting.
    core.request_plot().unwrap();
    assert!(!core.save_pending.get());
    assert!(core.pending_save.borrow().is_none());
    let status = core.last_status().expect("plot grades a status");
    let (key, args) = catalog(&status);
    assert_eq!(key, "plot.export_failed");
    assert!(
        args.get("reason")
            .is_some_and(|reason| reason.contains("plot.no_layout")),
        "the graded reason names the real no-layout failure: {args:?}"
    );
}
/// EXPORT of a drawing that carries a `3DSOLID` states that the file is written as
/// AC1024, because the ACIS payload is inline SAT text. The choice is made in the
/// exporter (`export.note.acis_sat_text_version`) and surfaces on the export status
/// instead of staying buried in the report.
#[test]
pub(crate) fn exporting_a_drawing_with_a_3dsolid_says_the_file_is_written_as_ac1024() {
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/dxf/synthetic-acis-cube.dxf");
    let bytes = std::fs::read(&fixture).expect("committed ACIS DXF fixture");
    let files = Rc::new(SyncSaveFiles::default());
    let core = core_with_caps(files.clone(), capabilities(false));
    core.controller
        .borrow_mut()
        .open_bytes(Arc::from(bytes), "synthetic-acis-cube.dxf")
        .expect("the ACIS fixture opens");
    core.request_export().unwrap();

    let written = files.written.borrow();
    assert_eq!(written.len(), 1, "exactly one file is written");
    let text = String::from_utf8_lossy(&written[0].1);
    assert!(
        text.contains("3DSOLID"),
        "the imported exact body is written back as a 3DSOLID"
    );
    assert!(
        text.contains("AC1024"),
        "the file is written as AC1024 so the payload stays inline SAT text"
    );
    assert!(
        !text.contains("ACDSDATA"),
        "no ACDSDATA SAB blob is written"
    );
    drop(written);

    let status = core.last_status().expect("the save grades a status");
    let (key, args) = catalog(&status);
    // The fixture's drawing is a saved DXF with its own conversions, so the
    // status may be the partial variant; both variants must name the AC1024
    // choice instead of the plain "Saved DXF" line.
    assert_eq!(
        key, "save.exported_acis_sat_partial",
        "the save status names the AC1024 choice"
    );
    assert!(
        args.get("path").is_some_and(|path| path.ends_with(".dxf")),
        "the status still names the written path: {args:?}"
    );

    // The DXF export went through the registry but the ACIS note still drives
    // the status, and the report itself is now recorded on the document.
    let compat = document_compat(&core);
    let record = compat.last().expect("the export report is recorded");
    assert_eq!(record["connector"], "dxf");
    assert_eq!(record["direction"], "export");
    assert!(
        record["entries"].as_array().is_some_and(|entries| entries
            .iter()
            .any(|entry| entry["code"] == "export.note.acis_sat_text_version")),
        "the recorded report keeps the ACIS note code: {record}"
    );
}
#[test]
pub(crate) fn exporting_a_drawing_with_a_3dsolid_to_dwg_says_the_payload_is_sab() {
    // The same exact ACIS fixture, written to a DWG target: the exporter carries
    // the body as a `3DSOLID` whose payload is a binary SAB blob in the AcDs
    // section (`export.note.acis_sab_dwg`), and the status names that payload
    // instead of the plain experimental-DWG line.
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/dxf/synthetic-acis-cube.dxf");
    let bytes = std::fs::read(&fixture).expect("committed ACIS DXF fixture");
    let files = Rc::new(RecordingSaveFiles::new());
    *files.chosen.borrow_mut() = Some(FileTarget::from_path("/tmp/acis-cube-export.dwg"));
    let core = core_with_caps(files.clone(), capabilities(false));
    core.controller
        .borrow_mut()
        .open_bytes(Arc::from(bytes), "synthetic-acis-cube.dxf")
        .expect("the ACIS fixture opens");
    core.request_export().unwrap();

    let written = files.written.borrow();
    assert_eq!(written.len(), 1, "exactly one file is written");
    assert_eq!(written[0].0, "/tmp/acis-cube-export.dwg");
    assert!(
        written[0].1.starts_with(b"AC10"),
        "the written file is DWG binary, not DXF text: {:?}",
        &written[0].1[..written[0].1.len().min(6)]
    );
    assert!(
        !written[0].1.windows(7).any(|window| window == b"3DSOLID"),
        "a DWG carries the payload as binary SAB, not as a textual 3DSOLID record"
    );
    drop(written);

    let status = core.last_status().expect("the save grades a status");
    let (key, args) = catalog(&status);
    // The partial variant is the only reachable one: writing an ACIS `3DSOLID`
    // always records the body as Converted (its display cache is dropped), so the
    // report can never be Complete and the clean key must not appear.
    assert_eq!(
        key, "save.exported_acis_sab_partial",
        "the status names the DWG ACIS payload instead of the plain experimental line"
    );
    assert_ne!(
        key, "save.exported_acis_sab",
        "a written ACIS body always makes the export partial, so the clean SAB key is unreachable"
    );
    assert_eq!(
        args.get("path"),
        Some(&"/tmp/acis-cube-export.dwg".to_string())
    );
    assert!(
        args.contains_key("converted") && args.contains_key("dropped"),
        "a partial status still carries both counts: {args:?}"
    );
}
#[test]
pub(crate) fn a_synchronous_plot_writes_real_vector_content() {
    // A committed fixture with one paper-space layout, so the vector plot has
    // real stroke geometry. Opening is synchronous on this fake platform.
    let fixture =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/plot/a4-layout.dwg");
    let bytes = std::fs::read(&fixture).expect("committed plot fixture");
    let files = Rc::new(SyncSaveFiles::default());
    let core = core_with_caps(files.clone(), capabilities(false));
    core.controller
        .borrow_mut()
        .open_bytes(Arc::from(bytes), "a4-layout.dwg")
        .unwrap();
    core.request_plot().unwrap();
    let written = files.written.borrow();
    assert_eq!(written.len(), 1);
    assert!(
        written[0].0.ends_with(".svg"),
        "the default plot format is svg: {}",
        written[0].0
    );
    assert!(
        written[0].1.windows(4).any(|window| window == b"<svg"),
        "the written plot is a real SVG document, not an empty file"
    );
    let has = |needle: &[u8]| {
        written[0]
            .1
            .windows(needle.len())
            .any(|window| window == needle)
    };
    assert!(
        has(b"<polyline") || has(b"<polygon") || has(b"<path"),
        "the written plot contains real stroke geometry, not just a prolog"
    );
}
#[test]
pub(crate) fn an_async_export_waits_for_the_picker_then_exports_on_the_tick() {
    // `FakeFiles::begin_save` is a no-op (a desktop dialog is asynchronous): the
    // core leaves the interaction pending and exports only once the platform
    // delivers the chosen target on a later drain.
    let files = Rc::new(FakeFiles::default());
    let core = core_with(files.clone(), false);
    core.request_export().unwrap();
    assert!(
        core.save_pending.get(),
        "an async picker leaves the interaction pending"
    );
    assert!(core.pending_save.borrow().is_none());
    files.events.borrow_mut().push(FileEvent::SaveTarget {
        purpose: SavePurpose::SaveExport,
        target: FileTarget::from_path("/tmp/chosen.dxf"),
    });
    core.drain_files().unwrap();
    core.poll_pending_save().unwrap();
    assert!(!core.save_pending.get());
    assert!(core.pending_save.borrow().is_none());
    let status = core.last_status().expect("the export grades a status");
    let (key, args) = catalog(&status);
    assert_eq!(key, "save.exported");
    assert_eq!(args.get("path"), Some(&"/tmp/chosen.dxf".to_string()));
}
#[test]
pub(crate) fn unbacked_new_plot_save_are_refused_without_side_effects() {
    let files = Rc::new(FakeFiles::default());
    let core = core_with_caps(
        files,
        HostCapabilities {
            open: true,
            new: false,
            save: false,
            plot: false,
            import_worker: false,
        },
    );
    // New must not replace the drawing.
    let before = core.controller.borrow().drawing();
    assert!(matches!(
        core.request_new().unwrap_err(),
        CadError::Unsupported(_)
    ));
    assert!(
        Arc::ptr_eq(
            &before.unwrap(),
            &core.controller.borrow().drawing().unwrap()
        ),
        "an unbacked New must not replace the document"
    );
    // Plot/Save must not queue a target that will never be exported.
    assert!(matches!(
        core.request_plot().unwrap_err(),
        CadError::Unsupported(_)
    ));
    assert!(matches!(
        core.request_save().unwrap_err(),
        CadError::Unsupported(_)
    ));
    assert!(core.pending_save.borrow().is_none());
    assert!(!core.save_pending.get());
}
#[test]
pub(crate) fn error_text_unwraps_unsupported_and_not_implemented() {
    assert_eq!(
        error_text(&CadError::Unsupported(
            "OFFSET supports LINE, CIRCLE and straight-segment LWPOLYLINE only".into()
        )),
        "OFFSET supports LINE, CIRCLE and straight-segment LWPOLYLINE only"
    );
    assert_eq!(
        error_text(&CadError::NotImplemented("web save")),
        "web save"
    );
    // Other variants keep their Display (Debug) form.
    assert_eq!(
        error_text(&CadError::InvalidInput("bad".into())),
        "InvalidInput(\"bad\")"
    );
}

// --- open funnel: cancel/supersession/async publish -------------------------
#[test]
pub(crate) fn cancelled_open_is_discarded_and_progress_is_cancellable_then_idle() {
    let files = Rc::new(FakeFiles::default());
    let core = core_with(files.clone(), true);
    core.begin_open_attempt();
    core.open_pending.set(true);

    // While the platform read runs, the drawer shows a running, cancellable job.
    let running = core.import_snapshot().expect("running snapshot");
    assert!(running.running && running.cancellable);

    // Cancel: the read is still shown, but the cancel affordance is disabled.
    core.cancel_loading();
    let cancelled = core.import_snapshot().expect("running snapshot");
    assert!(cancelled.running && !cancelled.cancellable);

    // The read completes *after* the cancel: the bytes must be discarded.
    let drawing_before = core.controller.borrow().drawing();
    files.events.borrow_mut().push(FileEvent::Opened {
        target: FileTarget::from_path("/tmp/after-cancel.dwg"),
        bytes: Arc::from(vec![1u8, 2, 3, 4]),
    });
    core.drain_files().unwrap();

    assert!(
        !core.open_pending.get(),
        "the delivery clears the pending read"
    );
    assert_eq!(
        core.import_snapshot(),
        None,
        "nothing is pending once the cancelled read is discarded"
    );
    let drawing_after = core.controller.borrow().drawing();
    assert!(
        Arc::ptr_eq(&drawing_before.unwrap(), &drawing_after.unwrap()),
        "a cancelled open must not replace the document"
    );
    assert_eq!(
        files.source.borrow().as_ref(),
        None,
        "a cancelled open must not arm the source-overwrite guard"
    );
}
#[test]
pub(crate) fn an_explicit_path_opens_through_the_platform_open_funnel() {
    let files = Rc::new(FakeFiles::default());
    let core = core_with(files.clone(), false);
    let outcome = core
        .open_path(Path::new("/tmp/plan.rvt"))
        .expect("the platform read starts");
    assert_eq!(outcome, crate::PathOpenOutcome::Started);
    let target = files
        .opened_target
        .borrow()
        .clone()
        .expect("begin_open_target saw the caller's own path");
    assert_eq!(target.opaque, "/tmp/plan.rvt");
    assert_eq!(target.display_name, "/tmp/plan.rvt");
}
#[test]
pub(crate) fn an_explicit_path_while_a_load_runs_is_busy_and_is_not_started() {
    let files = Rc::new(FakeFiles::default());
    let core = core_with(files.clone(), false);
    core.request_open().expect("the chooser starts");
    assert!(core.loading(), "the picker read is pending");
    assert_eq!(
        core.open_path(Path::new("/tmp/second.dwg"))
            .expect("busy is an answer, not an error"),
        crate::PathOpenOutcome::Busy
    );
    assert!(
        files.opened_target.borrow().is_none(),
        "a busy session must not start a second platform open"
    );
}
#[test]
pub(crate) fn delivered_open_retains_the_platform_target_until_publish() {
    let files = Rc::new(FakeFiles::default());
    let core = core_with(files.clone(), true);
    core.begin_open_attempt();
    core.open_pending.set(true);
    let target = FileTarget {
        display_name: "drawing.dwg".into(),
        opaque: "saf://handle/42".into(),
    };
    files.events.borrow_mut().push(FileEvent::Opened {
        target: target.clone(),
        bytes: Arc::from(vec![1u8, 2, 3]),
    });
    core.drain_files().unwrap();
    assert_eq!(core.open_target.borrow().as_ref(), Some(&target));
}
