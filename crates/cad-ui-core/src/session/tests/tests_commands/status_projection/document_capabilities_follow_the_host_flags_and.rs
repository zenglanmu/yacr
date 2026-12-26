#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn document_capabilities_follow_the_host_flags_and_the_live_session_state() {
    // Advertised, idle, with a document: everything is available.
    let ready = document_capabilities(advertised_capabilities(), true, false, false, true);
    assert_eq!(
        ready,
        DocumentCapabilities {
            can_new: true,
            can_save: true,
            can_plot: true,
        }
    );

    // A host that advertises nothing reports nothing, even with a document.
    let unsupported = document_capabilities(no_capabilities(), true, false, false, true);
    assert_eq!(
        unsupported,
        DocumentCapabilities {
            can_new: false,
            can_save: false,
            can_plot: false,
        }
    );

    // No authoritative document: NEW still needs no source file, SAVE/PLOT do.
    let blank = document_capabilities(advertised_capabilities(), false, false, false, true);
    assert!(blank.can_new);
    assert!(!blank.can_save && !blank.can_plot);

    // While an open/import is running nothing can start, including a new
    // drawing (the session is busy).
    let loading = document_capabilities(advertised_capabilities(), true, true, false, true);
    assert!(!loading.can_new && !loading.can_save && !loading.can_plot);

    // A save/plot target chooser (or its pending export) blocks SAVE and PLOT
    // but not NEW: the host serialises only the two export funnels.
    let pending = document_capabilities(advertised_capabilities(), true, false, true, true);
    assert!(pending.can_new);
    assert!(!pending.can_save && !pending.can_plot);

    // A document whose open pipeline is not ready gates SAVE/PLOT only: the
    // label is installed and NEW/OPEN stay available so the user can cancel or
    // switch files (ADR-0030 D9).
    let not_ready = document_capabilities(advertised_capabilities(), true, false, false, false);
    assert!(not_ready.can_new);
    assert!(!not_ready.can_save && !not_ready.can_plot);
}
#[test]
pub(crate) fn session_document_readiness_flips_can_save_in_the_projected_status() {
    let mut host_platform = platform(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    host_platform.capabilities = advertised_capabilities();
    let session = session_with_platform(host_platform);

    // A published document is ready until a vendor pass starts.
    assert!(session.document_ready());
    let ready = session.snapshot(None, None, 0);
    assert!(ready.document_ready);
    assert!(ready.can_save && ready.can_plot);
    assert!(
        ready.open_progress.is_none(),
        "a settled open reports no live stage"
    );

    // The open pipeline is not finished: the label is already installed, the
    // document is not ready, and writing is gated while NEW/OPEN stay usable.
    session.set_document_ready(false);
    assert!(!session.document_ready());
    let applying = session.snapshot(None, None, 0);
    assert!(!applying.document_ready);
    assert!(
        !applying.can_save && !applying.can_plot,
        "SAVE/PLOT must wait for the open pipeline (ADR-0030 D9)"
    );
    assert!(
        applying.can_new,
        "NEW stays available so the user can cancel or switch files"
    );
    assert!(
        applying.document_label.is_some(),
        "`document-opened` already installed the label"
    );

    // Readiness is not `loading`: the session is idle throughout.
    assert!(!session.core.loading());

    // Settling flips the same gate back, with no second authority.
    session.set_document_ready(true);
    let settled = session.snapshot(None, None, 0);
    assert!(settled.document_ready && settled.can_save && settled.can_plot);
}
#[test]
pub(crate) fn the_status_wire_carries_the_open_pipeline_keys() {
    let idle = unsupported_status(None);
    assert!(idle.open_progress.is_none());
    assert!(
        !idle.document_ready,
        "a session without a document is never ready"
    );
    assert!(idle.open_summary.is_none());

    let names = super::super::super::tests_text::wire_field_names(&idle);
    for key in ["openProgress", "documentReady", "openSummary"] {
        assert!(
            names.iter().any(|name| name == key),
            "the additive key `{key}` is missing from the wire: {names:?}"
        );
    }
    let value = serde_json::to_value(&idle).expect("the status serializes");
    assert!(value["openProgress"].is_null());
    assert_eq!(value["documentReady"].as_bool(), Some(false));
    assert!(value["openSummary"].is_null());
}
#[test]
pub(crate) fn session_status_projects_the_real_save_pending_state_onto_can_save() {
    // A desktop-shaped platform (NEW/SAVE/PLOT advertised) whose save picker
    // opens but never resolves: the host must drop SAVE/PLOT availability while
    // that target is pending, and never invent one before/after.
    let mut host_platform = platform(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    host_platform.files = Rc::new(PendingSaveFiles);
    host_platform.capabilities = advertised_capabilities();
    let session = session_with_platform(host_platform);

    let idle = session.snapshot(None, None, 0);
    assert!(idle.document_label.is_some(), "the demo document is open");
    assert!(idle.can_new && idle.can_save && idle.can_plot);

    // EXPORT opens the picker and holds the pending slot. (SAVE cannot reach the
    // picker here: this platform has no `.ymodel` archive and refuses before it,
    // ADR-0041 D1. SAVE and EXPORT share the one single-flight slot.)
    session.command("EXPORT").expect("EXPORT opens the picker");
    let pending = session.snapshot(None, None, 0);
    assert!(pending.can_new, "an open picker does not block NEW");
    assert!(
        !pending.can_save && !pending.can_plot,
        "a pending export target blocks SAVE and PLOT"
    );
}
#[test]
pub(crate) fn the_status_carries_the_grip_drag_flag_on_the_wire_in_both_states() {
    // The status contract is "every key always exists", so the additive flag is
    // present in the idle/unsupported state too — with the honest `false`.
    let idle = unsupported_status(None);
    assert!(!idle.grip_drag);

    // The wire name is the block's camelCase `gripDrag`. `cad-ui-core`
    // deliberately carries no `serde_json`, so the field-name recorder is the
    // pinned proof that a `serde(rename)` did not silently win; the values are
    // asserted on the struct (exactly like the `commandLog` contract).
    let names = super::super::super::tests_text::wire_field_names(&idle);
    assert!(
        names.iter().any(|name| name == "gripDrag"),
        "the additive key must reach the wire as `gripDrag`: {names:?}"
    );
    // Nothing was reordered or dropped: the pre-existing keys are all still here.
    for key in ["popup", "tool", "commandLog", "cursorWorld", "frameCount"] {
        assert!(
            names.iter().any(|name| name == key),
            "the pre-existing key `{key}` disappeared: {names:?}"
        );
    }

    // …and the same key is emitted with `true` while a drag is armed.
    let dragging = assemble_status(
        true,
        "fixture.dwg".into(),
        Some(1),
        false,
        true,
        document_capabilities(advertised_capabilities(), true, false, false, true),
        None,
        None,
        None,
        None,
        CadSelection::empty(),
        0,
        0,
        None,
        true,
        true,
        true,
        false,
        10.0,
        false,
        // The default IBL switch travels with the rest of the display flags.
        true,
        None,
        false,
        None,
        true,
        Vec::new(),
        CadActiveSpace::Model,
        // No mechanical document context is supplied by this hand-built status.
        None,
        // No active paper sheet format is supplied either.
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
    assert!(dragging.grip_drag);
    let names = super::super::super::tests_text::wire_field_names(&dragging);
    assert!(names.iter().any(|name| name == "gripDrag"), "{names:?}");
}
#[test]
pub(crate) fn an_armed_grip_drag_reaches_the_status_flag_and_cancel_drops_it() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    session
        .core
        .controller
        .borrow_mut()
        .fit()
        .expect("the demo document fits");

    // The demo drawing's entity 1 is the line from (0, 0) to (4000, 0); its start
    // point is a real grip (`cad_app::grips` exposes a LINE's two endpoints).
    let reference = SelectionRef {
        document: session.core.controller.borrow().document_id,
        entity: EntityId(1),
        instance: InstancePath::default(),
        sub_element: None,
    };
    session
        .core
        .controller
        .borrow_mut()
        .set_selection(vec![reference])
        .expect("the selection");

    // Idle: no gesture, and the status says exactly that.
    assert!(!session.core.grip_drag_active());
    assert!(!session.snapshot(None, None, 0).grip_drag);

    // A primary press on the handle arms the drag; the projection is the host's
    // own answer, never a re-derivation from the pointer stream.
    let grip_pixel = screen_of(
        &session,
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
    );
    session
        .handle_input(&pointer_at(InputKind::PointerDown, 1, grip_pixel, None))
        .expect("the press on the handle is admitted");
    assert!(
        session.core.grip_drag_active(),
        "the press on a handle of the selection arms the drag"
    );
    let dragging = session.snapshot(None, None, 0);
    assert_eq!(
        dragging.grip_drag,
        session.core.grip_drag_active(),
        "the status flag is the host's real gesture state, not a guess"
    );
    assert!(dragging.grip_drag);
    assert!(
        dragging.tool.is_none(),
        "a grip drag is not a tool: the tool block stays null, so no tool-only \
         affordance (CONFIRM, the tool prompt) can turn on because of a drag"
    );

    // Escape reaches the host as `CANCEL` (the desktop UI's gate sends exactly
    // this selector) and a cancel is a pure state drop: no write, no commit.
    session.command("CANCEL").expect("CANCEL is admitted");
    assert!(
        !session.core.grip_drag_active(),
        "CANCEL drops the armed drag"
    );
    let after = session.snapshot(None, None, 0);
    assert!(
        !after.grip_drag,
        "a dropped drag is projected as `false`, never left stale"
    );
}
#[test]
pub(crate) fn import_progress_projects_only_a_live_import_and_never_invents_counts() {
    // A pre-tick running snapshot: no phase, no totals, no bytes — the UI
    // must render indeterminate rather than a fabricated 0/0.
    let running = CadImportProgress::from_snapshot(&cad_app::ImportProgressSnapshot::running())
        .expect("a running import projects a progress block");
    assert_eq!(running.phase, None);
    assert_eq!(running.entities_done, 0);
    assert_eq!(running.entities_total, None);
    assert_eq!(running.bytes, None);
    assert!(running.cancellable);

    // A terminal (opened) snapshot is never exposed: the affordance must not
    // persist after the document is published.
    let opened =
        cad_app::ImportProgressSnapshot::terminal(cad_app::ImportTerminal::Opened { entities: 3 });
    assert_eq!(CadImportProgress::from_snapshot(&opened), None);
}
#[test]
pub(crate) fn session_builds_and_reports_the_demo_document() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let status = session.snapshot(None, None, 0);
    assert!(status.document_label.is_some());
    assert!(status.entity_count.is_some());
    assert!(status.can_fit);
    assert!(!status.loading);
    assert_eq!(status.import_count, 0, "the demo document is not an import");
    assert!(status.camera.is_some(), "the demo view is a 2D plan view");
    // No device is attached in this fixture, so the scene-painting block is an
    // explicit `null` on the wire (never a fabricated `complete`).
    assert!(status.scene_load.is_none());
    let wire = serde_json::to_value(&status).expect("status serializes");
    assert!(wire
        .get("sceneLoad")
        .is_some_and(serde_json::Value::is_null));
}
#[test]
pub(crate) fn resource_install_failure_is_propagated_not_ignored() {
    let platform = HostPlatform {
        files: Rc::new(FakeFiles {
            events: RefCell::new(Vec::new()),
        }),
        config_store: Rc::new(FakeConfig),
        surface: Rc::new(FakeSurface),
        resources: Rc::new(FailingResources),
        capabilities: HostCapabilities {
            open: true,
            new: true,
            save: false,
            plot: false,
            import_worker: false,
        },
    };
    let result = CadSession::new(options(), platform, RenderSessionHandle::default());
    assert!(matches!(result, Err(CadError::Unsupported(_))));
}
