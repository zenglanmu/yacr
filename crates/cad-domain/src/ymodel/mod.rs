//! ymodel: the persistent document model (ADR-0037).
//!
//! This module owns the pieces of the on-disk format that are *not* a view of
//! `cad-db` state: stable identity kinds, the document header, the class
//! descriptor registry, and the JSON codecs that both the store and the
//! connectors share.
//!
//! It contains no I/O. Reading and writing `.ymodel` archives lives in
//! `cad-store-zip`, which is deliberately not reachable from any `cad-*`
//! shared layer (`scripts/check-architecture.py`).
//!
//! Two rules from the ADR are enforced here rather than left to convention:
//!
//! 1. Identity kinds and their numeric values are part of the file format.
//!    They are never renumbered and never reused.
//! 2. A persisted identifier is always ≤ 2^53 so JSON numbers stay exact in
//!    f64-based tooling (`jq`, browser `JSON.parse`). Larger identifiers must
//!    be written as strings by the codec that owns them.
//!
//! Modules:
//!
//! * [`id`] — the identity kinds and the `(kind << 45) | seq` persistent id.
//! * [`json`] — the numeric codec: the `NaN`/`±inf` escape and the canonical
//!   (sorted) key order of every entry this format writes.
//! * [`header`] — `document.json`: units, identity, resource keys and the
//!   persisted id high-water marks.
//! * [`descriptor`] — the class registry: one class per `SemanticGeometry`
//!   variant plus the database-owned `cad:Element` envelope.
//! * [`payload`] — `SemanticGeometry` ⇄ payload JSON, strict in both directions
//!   and a fixed point.

pub mod descriptor;
pub mod header;
mod header_domain;
pub mod id;
pub mod json;
pub mod payload;

pub use descriptor::{
    all as all_classes, by_class_id, by_type_key, ClassDescriptor, ClassId, FieldDescriptor,
    FieldKind, SchemaId, CAD_ELEMENT, CLASSES, ELEMENT_SCHEMA, GEOMETRY_SCHEMA,
};
pub use header::{DocumentHeader, HeaderError, IdCounters, COUNTER_CEILING};
pub use id::{
    shard_of, IdKind, ModelKey, PersistentId, PersistentIdOf, Shard, MAX_ID, MAX_SEQ, SEQ_BITS,
    SHARD_ELEMENTS,
};
pub use json::{decode_f64, decode_point3, encode_f64, encode_point3, JsonError};
pub use payload::{decode as decode_payload, encode as encode_payload, PayloadError};
include!("format_name.rs");
include!("format_minor.rs");
include!("markers_unsupported.rs");
