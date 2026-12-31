//! Public proxy cache decoding only; raw DWG records are not graphic_data.
//!
//! Spec v2.0 §7.2. The metafile framing is the same one acadrust 0.6.3 parses
//! (`total_size: u32`, `record_count: u32`, then per record `size: u32`,
//! `type: u32`, payload). Only opcodes we have real evidence for are decoded:
//! the legacy type 21 (`FillOff`) and type 36 (Unicode text), plus the typed
//! `ProxyGraphicCommand` records acadrust 0.7.0 types (Circle, Polyline, Mesh,
//! Shell, XLine, Ray, LwPolyline, trait/state commands and text commands), see
//! `records.rs`. Records decoded with evidence but without a render target are
//! retained verbatim and reported as `Partial`. An unknown opcode may change
//! state for all following records, so replay stops emitting geometry and the
//! output is marked incomplete. Nothing is guessed, and raw DWG records are
//! never mixed into `graphic_data`.
//!
//! # Fail-closed contract
//!
//! Any record we cannot decode with evidence — unknown opcode, malformed
//! payload, over-limit vertex budget, or a decoder chain deeper than
//! [`DecodeLimits::max_stack_depth`] — is reported as
//! [`Completeness::Partial`]/[`Completeness::Missing`] and the *raw payload is
//! retained* in [`ProxyOutput::unsupported`]. We never emit partially-wrong
//! geometry: a record either decodes fully under the documented layout or it is
//! reported as unsupported. See `docs/proxy-support.md` for the per-opcode
//! evidence table.

#![allow(unused_imports, unused_macros)]
use cad_domain::*;

pub mod metafile;

mod records;

#[path = "lib/lib_decode_limits.rs"]
mod lib_decode_limits;
#[path = "lib/lib_new.rs"]
mod lib_new;
#[cfg(test)]
mod tests;
pub(crate) use lib_decode_limits::decode_unicode_text;
pub use lib_decode_limits::{
    DecodeLimits, KnownOpcodeDecoder, ProxyOutput, ProxyPlayer, ProxyRecord, ProxyRecordDecoder,
    ProxySource, ReplayState, RetainedRecord, UnsupportedRecord,
};
pub(crate) use lib_new::vertex_count;
