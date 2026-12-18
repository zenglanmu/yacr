#![allow(unused_imports, unused_macros)]
use super::*;

/// A store that serves the vendor commands (see the module docs).
pub(crate) fn enabled_store() -> VendorStore {
    let mut store = VendorStore::default();
    store.enable();
    store
}
/// Run `f` over the this-instance store.
pub(crate) fn with_store<T>(f: impl FnOnce(&mut VendorStore) -> T) -> T {
    STORE.with(|store| f(&mut store.borrow_mut()))
}
/// Stage the records copied by the last successful import.
///
/// `None` is "nothing new" (the import produced no records for this open) and is
/// left alone. `Some([])` is a **new document with no vendor objects**: the
/// previous pass is cleared, so an old token can never settle into the replacement
/// document. A non-empty batch is staged, and a staging refusal is reported
/// through the next `vendor-settled` event instead of being dropped.
pub(crate) fn stage(records: Option<Vec<VendorRecord>>) {
    let Some(records) = records else {
        return;
    };
    LAST_ACK.with(|ack| *ack.borrow_mut() = None);
    if records.is_empty() {
        with_store(|store| store.clear());
        return;
    }
    let outcome = with_store(|store| store.stage(records));
    if let Err(reason) = outcome {
        with_store(|store| store.report_failure(reason));
    }
}
/// Stage the `tables/vendor.json` rows of an opened `.ymodel` as one `YANS`
/// pass (ADR-0030 D8). Same empty/`None` contract as [`stage`].
pub(crate) fn stage_semantics(rows: Option<Vec<serde_json::Value>>) {
    let Some(rows) = rows else {
        return;
    };
    LAST_ACK.with(|ack| *ack.borrow_mut() = None);
    if rows.is_empty() {
        with_store(|store| store.clear());
        return;
    }
    if let Err(reason) = with_store(|store| store.stage_semantics(rows)) {
        with_store(|store| store.report_failure(reason));
    }
}
/// Whether a vendor pass is currently armed and unsettled.
pub(crate) fn is_pending() -> bool {
    with_store(|store| store.is_pending())
}
/// Overlay the live vendor stage / terminal summary onto a status snapshot.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))] // native: tests only
pub(crate) fn overlay_open(status: &mut CadStatus) {
    if is_pending() {
        status.open_progress = Some(CadOpenProgress {
            stage: CadOpenStage::VENDOR.to_string(),
            phase: Some("decode".to_string()),
            done: 0,
            total: Some(u64::from(with_store(|store| store.entities()))),
            unit: CadOpenStage::UNIT_VENDOR_RECORDS.to_string(),
            cancellable: false,
        });
        status.document_ready = false;
        status.open_summary = None;
        return;
    }
    let ack = LAST_ACK.with(|ack| ack.borrow().clone());
    let Some(ack) = ack else {
        return;
    };
    let (Some(label), Some(entities)) = (status.document_label.clone(), status.entity_count) else {
        return;
    };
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
        CadVendorOpenStatus::UNSUPPORTED
    };
    status.open_summary = Some(CadOpenSummary::new(
        label,
        entities,
        CadVendorSummary::new(vendor_status, ack.applied, ack.diagnostics.clone()),
    ));
}
/// Take the vendor events the next flush owes, in their frozen order.
///
/// `vendor-pending` first, then `vendor-settled`: each is reported at most once
/// per pass, so a flush that runs twice cannot duplicate either.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))] // native: tests only
pub(crate) fn take_event_kinds() -> Vec<CadEventKind> {
    with_store(|store| {
        let mut kinds = Vec::new();
        if let Some((token, generation, entities)) = store.announce_pending() {
            kinds.push(CadEventKind::VendorPending {
                token,
                generation,
                entities,
            });
        }
        if let Some((token, ack)) = store.take_unreported() {
            kinds.push(CadEventKind::VendorSettled {
                token,
                applied: ack.applied,
                diagnostics: ack.diagnostics,
            });
        }
        kinds
    })
}
/// The ABI v1 records frame for `token`, or the store's stable refusal.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))] // native: tests only
pub(crate) fn records_frame(token: u64) -> Result<Vec<u8>, String> {
    with_store(|store| store.records_frame(token))
}
/// Settle the active pass from a base64-encoded result frame, discarding the
/// primitives (tests/back-compat; the export uses the full settlement).
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))] // native: tests only
pub(crate) fn settle_base64(
    token: u64,
    generation: u64,
    payload: &str,
) -> Result<VendorAck, String> {
    settle_base64_full(token, generation, payload).map(|settlement| settlement.ack)
}
/// Settle the active pass from a base64-encoded result frame.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))] // native: tests only
pub(crate) fn settle_base64_full(
    token: u64,
    generation: u64,
    payload: &str,
) -> Result<cad_ui_core::session::vendor::VendorSettlement, String> {
    with_store(|store| store.settle_base64_full(token, generation, payload))
}
/// The active pass descriptor as JSON (explicit `null`s when nothing is armed).
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))] // native: tests only
pub(crate) fn status_json() -> String {
    let status: VendorStatus = with_store(|store| store.status());
    serde_json::to_string(&status).expect("VendorStatus is a plain JSON value")
}
/// `cad_vendor_records`: the ABI v1 record frame, or a stable `vendor.*` reason.
///
/// Answers a `Uint8Array` on the JS side (wasm-bindgen's mapping of `Vec<u8>`),
/// which the browser transport converts to an `ArrayBuffer` for the plugin. It
/// never answers an empty buffer for a refused/stale token: that would look like
/// "a document with no vendor objects".
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn vendor_records(token: u64) -> Result<Vec<u8>, wasm_bindgen::JsValue> {
    records_frame(token).map_err(|message| wasm_bindgen::JsValue::from_str(&message))
}
/// `cad_vendor_apply`: validate and settle one pass, answering the JSON ack.
///
/// `payload` is the base64 of the plugin's binary result frame (base64 because
/// the browser transport already carries the apply body as JSON text). A stale
/// token/generation or a corrupt frame is refused with the store's stable
/// `vendor.*` reason and does **not** settle the pass. A valid frame installs its
/// primitives as the session's derived display snapshot (never `cad-db`).
///
/// A **settled** pass is flushed here, before the answer returns: unlike a native
/// host there is no owner tick to emit `vendor-settled` later, and waiting for the
/// next `frame()` would leave the chrome's pass pending for one more animation
/// frame. A refused frame settles nothing, so nothing is flushed (the diagnostic
/// is the rejection itself). The records/status exports stay side-effect free.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn vendor_apply(
    token: u64,
    generation: u64,
    payload: &str,
    semantics: Option<String>,
    spatial: Option<String>,
) -> Result<String, wasm_bindgen::JsValue> {
    let settlement = settle_base64_full(token, generation, payload)
        .map_err(|message| wasm_bindgen::JsValue::from_str(&message))?;
    let store = Arc::new(VendorRepresentationStore::new(token, settlement.primitives));
    let mut ack = settlement.ack;
    let spatial_store = match spatial {
        None => None,
        Some(encoded) => {
            match with_store(|store| store.validate_extra_base64(token, generation, &encoded)) {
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
    };
    crate::page::apply_vendor_representations(Some(store), spatial_store);
    // Semantics are validated independently: a bad/missing frame never blocks
    // display, and a bad frame never writes a partial table (ADR-0030 D8).
    if let Some(encoded) = semantics {
        match cad_ui_core::session::vendor::decode_base64(&encoded).and_then(|bytes| {
            cad_ui_core::session::vendor::parse_semantics_frame(&bytes, token, generation)
        }) {
            Ok(rows) => {
                if let Err(error) = crate::page::apply_vendor_semantics(rows) {
                    ack.accepted = false;
                    ack.diagnostics.push(error);
                }
            }
            Err(error) => ack.diagnostics.push(error),
        }
    }
    LAST_ACK.with(|stored| *stored.borrow_mut() = Some(ack.clone()));
    crate::page::set_document_ready(true);
    crate::events::flush_live();
    Ok(serde_json::to_string(&ack).expect("VendorAck is a plain JSON value"))
}
/// `cad_vendor_status`: the active pass descriptor, for a chrome that connected
/// after the `vendor-pending` frame.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn vendor_status() -> String {
    status_json()
}
