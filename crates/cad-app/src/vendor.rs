//! Vendor display-representation data shared by every carrier.
//!
//! The WebView plugin decodes `TCH_*` bytes into primitives; the host never
//! writes them to `cad-db`. This module owns the two carrier-neutral pieces:
//!
//! * the **derived representation store** keyed by the source entity handle, and
//! * the **records frame encoder** (the WebView plugin's input ABI).
//!
//! The result-frame parser lives in [`cad_ui_core::session::vendor`] because it
//! validates the token/generation state machine; the primitive types here are what
//! the scene assembly consumes.
//!
//! # Authority
//!
//! The original `DbEntity` stays authoritative. A store entry is a display cache
//! for one source handle: picking/selection keeps the source entity id, and
//! save/export never sees these primitives. The host builds a new immutable store
//! per successful plugin pass and swaps it in; a document replacement clears it.

use std::collections::HashMap;
use std::sync::Arc;

use cad_domain::Point3;

use crate::VendorRecord;
include!("vendor_abi.rs");
include!("store_keyed.rs");
