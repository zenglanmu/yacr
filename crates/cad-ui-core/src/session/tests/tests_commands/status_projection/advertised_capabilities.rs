#![allow(unused_imports, unused_macros)]
use super::*;

/// Host capabilities with every file command advertised, so a projection test
/// can prove the live session state still gates them.
pub(crate) fn advertised_capabilities() -> HostCapabilities {
    HostCapabilities {
        open: true,
        new: true,
        save: true,
        plot: true,
        import_worker: false,
    }
}
/// Host capabilities that advertise nothing: the honest probe/unsupported host.
pub(crate) fn no_capabilities() -> HostCapabilities {
    HostCapabilities {
        open: false,
        new: false,
        save: false,
        plot: false,
        import_worker: false,
    }
}
#[test]
pub(crate) fn status_error_is_locale_neutral() {
    let failed = StatusMessage::Catalog {
        key: "command.failed".into(),
        args: vec![cad_engine::protocol::StatusArgument {
            key: "error".into(),
            value: "parse failed".into(),
        }],
    };
    assert_eq!(status_error(&failed).as_deref(), Some("parse failed"));
    let opened = StatusMessage::Catalog {
        key: "linux.opened".into(),
        args: Vec::new(),
    };
    assert_eq!(status_error(&opened), None);
    assert_eq!(
        status_error(&StatusMessage::ExternalText("sync failed".into())).as_deref(),
        Some("sync failed")
    );
}
#[test]
pub(crate) fn a_recovery_snapshot_offer_reaches_the_user_but_ordinary_status_does_not() {
    // The offer is not a failure, but `cad_status.error` is the wire's only
    // free-text channel and a recovery nobody is told about is worthless.
    let offer = StatusMessage::Catalog {
        key: "recovery.available".into(),
        args: vec![cad_engine::protocol::StatusArgument {
            key: "path".into(),
            value: "/home/u/.config/yacr/recovery/ab.ymodel".into(),
        }],
    };
    assert_eq!(
        status_error(&offer).as_deref(),
        Some("recovery.available"),
        "the key is surfaced so the shell can show its banner"
    );
    // A failed write still carries its reason, unchanged.
    let failed = StatusMessage::Catalog {
        key: "recovery.failed".into(),
        args: vec![cad_engine::protocol::StatusArgument {
            key: "error".into(),
            value: "disk full".into(),
        }],
    };
    assert_eq!(status_error(&failed).as_deref(), Some("disk full"));
    // An informational key that is NOT on the closed list stays out.
    let other = StatusMessage::Catalog {
        key: "linux.opened".into(),
        args: Vec::new(),
    };
    assert_eq!(status_error(&other), None);
}
#[test]
pub(crate) fn resource_diagnostics_are_technical_not_ui_text() {
    let diagnostic = RawDiagnostic {
        object: None,
        code: RESOURCE_MISSING_CODE.into(),
        message: String::new(),
        severity: None,
        completeness: None,
        parameters: vec![RawDiagnosticParameter::Key("logo.png".into())],
    };
    assert_eq!(
        resource_diagnostic_text(&diagnostic),
        "resource.missing logo.png"
    );
    let keys = ["a.png".to_string(), "b.png".to_string()];
    assert_eq!(
        resource_keys_error(RESOURCE_MISSING_CODE, keys.iter()),
        "resource.missing a.png b.png"
    );
}
#[test]
pub(crate) fn blank_status_reports_no_document_capabilities() {
    let status = assemble_status(
        false,
        "ignored".into(),
        None,
        false,
        true,
        // NEW needs no source file; SAVE/PLOT still need a document, so the
        // projection of an empty session with all caps advertised is
        // `true/false/false`.
        document_capabilities(advertised_capabilities(), false, false, false, true),
        None,
        Some(CadCamera {
            center: [1.0, 2.0],
            scale: 1.0,
        }),
        None,
        None,
        CadSelection::empty(),
        0,
        0,
        None,
        false,
        false,
        true,
        // Grid snap is on with a 2.5-unit spacing in this hand-built snapshot, so
        // both new fields are proven to be carried verbatim.
        true,
        2.5,
        true,
        // IBL image-based lighting is the session default in this hand-built
        // snapshot; it is carried verbatim like every other flag.
        true,
        None,
        false,
        // No cursor on a blank session: no world coordinate to report.
        None,
        // No pointer, no gesture: nothing is dragging.
        false,
        // No document: no paper tabs and the honest model space.
        Vec::new(),
        CadActiveSpace::Model,
        // No document: no mechanical document context.
        None,
        // No document: no active sheet format either.
        None,
        None,
        "dark".into(),
        None,
        None,
        CadNavigation::default(),
        None,
        // The open-pipeline gate is carried verbatim; these hand-built statuses
        // describe a ready document with no retained summary.
        true,
        None,
    );
    assert_eq!(status.document_label, None);
    assert_eq!(status.entity_count, None);
    assert_eq!(status.camera, None, "a missing document has no camera");
    assert!(!status.can_fit);
    assert!(status.can_open);
    assert!(status.can_new, "a blank document needs no open file");
    assert!(!status.can_save, "saving needs an authoritative document");
    assert!(!status.can_plot, "plotting needs an authoritative document");
    assert_eq!(status.import_count, 0);
    assert_eq!(status.frame_count, 0);
    assert_eq!(
        status.cursor_world, None,
        "a session without a cursor has no world coordinate, never the origin"
    );
    assert!(
        !status.hover_preview,
        "the assembled status carries the flag it was given"
    );
    assert!(
        !status.snap_enabled,
        "the assembled status carries the object-snap flag it was given"
    );
    assert!(
        status.grid_enabled,
        "the assembled status carries the display-grid flag it was given"
    );
    assert!(
        status.snap_grid_enabled,
        "the assembled status carries the grid-snap flag it was given"
    );
    assert_eq!(
        status.snap_spacing, 2.5,
        "the assembled status carries the snap spacing it was given, never a default"
    );
    assert!(
        status.ortho_enabled,
        "the assembled status carries the ORTHO flag it was given"
    );
    assert!(
        status.ibl_enabled,
        "the assembled status carries the IBL flag it was given"
    );
    // The selection block is always carried, never omitted.
    assert_eq!(status.selection, CadSelection::empty());
    assert!(
        !status.grip_drag,
        "a blank session has no armed grip drag to report"
    );
}
#[test]
pub(crate) fn empty_start_projects_the_start_page() {
    // `blank_status_reports_no_document_capabilities` proves the pure
    // assembler's no-document block; this proves a session *built* with
    // `StartDocument::Empty` really is in that state — no document was ever
    // published, not one that was closed afterwards.
    let mut host_platform = platform(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    host_platform.capabilities = advertised_capabilities();
    let mut opts = options();
    opts.headless = false;
    opts.document_at_start = StartDocument::Empty;
    let session = CadSession::new(opts, host_platform, RenderSessionHandle::default())
        .expect("session builds");

    let status = session.snapshot(None, None, 0);
    assert_eq!(status.document_label, None, "the user sees the start page");
    assert_eq!(status.entity_count, None);
    assert_eq!(status.camera, None, "a document-less start has no camera");
    assert!(!status.can_fit);
    assert!(!status.can_save, "saving needs an authoritative document");
    assert!(!status.can_plot, "plotting needs an authoritative document");
    assert!(status.can_open, "OPEN is available from the start page");
    assert!(status.can_new, "NEW needs no source file");

    // NEW is the way off the start page, and it installs the real untitled
    // document (`StartDocument::Blank` truth) — never a demo drawing.
    session.command("NEW").expect("NEW is admitted");
    let after = session.snapshot(None, None, 0);
    assert!(
        after.document_label.is_some(),
        "NEW installs an untitled document"
    );
    assert!(after.can_fit && after.can_save && after.can_plot);
}
#[test]
pub(crate) fn close_is_admitted_and_projects_the_no_document_block() {
    // Vocabulary: CLOSE is a canonical, advertised selector like OPEN/NEW.
    assert_eq!(normalize_command("CLOSE"), Some(CommandId::CloseDrawing));
    assert_eq!(normalize_command(" close "), Some(CommandId::CloseDrawing));
    assert_eq!(canonical_command_name("CLOSE"), Some("CLOSE"));
    assert_eq!(command_name(CommandId::CloseDrawing), Some("CLOSE"));
    assert!(admissible_names().contains(&"CLOSE"));
    assert!(
        !CommandId::CloseDrawing.requires_work_mode(),
        "closing a drawing is not a database edit"
    );

    // A session whose host advertises every file command, so the no-document
    // block comes from the real "has a document" state, not from capabilities.
    let mut host_platform = platform(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    host_platform.capabilities = advertised_capabilities();
    let mut opts = options();
    // `can_open` needs the interactive (non-headless) composition.
    opts.headless = false;
    let session = CadSession::new(opts, host_platform, RenderSessionHandle::default())
        .expect("session builds");

    let before = session.snapshot(None, None, 0);
    assert!(before.document_label.is_some());
    assert!(before.can_fit);
    assert!(before.can_save);
    assert!(before.can_plot);

    session.command("CLOSE").expect("CLOSE is admitted");

    let after = session.snapshot(None, None, 0);
    assert_eq!(after.document_label, None);
    assert_eq!(after.entity_count, None);
    assert!(!after.can_fit);
    assert!(!after.can_save, "saving needs an authoritative document");
    assert!(!after.can_plot, "plotting needs an authoritative document");
    assert!(after.can_open, "OPEN remains available from the start page");
    assert!(after.can_new, "NEW needs no source file");

    // A second CLOSE refuses explicitly, never silently.
    let error = session.command("CLOSE").unwrap_err();
    assert!(error.contains("document not open"), "{error}");
}
#[test]
pub(crate) fn document_status_reports_counts_and_camera() {
    let status = assemble_status(
        true,
        "fixture.dwg".into(),
        Some(3),
        false,
        true,
        document_capabilities(advertised_capabilities(), true, false, false, true),
        None,
        Some(CadCamera {
            center: [10.0, 20.0],
            scale: 2.0,
        }),
        Some("Vulkan".into()),
        Some("hardware".into()),
        CadSelection::empty(),
        1,
        10,
        None,
        true,
        true,
        false,
        // Grid snap off with the documented default spacing.
        false,
        10.0,
        false,
        // IBL image-based lighting is the session default.
        true,
        None,
        true,
        // The world coordinate is carried verbatim, never re-derived here.
        Some([1.5, -2.0, 3.0]),
        // An armed grip drag is carried verbatim too, alongside `tool: null`.
        true,
        Vec::new(),
        CadActiveSpace::Model,
        // The context is carried verbatim, never derived by the assembler.
        Some("assembly".into()),
        // No paper sheet is active in this hand-built status.
        None,
        None,
        "dark".into(),
        None,
        None,
        CadNavigation::default(),
        None,
        // The open-pipeline gate is carried verbatim; these hand-built statuses
        // describe a ready document with no retained summary.
        true,
        None,
    );
    assert_eq!(status.document_label.as_deref(), Some("fixture.dwg"));
    assert_eq!(status.entity_count, Some(3));
    assert!(status.can_fit);
    assert!(
        status.can_new && status.can_save && status.can_plot,
        "an idle session with a document advertises NEW/SAVE/PLOT"
    );
    assert_eq!(status.frame_count, 10);
    assert!(
        status.hover_preview,
        "the status projects the session's hover preview flag"
    );
    assert!(
        status.snap_enabled,
        "the status projects the session's object-snap flag"
    );
    assert!(
        !status.grid_enabled,
        "the display-grid flag is projected from what the caller supplied, not guessed"
    );
    assert!(
        !status.ortho_enabled,
        "the ORTHO flag is projected from what the caller supplied, not guessed"
    );
    assert!(
        status.ibl_enabled,
        "the IBL flag is projected from what the caller supplied, not guessed"
    );
    assert!(
        status.crosshair,
        "the status carries the crosshair flag it was given (the 3D pointer gate)"
    );
    assert_eq!(
        status.cursor_world,
        Some([1.5, -2.0, 3.0]),
        "the status carries the world cursor it was given, verbatim"
    );
    assert!(
        status.grip_drag,
        "the status carries the armed-drag flag it was given, even with `tool: null`"
    );
    assert!(
        status.tool.is_none(),
        "a grip drag never fabricates a tool block"
    );
    assert_eq!(
        status.document_kind.as_deref(),
        Some("assembly"),
        "the mechanical document context is carried verbatim"
    );
}
