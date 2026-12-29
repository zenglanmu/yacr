//! Vendor transport for every **native** Tauri carrier.
//!
//! The carrier-neutral state machine (tokens, ABI v1 frames, `applied` rules and
//! the `vendor.*` refusals) lives in
//! [`cad_ui_core::session::vendor`]. This module only adds the two things a
//! Tauri host owns:
//!
//! * the three `#[tauri::command]` wrappers over [`Shared::vendor`];
//! * the owner-tick staging helper and the composed registration list.
//!
//! # Which carriers use it
//!
//! * `app-linux` (`native-below`) routes the names here; its `dom-canvas` branch
//!   refuses them explicitly because the wasm session owns the document there.
//! * `app-windows`, `app-macos` and `app-android` are always `native-below`, so
//!   they register [`register_commands_with_vendor`] and stage from their tick.
//! * `dom-canvas` (X11/XWayland, Web) does **not** use this module; it serves the
//!   same three names from the wasm session (`apps/app-web`) and the shared
//!   state machine, so the protocol cannot drift.
//!
//! A host that never registers these commands must never enable the store: an
//! enabled store emits `vendor-pending`, and the frontend would then call a
//! command that does not exist.

use std::sync::{Arc, Mutex};

use cad_app::vendor::VendorRepresentationStore;
use cad_app::VendorRecord;
use cad_ui_core::session::CadSession;
use tauri::ipc::Invoke;

use crate::state::{lock, ProbeShared, Shared};

pub use cad_ui_core::session::vendor::*;

/// Fetch the binary vendor record frame for one pass.
pub const CAD_VENDOR_RECORDS_COMMAND: &str = "cad_vendor_records";

/// Settle one pass with the plugin's binary result frame (base64 in JSON).
pub const CAD_VENDOR_APPLY_COMMAND: &str = "cad_vendor_apply";

/// Recover the active pass after a late frontend connection.
pub const CAD_VENDOR_STATUS_COMMAND: &str = "cad_vendor_status";

/// One settled derived-representation snapshot awaiting the owner tick.
#[derive(Debug, Clone)]
pub struct PendingVendorRepresentation {
    pub token: u64,
    pub generation: u64,
    pub store: Arc<VendorRepresentationStore>,
    /// Optional world-space 3D snapshot (same pass, separate revision).
    pub spatial: Option<Arc<VendorRepresentationStore>>,
}

/// Whether `name` is one of this module's three commands.
pub fn is_vendor_command(name: &str) -> bool {
    matches!(
        name,
        CAD_VENDOR_RECORDS_COMMAND | CAD_VENDOR_APPLY_COMMAND | CAD_VENDOR_STATUS_COMMAND
    )
}

/// Stage the records the owner tick took from the last import.
///
/// `Some([])` is a **new document with no vendor objects**: the previous pass is
/// cleared, so an old token can never settle into the replacement document. A
/// staging failure is reported through the next `vendor-settled` event instead of
/// being dropped.
pub fn stage_from_tick(shared: &Arc<Mutex<Shared>>, records: Option<Vec<VendorRecord>>) -> bool {
    let Some(records) = records else {
        return false;
    };
    let mut state = lock(shared);
    // A published document starts with no derived geometry. The old snapshot is
    // cleared on the next tick even when the new document has vendor records;
    // the plugin's apply installs the replacement later.
    state.vendor_representations_clear = true;
    state.vendor_pending_representations = None;
    state.vendor_pending_semantics = None;
    state.vendor_last_ack = None;
    if records.is_empty() {
        state.vendor.clear();
        return false;
    }
    if let Err(reason) = state.vendor.stage(records) {
        state.vendor.report_failure(reason);
    }
    state.vendor.is_pending()
}

/// Stage the semantics rows loaded from a `.ymodel` as one `YANS` pass.
///
/// Same contract as [`stage_from_tick`], but the input is the persisted row
/// array instead of raw DWG records (ADR-0030 D8). Returns whether a pass is
/// now pending (the owner tick sets `documentReady = false`).
pub fn stage_semantics_from_tick(
    shared: &Arc<Mutex<Shared>>,
    rows: Option<Vec<serde_json::Value>>,
) -> bool {
    let Some(rows) = rows else {
        return false;
    };
    let mut state = lock(shared);
    state.vendor_representations_clear = true;
    state.vendor_pending_representations = None;
    state.vendor_pending_semantics = None;
    state.vendor_last_ack = None;
    if rows.is_empty() {
        state.vendor.clear();
        return false;
    }
    if let Err(reason) = state.vendor.stage_semantics(rows) {
        state.vendor.report_failure(reason);
    }
    state.vendor.is_pending()
}

/// One owner-tick vendor step for every native host.
///
/// Takes the current document's input (semantics rows for a `.ymodel`, raw
/// records for an import), stages it, applies any settled rows/snapshot, and
/// publishes the real readiness: `documentReady` is false exactly while a pass is
/// pending (ADR-0030 D9). A host with no input and no pass simply reports ready.
pub fn tick(shared: &Arc<Mutex<Shared>>, session: &CadSession) {
    let semantics = session.take_vendor_semantics();
    let records = session.take_vendor_records();
    if let Some(rows) = semantics {
        stage_semantics_from_tick(shared, Some(rows));
    } else {
        stage_from_tick(shared, records);
    }
    apply_pending_representations(shared, session);
    let ready = !lock(shared).vendor.is_pending();
    session.set_document_ready(ready);
    // Keep the mirrored status consistent before this tick's event flush; the
    // next status projection would otherwise carry the previous `false`.
    if let Some(status) = lock(shared).shell.cad_status.as_mut() {
        status.document_ready = ready;
    }
}

/// Apply the snapshots the owner tick owes to the render session.
///
/// The command runs on a worker thread and only stores the snapshot; this runs
/// on the owner thread, where `CadSession` lives. A snapshot whose pass is no
/// longer active (the user opened another document) is dropped.
pub fn apply_pending_representations(shared: &Arc<Mutex<Shared>>, session: &CadSession) {
    let (clear, pending, active, semantics) = {
        let mut state = lock(shared);
        (
            std::mem::take(&mut state.vendor_representations_clear),
            state.vendor_pending_representations.take(),
            state.vendor.active(),
            state.vendor_pending_semantics.take(),
        )
    };
    // Persist the plugin's version-independent rows before display. A failure is
    // named on the last acknowledgement (the pass itself already settled) rather
    // than silently dropping the archive data.
    if let Some((token, generation, rows)) = semantics {
        // A pass for a document the user already replaced must never write its
        // rows into the new document.
        if active == Some((token, generation)) {
            if let Err(error) = session.apply_vendor_semantics(rows) {
                let mut state = lock(shared);
                if let Some(ack) = state.vendor_last_ack.as_mut() {
                    ack.accepted = false;
                    ack.diagnostics.push(error);
                }
            }
        }
    }
    if clear {
        session.set_vendor_representations(None);
    }
    let Some(pending) = pending else {
        return;
    };
    if active == Some((pending.token, pending.generation)) {
        session.set_vendor_view_representations(Some(pending.store), pending.spatial);
    }
}

/// `cad_vendor_records`: return the ABI v1 records frame as raw bytes.
///
/// The response is a `tauri::ipc::Response`, so the frontend receives an
/// `ArrayBuffer` instead of a JSON number array (see the Tauri v2 raw-response
/// path). A stale token is rejected with a stable `vendor.*` reason.
#[tauri::command]
pub fn cad_vendor_records(
    shared: tauri::State<'_, ProbeShared>,
    token: u64,
) -> Result<tauri::ipc::Response, String> {
    let frame = lock(&shared.0).vendor.records_frame(token)?;
    Ok(tauri::ipc::Response::new(frame))
}

/// `cad_vendor_apply`: validate and settle one pass.
///
/// `payload` is the base64 of the binary result frame. Base64 is used because
/// Tauri's raw **request** body is unavailable on Android; the response direction
/// still uses `ArrayBuffer`.
#[tauri::command]
pub fn cad_vendor_apply(
    shared: tauri::State<'_, ProbeShared>,
    token: u64,
    generation: u64,
    payload: String,
    semantics: Option<String>,
    spatial: Option<String>,
) -> Result<VendorAck, String> {
    let mut state = lock(&shared.0);
    let settlement = state
        .vendor
        .settle_base64_full(token, generation, &payload)?;
    let store = Arc::new(VendorRepresentationStore::new(token, settlement.primitives));
    let mut ack = settlement.ack;
    // Optional world-space 3D snapshot: validated against the same pass, but a
    // bad/absent spatial frame never blocks the plan view. The high revision
    // bit keeps the two snapshots distinguishable in the scene version even
    // though both belong to the same pass token.
    let spatial = match spatial {
        None => None,
        Some(encoded) => {
            spatial_store_from_base64(&state.vendor, token, generation, &encoded, &mut ack)
        }
    };
    state.vendor_pending_representations = Some(PendingVendorRepresentation {
        token,
        generation,
        store,
        spatial,
    });
    // Semantics are optional and validated independently: a display pass is
    // never blocked by a bad/missing semantics frame, and a bad frame never
    // writes a partial table (ADR-0030 D8).
    if let Some(encoded) = semantics {
        match cad_ui_core::session::vendor::decode_base64(&encoded).and_then(|bytes| {
            cad_ui_core::session::vendor::parse_semantics_frame(&bytes, token, generation)
        }) {
            Ok(rows) => {
                state.vendor_pending_semantics = Some((token, generation, rows));
            }
            Err(error) => ack.diagnostics.push(error),
        }
    }
    state.vendor_last_ack = Some(ack.clone());
    Ok(ack)
}

/// Validate an optional `spatial` (`YANR`) frame for the active pass and build
/// its store.
///
/// The spatial frame is validated against the same pass token/generation as
/// the plan frame; a bad or empty spatial frame is reported on the ack and
/// yields `None` (the plan snapshot stays installed and 3D falls back to it),
/// never a failed plan settlement. The high revision bit keeps the spatial
/// store distinguishable from the plan store in the scene version even though
/// both carry the same pass token.
pub(crate) fn spatial_store_from_base64(
    vendor: &VendorStore,
    token: u64,
    generation: u64,
    encoded: &str,
    ack: &mut VendorAck,
) -> Option<Arc<VendorRepresentationStore>> {
    match vendor.validate_extra_base64(token, generation, encoded) {
        Ok(extra) if !extra.primitives.is_empty() => Some(Arc::new(
            VendorRepresentationStore::new(token | (1u64 << 63), extra.primitives),
        )),
        Ok(_) => None,
        Err(error) => {
            ack.diagnostics.push(error);
            None
        }
    }
}

/// `cad_vendor_status`: the active pass descriptor, or explicit nulls.
#[tauri::command]
pub fn cad_vendor_status(shared: tauri::State<'_, ProbeShared>) -> Result<VendorStatus, String> {
    Ok(lock(&shared.0).vendor.status())
}

/// The three vendor commands as one typed handler.
///
/// Separate so a host that owns a larger dispatch table (Linux, Android) can
/// route to it without a second `generate_handler!` list.
pub fn register_vendor_commands<R: tauri::Runtime>(
) -> impl Fn(Invoke<R>) -> bool + Send + Sync + 'static {
    tauri::generate_handler![cad_vendor_records, cad_vendor_apply, cad_vendor_status]
}

/// The shared command set **plus** the vendor transport and plugin manager.
///
/// This is what a host whose every carrier is `native-below` registers. The
/// command name is read before `invoke` is moved, so each handler only sees its
/// own names and the shared handler stays byte-for-byte unchanged. The five
/// plugin commands are shell capability (not CAD wire commands), so they are
/// composed here rather than added to the shared registry.
pub fn register_commands_with_vendor<R: tauri::Runtime>(
) -> impl Fn(Invoke<R>) -> bool + Send + Sync + 'static {
    let shared = crate::commands::register_commands::<R>();
    let vendor = register_vendor_commands::<R>();
    let plugins = crate::plugins::register_plugin_commands::<R>();
    let mcp = crate::mcp::register_mcp_commands::<R>();
    let release = crate::release::register_release_commands::<R>();
    move |invoke: Invoke<R>| {
        let command = invoke.message.command().to_string();
        if is_vendor_command(&command) {
            vendor(invoke)
        } else if crate::mcp::is_mcp_command(&command) {
            mcp(invoke)
        } else if crate::plugins::is_plugin_command(&command) {
            // The plugin registry is a shell capability too, but its five
            // commands are not part of the shared CAD wire registry.
            plugins(invoke)
        } else if crate::release::is_release_command(&command) {
            // The release page is a shell capability (fixed URL, no arguments);
            // every native carrier registers it, and a carrier without an opener
            // refuses by name instead of falling through to the shared handler.
            release(invoke)
        } else {
            shared(invoke)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_three_names_are_vendor_commands() {
        assert!(is_vendor_command(CAD_VENDOR_RECORDS_COMMAND));
        assert!(is_vendor_command(CAD_VENDOR_APPLY_COMMAND));
        assert!(is_vendor_command(CAD_VENDOR_STATUS_COMMAND));
        assert!(!is_vendor_command("cad_status"));
        assert!(!is_vendor_command("cad_command"));
        assert!(!is_vendor_command(""));
    }

    fn record() -> VendorRecord {
        VendorRecord {
            class_name: "TCH_WALL".to_string(),
            handle: 0x2c,
            dwg_version: 1027,
            source: cad_app::VendorSource::UnknownEntity,
            main: vec![0x06],
            main_bits: 8,
            text: Vec::new(),
            text_bits: 0,
            handle_stream: Vec::new(),
            handle_bits: 0,
            main_skip_bits: 0,
            text_skip_bits: 0,
            handle_skip_bits: 0,
            references: Vec::new(),
            xdata: Vec::new(),
        }
    }

    #[test]
    fn a_new_document_without_vendor_objects_clears_the_previous_pass() {
        let shared = Arc::new(Mutex::new(Shared::new(
            cad_ui_core::launch::LaunchOptions::default(),
        )));
        lock(&shared).vendor.enable();
        stage_from_tick(&shared, Some(vec![record()]));
        assert!(lock(&shared).vendor.active().is_some());
        // `Some([])` is a real new-document answer: the old token must not
        // survive into the replacement.
        stage_from_tick(&shared, Some(Vec::new()));
        assert_eq!(lock(&shared).vendor.active(), None);
        // `None` is "nothing new", not a clear.
        stage_from_tick(&shared, None);
        assert_eq!(lock(&shared).vendor.active(), None);
    }

    /// One ABI v1 `YANR` result frame with one entity and one Z-extended segment.
    fn segment_result_frame(token: u64, generation: u64, handle: u64, z: f64) -> Vec<u8> {
        let mut frame = Vec::new();
        frame.extend_from_slice(&RESULT_MAGIC.to_le_bytes());
        frame.extend_from_slice(&VENDOR_ABI_VERSION.to_le_bytes());
        frame.extend_from_slice(&token.to_le_bytes());
        frame.extend_from_slice(&generation.to_le_bytes());
        frame.extend_from_slice(&0u32.to_le_bytes()); // status ok
        frame.extend_from_slice(&1u32.to_le_bytes()); // applied = one primitive
        frame.extend_from_slice(&0u32.to_le_bytes()); // diagnostics
        frame.extend_from_slice(&1u32.to_le_bytes()); // entity groups
        frame.extend_from_slice(&handle.to_le_bytes());
        frame.extend_from_slice(&1u32.to_le_bytes()); // primitives
        frame.push(1u8); // kind 1 = segments
        frame.extend_from_slice(&2u32.to_le_bytes()); // two points
        for (x, y, zz) in [(0.0, 0.0, 0.0), (10.0, 0.0, z)] {
            for value in [x, y, zz] {
                frame.extend_from_slice(&value.to_le_bytes());
            }
        }
        frame
    }

    #[test]
    fn a_spatial_frame_is_validated_against_the_pass_and_becomes_the_3d_store() {
        let mut vendor = VendorStore::default();
        vendor.enable();
        vendor.stage(vec![record()]).expect("stage");
        let (token, generation) = vendor.active().expect("active pass");

        // The plan frame settles the pass; the spatial frame is validated
        // against the same token/generation without settling it again.
        let plan = segment_result_frame(token, generation, 0x2c, 0.0);
        vendor
            .settle_base64_full(token, generation, &encode_base64(&plan))
            .expect("plan settles");
        let mut ack = VendorAck {
            accepted: true,
            applied: 1,
            diagnostics: Vec::new(),
        };
        let spatial = segment_result_frame(token, generation, 0x2c, 3000.0);
        let store = spatial_store_from_base64(
            &vendor,
            token,
            generation,
            &encode_base64(&spatial),
            &mut ack,
        )
        .expect("spatial frame accepted");
        assert_eq!(
            store.revision(),
            token | (1u64 << 63),
            "the spatial store carries the high revision bit"
        );
        assert_eq!(store.primitive_count(), 1);
        let primitives = store.for_source_handle("2C").expect("2C primitives");
        assert!(
            primitives.iter().any(|primitive| matches!(
                primitive,
                cad_app::vendor::VendorPrimitive::Segments(points)
                    if points.iter().any(|point| point.z == 3000.0)
            )),
            "the spatial geometry keeps its world Z"
        );
        assert!(ack.diagnostics.is_empty());

        // A stale token rejects the spatial frame with a diagnostic; the plan
        // snapshot is unaffected (the caller keeps using it in 3D).
        let mut stale_ack = ack.clone();
        assert!(spatial_store_from_base64(
            &vendor,
            token + 1,
            generation,
            &encode_base64(&spatial),
            &mut stale_ack,
        )
        .is_none());
        assert!(stale_ack
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic == "vendor.stale_token"));
    }
}
