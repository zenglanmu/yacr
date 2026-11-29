//! `SemanticGeometry` ⇄ payload JSON (ADR-0037 D4, D8, D10).
//!
//! The format rules this module enforces:
//!
//! 1. **One object per element, keyed by class.** A geometry is written as
//!    `{"class": "<type_key>", <field>: <value>, …}` where the field set is
//!    exactly [`super::descriptor`]'s descriptor for that class. The Rust type is
//!    a view of that object, never the other way round.
//! 2. **Decoding is strict, in both directions.** An unknown `class`, a missing
//!    field and an unknown extra field are all errors. Refusing unknown fields
//!    is deliberate (ADR-0037 D11): the writer re-serializes whole entries, so a
//!    field it does not model would be silently dropped on the next save. A
//!    newer minor version is refused at the container level
//!    (`ymodel.unsupported_minor`) for the same reason; the two rules agree.
//! 3. **The derived caches are persisted verbatim.** `Dimension`, `Hatch`,
//!    `MultiLeader` and `Table` carry their `display` (and `measurement`)
//!    because Phase 1 has no replacement cache that reproduces them byte for
//!    byte (ADR-0037 D8). Restoring them goes through the owning module's
//!    `from_persisted`, never through a synthesizing/validating constructor.
//! 4. **Byte strings are lowercase hex.** [`super::descriptor::FieldKind::Bytes`]
//!    documents why; an odd length or an uppercase digit is refused.
//!
//! Numeric encoding (including the `{"$f64": …}` escape for `NaN`/`±inf` and
//! the canonical sorted key order) lives in [`super::json`]; the class registry
//! lives in [`super::descriptor`].
//!
//! # Layout
//!
//! * [`basic`] — the analytic primitives, text/shape/insert, opaque, compound,
//!   image and mask.
//! * [`mesh`] — meshes, sub-element sources and the whole 3D body / B-rep tree.
//! * [`mesh_pbr`] — the nested `cad:Mesh.pbr` material object (ADR-0039).
//! * [`dimension`], [`hatch`], [`multileader`], [`table`] — the four families
//!   with their nested definition types.
//!
//! Splitting them keeps every file inside the repository's 1000-line ceiling.

#![allow(unused_imports, unused_macros)]
use std::fmt;

use serde_json::{Map, Number, Value};

use crate::ymodel::id::{IdKind, PersistentId};
use crate::ymodel::json::{self, JsonError, ObjectReader};
use crate::SemanticGeometry;

mod attribute;
mod basic;
mod dimension;
mod hatch;
mod mesh;
mod mesh_pbr;
mod multileader;
mod table;
#[cfg(test)]
mod tests;

#[allow(clippy::module_inception)]
mod payload;
mod payload_error;
pub(crate) use payload::{as_array, decode_hex, decode_id_value, decode_u8x3, encode_hex};
pub use payload_error::{decode, encode, PayloadError};
pub(crate) use payload_error::{fields, id_ref_value, object};
