#![allow(unused_imports, unused_macros)]
use super::*;

/// The host options of the browser carrier.
///
/// `headless: false` is the interactive composition the Android/`web-adapter`
/// carrier already uses; there is no session-side file chooser (the page's picker
/// is a DOM capability), no import worker, and `drawing: None` because the
/// document *is* the bytes.
pub(crate) fn options(metrics: Metrics) -> HostOptions {
    HostOptions {
        fonts: Vec::new(),
        fonts_dir: None,
        images_dir: None,
        headless: false,
        drawing: None,
        // The browser carrier is a production host: start with no document, so
        // the page shows its start panel. Opening the synthetic fixture
        // afterwards is a separate, explicit open — not the default document.
        document_at_start: StartDocument::Empty,
        size: metrics.css,
    }
}
/// What the canvas presenter observed. The only GPU facts this layer may report.
#[derive(Debug, Clone)]
pub struct PresenterFacts {
    /// Stable backend token (`"gl"` for the WebGL2 backend).
    pub backend: String,
    /// The adapter name as the browser reports it (possibly masked: never a
    /// hardware claim).
    pub adapter: String,
    /// The configured surface format, `Debug`-formatted.
    pub format: String,
    /// The presenter's own carrier tag (`html-canvas` | `offscreen-canvas`).
    pub target: &'static str,
    /// The isolation derived from that tag (`main-thread` | `worker`).
    pub isolation: &'static str,
    /// The configured physical size.
    pub physical: (u32, u32),
    /// Frames that actually reached the canvas.
    pub presented: u64,
    /// `Surface::configure` calls since construction.
    pub configure_count: u64,
}
/// The status object of a start that never produced a session.
pub fn failure_status_json(failure: &Failure, heap: Option<f64>) -> String {
    let mut object = json!({
        "ok": false,
        "backend": Value::Null,
        "adapter_name": Value::Null,
        "format": Value::Null,
        "target": Value::Null,
        "isolation": Value::Null,
        "physical": Value::Null,
        "label": Value::Null,
        "bytes": 0,
        "entityCount": Value::Null,
        "tool": Value::Null,
        "presented": 0,
        "frames": 0,
        "ticks": 0,
        "waited": 0,
        "batches": Value::Null,
        "draws": Value::Null,
        "import_ms": -1.0,
        "wasm_heap_bytes": heap,
        "heap_after_open": Value::Null,
        "db_retained": DB_RETAINED,
    });
    failure.apply(&mut object);
    object.to_string()
}

// ---------------------------------------------------------------------------
// The popup gate (ADR-0021)
// ---------------------------------------------------------------------------
/// The host side of the single modal popup: one slot, cleared by every one of the
/// four lifecycle triggers.
///
/// The state machine itself is [`cad_ui_core::popup`] (the same one the desktop
/// hosts run); this type only supplies the slot, because a wasm module is
/// single-threaded and needs no `Mutex`.
#[derive(Debug, Default)]
pub struct PopupSlot {
    slot: RefCell<Option<CadPopup>>,
}
impl PopupGate for PopupSlot {
    fn current(&self) -> Option<CadPopup> {
        self.slot.borrow().clone()
    }

    fn replace(&self, next: Option<CadPopup>) {
        *self.slot.borrow_mut() = next;
    }

    fn take(&self) -> Option<CadPopup> {
        self.slot.borrow_mut().take()
    }
}
impl PopupSlot {
    /// Whether the modal input gate is set (ADR-0021 D2).
    pub fn modal_open(&self) -> bool {
        self.slot.borrow().is_some()
    }

    /// Clear the gate without an explicit close (reload / renderer crash / exit).
    pub fn reset(&self, reason: popup_state::PopupReset) {
        popup_state::on_popup_reset(self, reason);
    }
}
/// The [`PopupTarget`] of a carrier that owns its popup overlay in the same
/// document: the payloads are derived from the live CAD session, never supplied by
/// the caller.
pub struct LivePopups<'a> {
    pub live: &'a Live,
}
impl<'a> LivePopups<'a> {
    pub fn new(live: &'a Live) -> Self {
        Self { live }
    }
}
impl PopupTarget for LivePopups<'_> {
    fn open(&mut self, kind: &str) -> Result<PopupAck, String> {
        let ops = SessionPopupOps {
            session: &self.live.session,
        };
        popup_state::open_popup(&self.live.popups, kind, &ops)
    }

    fn close(&mut self) -> Result<(), String> {
        popup_state::close_popup(&self.live.popups)
    }
}
/// The platform half of the popup: the `textEdit` payload comes from the session's
/// own current selection (ADR-0021 D4). `about`/`options` need nothing.
pub(crate) struct SessionPopupOps<'a> {
    session: &'a CadSession,
}
impl PopupOps for SessionPopupOps<'_> {
    fn text_edit_payload(&self) -> Result<TextEditPayload, String> {
        let selected = self
            .session
            .selected_text_edit()
            .map_err(|reason| format!("popup.no_text_selection: {reason}"))?;
        TextEditPayload::from_selection(selected)
    }
}

// ---------------------------------------------------------------------------
// Input synthesis (the chrome's own events, until the front-end switch)
// ---------------------------------------------------------------------------
