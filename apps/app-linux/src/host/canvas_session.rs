//! The `dom-canvas` **session descriptor relay** (ADR 0024 D2 / iron rule 8).
//!
//! On the `dom-canvas` carrier the wasm CAD session inside the WebView is the only
//! `cad-db` authority, so the native shell owns **no** document state: its own
//! `cad_status` honestly reports `documentLabel: null` (`unsupported_status`).
//! The chrome still has to *name* the open drawing, so the session reports an
//! opaque descriptor to this module ([`CANVAS_SESSION_STATUS_COMMAND`]); the host
//! stores it verbatim and relays it back as `cad_status.canvasSession`
//! (`crate::host::dispatch`).
//!
//! # Why this does not violate iron rule 8
//!
//! The stored value is **the session's own report, relayed unchanged**. The host
//! never opens the drawing, parses it, derives anything from it, validates
//! against it, or makes a decision with it — the value is display data with a
//! fixed shape (`label`, `batches`, `draws`), not a `cad-db`, not a scene and not
//! derived geometry. It is **bounded on arrival** ([`sanitize_label`],
//! [`saturate`]) so a buggy or hostile producer cannot make the host hold
//! unbounded memory, and it is forgotten on every event that already ends the
//! session ([`on_session_reset`]). There is nowhere in the shape to put file
//! paths or drawing content, and nothing here reads a file or a database.
//!
//! # One descriptor, no history
//!
//! The newest report replaces the previous one. A `dom-canvas` host keeps a single
//! descriptor because there is a single wasm session; a report from a session that
//! has been replaced must not be able to resurrect an old name (hence the reset
//! seam).
//!
//! # Wire
//!
//! `canvas_session_status` takes a flat JSON object
//! `{ label: string, batches: number, draws: number }`. Unknown extra keys are
//! ignored on purpose ([`CanvasSessionReport`] has no `deny_unknown_fields`), so
//! the wasm side can grow its report without breaking this host; missing keys
//! default to the honest zero/empty value instead of failing a display label.
//! On `native-below` the report is refused with the stable
//! `unsupported_on_surface_mode: …` reason: that carrier has a real session whose
//! own `cad_status` is the only status path, so a second one must not appear.

use std::sync::{Mutex, MutexGuard, OnceLock};

use crate::backend::{surface_mode, SurfaceMode};

/// The command the wasm session calls to report its own descriptor.
pub const CANVAS_SESSION_STATUS_COMMAND: &str = "canvas_session_status";

/// Upper bound of a relayed label, in **characters** (not bytes).
///
/// Chosen to cover a full path-less file name plus a suffix without letting a
/// report grow host memory: 260 characters is the conventional maximum for a
/// display name, and the clamp is applied before anything is stored.
pub const MAX_LABEL_CHARS: usize = 260;

/// Explicit marker appended when a label had to be truncated.
///
/// Truncation is marked rather than rejected: a display string is not a
/// correctness-critical input, and a rejected report would leave the chrome
/// nameless. The marker makes the shortening visible instead of silent.
pub const TRUNCATION_MARKER: &str = "[truncated]";

/// The relayed descriptor: exactly the three fields the report may carry.
///
/// This is a **reported descriptor**, never document state: no entity count, no
/// path, no selection, no geometry, no camera. The shape is asserted by
/// `the_host_stores_only_the_descriptor_shape`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct CanvasSessionDescriptor {
    /// The session's own display name for the open drawing, bounded by
    /// [`sanitize_label`].
    pub label: String,
    /// Batches the session has submitted, saturated to `u32`.
    pub batches: u32,
    /// Draws the session has issued, saturated to `u32`.
    pub draws: u32,
}

/// The wire body of a report, as the wasm session sends it.
///
/// Deliberately **not** `deny_unknown_fields`: the session owns this vocabulary
/// and may add fields; the host reads the three it understands and ignores the
/// rest. Counts are parsed as `u64` so a wider value from a growing session is
/// saturated by [`saturate`] instead of failing deserialization.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Deserialize)]
pub struct CanvasSessionReport {
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub batches: u64,
    #[serde(default)]
    pub draws: u64,
}

impl CanvasSessionReport {
    /// The bounded descriptor this report describes. Pure.
    pub fn descriptor(&self) -> CanvasSessionDescriptor {
        CanvasSessionDescriptor {
            label: sanitize_label(&self.label),
            batches: saturate(self.batches),
            draws: saturate(self.draws),
        }
    }
}

/// The acknowledgement returned to the reporting session.
///
/// `accepted` is what the caller checks; the echoed descriptor shows exactly what
/// the host stored after clamping, so a shortening is visible to the producer
/// instead of being guessed.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct CanvasSessionAck {
    pub accepted: bool,
    #[serde(flatten)]
    pub descriptor: CanvasSessionDescriptor,
}

/// The process-global descriptor slot.
///
/// A `Mutex<Option<_>>` is sufficient and intentional: this is one reported
/// display value, not a session, not a queue, not a document. It lives outside
/// `Shared` because it is host transport state (like the carrier itself) rather
/// than `cad-db` state, and because the reset seam is reached from the GTK/webview
/// hooks that do not all carry the shared-state handle.
#[derive(Debug, Default)]
pub struct CanvasSessionStore {
    slot: Mutex<Option<CanvasSessionDescriptor>>,
}

impl CanvasSessionStore {
    /// An empty store (no descriptor reported yet).
    pub fn new() -> Self {
        Self::default()
    }

    /// Store `descriptor` and return the stored value.
    pub fn report(&self, descriptor: CanvasSessionDescriptor) -> CanvasSessionDescriptor {
        let mut slot = self.lock();
        *slot = Some(descriptor.clone());
        descriptor
    }

    /// The last reported descriptor, if any.
    pub fn current(&self) -> Option<CanvasSessionDescriptor> {
        self.lock().clone()
    }

    /// Forget the descriptor (idempotent).
    pub fn clear(&self) {
        *self.lock() = None;
    }

    fn lock(&self) -> MutexGuard<'_, Option<CanvasSessionDescriptor>> {
        self.slot
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

static STORE: OnceLock<CanvasSessionStore> = OnceLock::new();

/// The process-global store the command and `cad_status` share.
pub fn global_store() -> &'static CanvasSessionStore {
    STORE.get_or_init(CanvasSessionStore::new)
}

/// Bound a reported label: drop control characters, then truncate with
/// [`TRUNCATION_MARKER`].
///
/// Control characters are removed rather than rejected because this is a display
/// string: a newline or an escape sequence must not reach the chrome, but it also
/// must not cost the user the name. Truncation counts **characters**, so a
/// multi-byte label is cut at a character boundary and stays valid UTF-8. An
/// empty label stays empty (the drawing is simply unnamed); nothing is invented.
pub fn sanitize_label(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .filter(|character| !character.is_control())
        .collect();
    if cleaned.chars().count() <= MAX_LABEL_CHARS {
        return cleaned;
    }
    let keep = MAX_LABEL_CHARS.saturating_sub(TRUNCATION_MARKER.chars().count());
    let mut clamped: String = cleaned.chars().take(keep).collect();
    clamped.push_str(TRUNCATION_MARKER);
    clamped
}

/// Saturate a reported count into the `u32` the descriptor promises.
pub fn saturate(value: u64) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

/// The explicit refusal for a report on a carrier that has no wasm session.
///
/// Pure and stable, mirroring `dispatch::native_session_refusal`: it names the
/// command, the carrier the report belongs to and the carrier the host runs, so a
/// caller never has to guess why nothing was stored.
pub fn report_refusal(mode: SurfaceMode) -> Option<String> {
    if mode == SurfaceMode::DomCanvas {
        return None;
    }
    Some(format!(
        "unsupported_on_surface_mode: {CANVAS_SESSION_STATUS_COMMAND} is a surfaceMode={} report, \
         and this host runs {} (its native session reports the document through the one cad_status \
         path, so no second status path is kept)",
        SurfaceMode::DomCanvas.wire_name(),
        mode.wire_name()
    ))
}

/// Store a report on `mode`'s behalf, or refuse it explicitly.
///
/// Mode and store are parameters (not globals) so the round-trip and the refusal
/// are unit-tested without installing a process-wide carrier.
pub fn report_for(
    mode: SurfaceMode,
    store: &CanvasSessionStore,
    wire: &CanvasSessionReport,
) -> Result<CanvasSessionAck, String> {
    if let Some(reason) = report_refusal(mode) {
        // No silent success: a refused report stores nothing.
        return Err(reason);
    }
    let descriptor = store.report(wire.descriptor());
    Ok(CanvasSessionAck {
        accepted: true,
        descriptor,
    })
}

/// Store a report on the installed carrier.
pub fn report(wire: &CanvasSessionReport) -> Result<CanvasSessionAck, String> {
    report_for(surface_mode(), global_store(), wire)
}

/// The descriptor `cad_status` relays, or `None` before the first report.
pub fn current_descriptor() -> Option<CanvasSessionDescriptor> {
    global_store().current()
}

/// The reset seam: forget the descriptor on an event that ends the session.
///
/// Called from the **same** hooks that already reset the shell state (page reload,
/// renderer crash, process exit), so a stale drawing name cannot outlive the
/// session that reported it. Idempotent; the trigger is logged for evidence.
pub fn on_session_reset(trigger: &str) {
    global_store().clear();
    eprintln!("[probe] canvas session descriptor cleared trigger={trigger}");
}

/// `canvas_session_status` command body (the `#[tauri::command]` wrapper lives in
/// [`super::dispatch`], with the other host commands).
///
/// Takes the raw invoke body so the **flat** object
/// `{ label, batches, draws }` is parsed by [`CanvasSessionReport`], which ignores
/// unknown keys (see the module docs). Tauri's per-argument deserialization cannot
/// express that tolerance for a flat object, and nesting the report under an extra
/// key would change the wire the session sends.
///
/// On `native-below` the promise is rejected with [`report_refusal`]'s reason;
/// nothing is stored.
pub fn report_from_body(body: &tauri::ipc::InvokeBody) -> Result<CanvasSessionAck, String> {
    let wire: CanvasSessionReport = match body {
        tauri::ipc::InvokeBody::Json(value) => {
            serde_json::from_value(value.clone()).map_err(|error| {
                format!("{CANVAS_SESSION_STATUS_COMMAND}: malformed report: {error}")
            })?
        }
        _ => {
            return Err(format!(
                "{CANVAS_SESSION_STATUS_COMMAND}: expected a JSON report object"
            ))
        }
    };
    report(&wire)
}

#[cfg(test)]
mod tests;
