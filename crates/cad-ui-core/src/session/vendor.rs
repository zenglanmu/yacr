//! Vendor-entity decoding pass state: the carrier-neutral half of the
//! **pending → records → apply** channel used by WebView-hosted plugins.
//!
//! # Why this lives in `cad-ui-core`
//!
//! The state machine has no Tauri, DOM, GPU or document authority: it is a
//! bounded token/frame validator plus the stable `vendor.*` refusal vocabulary.
//! Every carrier needs the **same** rules, so it lives here and is reused by
//! `cad-desktop-shell` (all `native-below` hosts) and by the `dom-canvas` wasm
//! session in `apps/app-web`. A per-carrier copy would drift on token, framing
//! and `applied` semantics.
//!
//! # The pass
//!
//! Tianzheng (`TCH_*`) and other vendor objects are opaque to the importer, and
//! the decoder is shipped as a WebView plugin (TypeScript or wasm). Neither a
//! native host nor a wasm session can call into the WebView plugin itself, so the
//! pass is deliberately **two-phase** and asynchronous:
//!
//! 1. a document opens and the importer copies every `TCH_*` record;
//! 2. the owner tick (native) / the open path (`dom-canvas`) stages those bytes
//!    and the next event flush emits
//!    `vendor-pending { token, generation, entities }`;
//! 3. the frontend asks `cad_vendor_records(token)` for the binary record frame,
//!    decodes it, and posts the binary result back through `cad_vendor_apply`;
//! 4. the carrier validates token/generation/limits and settles the pass; the
//!    next flush emits `vendor-settled { token, applied, diagnostics }`.
//!
//! # What a settled frame means
//!
//! ABI v1 carries real primitives. `applied` must equal the number of parsed
//! primitives, a pass with records may not settle as an empty success, and a
//! non-zero `applied` is therefore real derived geometry rather than a claim.
//! The primitives are display-only; `cad-db` stays authoritative.
//!
//! # Failure closure
//!
//! Every rejection is a stable `vendor.*` reason: unknown/stale token, already
//! settled, oversized payload, corrupt framing, unsupported ABI, or a count that
//! does not match the primitives. No partial result is accepted.

#![allow(unused_imports, unused_macros)]
use super::CadSession;

use std::fmt;
use std::sync::Arc;

use cad_app::vendor::{
    encode_records_frame, VendorEntityPrimitives, VendorPrimitive, VendorText,
    BLOCK_FIT_KNOWN_FLAGS, MAX_BLOCK_FIT_ANCHOR,
};
use cad_domain::Point3;
use serde::Serialize;

/// Version of the vendor wire frames. Bumped only for a breaking layout change.
pub use cad_app::vendor::{RECORDS_MAGIC, VENDOR_ABI_VERSION};

mod parse_semantics_frame;
mod result_magic;
#[cfg(test)]
#[path = "vendor_tests.rs"]
mod tests;
pub use parse_semantics_frame::{decode_base64, encode_base64, parse_semantics_frame};
pub(crate) use parse_semantics_frame::{parse_primitive, parse_result_frame, Cursor};
pub(crate) use result_magic::{finite, point, ParsedResult, VendorPass};
pub use result_magic::{
    VendorAck, VendorSettlement, VendorStatus, VendorStore, MAX_APPLIED, MAX_BLOCK_SCALE,
    MAX_DIAGNOSTICS, MAX_DIAGNOSTIC_BYTES, MAX_ENTITY_GROUPS, MAX_PRIMITIVE_COUNT,
    MAX_PRIMITIVE_POINTS, MAX_RESULT_BYTES, MAX_SEMANTICS_BYTES, MAX_SEMANTICS_ROWS,
    MAX_SEMANTICS_ROW_BYTES, MAX_SEMANTICS_SCHEMA, MAX_TEXT_BYTES, RESULT_MAGIC,
    SEMANTICS_RESULT_MAGIC,
};
