#![allow(unused_imports, unused_macros)]
use super::*;

/// The status `cad_status` would answer from `shared`, without locking it.
///
/// This is the **one** projection: the session mirror (or the explicit
/// unsupported status before a session exists) plus the host transient error,
/// then the host's live popup. Both [`crate::commands::cad_status_impl`] and the
/// event flush call it, so the push channel and the IPC read cannot diverge.
pub fn project_current_status(shared: &Shared) -> CadStatus {
    let host_error = shared
        .shell
        .cad_host_error
        .as_ref()
        .map(|error| error.text.as_str());
    let mut status = match shared.shell.cad_status.clone() {
        Some(snapshot) => projected_status(snapshot, host_error),
        None => unsupported_status(None),
    };
    // Live vendor stage (ADR-0030 D9): the session projects import progress and
    // the host readiness flag; the pass itself lives on this carrier, so the
    // vendor stage and the terminal summary are overlaid here. Nothing is
    // invented: no pass => no vendor stage.
    if shared.vendor.is_pending() {
        status.open_progress = Some(CadOpenProgress {
            stage: CadOpenStage::VENDOR.to_string(),
            phase: Some("decode".to_string()),
            done: 0,
            total: Some(u64::from(shared.vendor.entities())),
            unit: CadOpenStage::UNIT_VENDOR_RECORDS.to_string(),
            cancellable: false,
        });
        status.document_ready = false;
        status.open_summary = None;
    } else if let Some(ack) = &shared.vendor_last_ack {
        if let (Some(label), Some(entities)) = (status.document_label.clone(), status.entity_count)
        {
            let timed_out = ack
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic == "vendor.timeout");
            let semantics_failed = ack
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.starts_with("vendor.semantics."));
            let vendor_status = if timed_out {
                CadVendorOpenStatus::TIMEOUT
            } else if semantics_failed {
                CadVendorOpenStatus::FAILED
            } else if ack.accepted && ack.applied > 0 {
                CadVendorOpenStatus::OK
            } else {
                // A settled plugin that decoded no primitives is an explicit
                // unsupported result, not a host failure.
                CadVendorOpenStatus::UNSUPPORTED
            };
            status.open_summary = Some(CadOpenSummary::new(
                label,
                entities,
                CadVendorSummary::new(vendor_status, ack.applied, ack.diagnostics.clone()),
            ));
        }
    }
    projected_popup(status, shared.shell.popup.as_ref())
}
/// Flush the current status as one owner-tick event batch.
///
/// Locks `shared` once, projects the exact `cad_status` payload, pushes the
/// semantic diff plus exactly one `status-changed`, releases the lock, and only
/// then delivers the events through the registered window sink. A live session is
/// **not** required: probe mode, the lazy-session window and a session-creation
/// failure still emit (the unsupported status carries the failure text).
///
/// `canvas` is a host-serialized `canvasSession` descriptor, or `None` for a
/// carrier without one; it is embedded unchanged so the status stays
/// byte-identical to `cad_status`.
pub fn flush_events_current<C: Serialize>(
    shared: &Arc<Mutex<Shared>>,
    profile: &HostProfile,
    canvas: Option<C>,
) -> Vec<CadEvent> {
    let canvas = canvas.map(|descriptor| {
        serde_json::to_string(&descriptor).expect("the canvas descriptor is plain JSON")
    });
    let (emitted, sinks) = {
        let mut state = lock(shared);
        state.ensure_event_sink();
        let status = project_current_status(&state);
        // Clone the baseline so the pushes below can borrow `state` mutably.
        let previous = state.events_prev.clone();
        let batch = derive_batch(previous.as_ref(), &status);
        // The volatile pair rides its own small event; a full status is only
        // needed on the first flush or a semantic change (ADR 0028 phase 3).
        let volatile = previous
            .as_ref()
            .is_some_and(|prev| cursor_changed(prev, &status));
        let semantic = previous
            .as_ref()
            .is_none_or(|prev| !same_status_ignoring_volatile(prev, &status));
        let closed = batch
            .iter()
            .any(|kind| matches!(kind, CadEventKind::DocumentClosed));
        let opened = batch
            .iter()
            .any(|kind| matches!(kind, CadEventKind::DocumentOpened { .. }));
        let mut emitted = Vec::new();
        for kind in batch {
            emitted.extend(state.events.push_quiet(kind));
        }
        if closed {
            state.vendor.clear();
            state.vendor_pending_representations = None;
            state.vendor_pending_semantics = None;
            state.vendor_last_ack = None;
            state.vendor_representations_clear = true;
        }
        // The owner tick stages the records copied by the import; the flush only
        // announces them once. A drawing with no TCH records has no pass.
        if let Some((token, generation, entities)) = state.vendor.announce_pending() {
            emitted.extend(state.events.push_quiet(CadEventKind::VendorPending {
                token,
                generation,
                entities,
            }));
        }
        if let Some((token, ack)) = state.vendor.take_unreported() {
            let stored = ack.clone();
            emitted.extend(state.events.push_quiet(CadEventKind::VendorSettled {
                token,
                applied: ack.applied,
                diagnostics: ack.diagnostics,
            }));
            state.vendor_last_ack = Some(stored);
        }
        // `document-ready` comes after `vendor-settled` (or alongside
        // `document-opened` for a document with no vendor rows). The transition
        // is the normal path; a synchronous open that never emitted an
        // intermediate `documentReady: false` is caught by the `opened` batch.
        let ready = if let Some(previous) = previous.as_ref() {
            derive_open_ready(previous, &status)
        } else {
            None
        };
        let ready = ready.or_else(|| {
            if opened && status.document_ready {
                document_ready_event(&status)
            } else {
                None
            }
        });
        if let Some(kind) = ready {
            emitted.extend(state.events.push_quiet(kind));
        }
        // Order: derived semantic events, vendor events, cursor-changed, status.
        if volatile {
            emitted.extend(state.events.push_quiet(CadEventKind::CursorChanged {
                cursor_world: status.cursor_world,
                frame_count: status.frame_count,
                view: status.view.clone(),
            }));
        }
        if semantic {
            let frame = StatusFrame::new(status.clone(), profile.clone())
                .with_canvas(canvas.map(CanvasJson::new));
            emitted.extend(state.events.push_quiet(CadEventKind::StatusChanged {
                status: Box::new(frame),
            }));
        }
        state.events_prev = Some(status);
        (emitted, state.events.sink_handles())
    };
    // The guard is gone: a transport emit never runs while `Shared` is locked.
    for event in &emitted {
        for sink in &sinks {
            sink.deliver(event);
        }
    }
    emitted
}
/// [`EventSink`] over the host's live Tauri window.
///
/// The window handle is cloned out of [`Shared::window`] (the same handle the
/// tick uses for size/state), so no second window registry exists.
pub struct TauriEventSink {
    window: tauri::Window,
}
impl TauriEventSink {
    /// Build a sink for `window`.
    pub fn new(window: tauri::Window) -> Self {
        Self { window }
    }
}
impl EventSink for TauriEventSink {
    fn deliver(&self, event: &CadEvent) {
        // The React listener subscribes to this one event name. A failed emit
        // (window closing) is not escalated: the next tick simply retries, and
        // the revision gap is recoverable through `cad_status`/re-subscription.
        let _ = self.window.emit("cad_event", event);
    }
}
impl Shared {
    /// Register the window sink on first use (the window exists by the first
    /// owner tick; creating a second sink is never done).
    fn ensure_event_sink(&mut self) {
        if self.events.subscribers() == 0 {
            if let Some(window) = self.window.clone() {
                self.events.add_sink(Box::new(TauriEventSink::new(window)));
            }
        }
    }
}
