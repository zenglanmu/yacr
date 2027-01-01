//! Elements row codecs: `serde_json::Value` ⇄ rows.
//!
//! Crate-private on purpose: only [`super::DocumentSnapshot`] crosses the store
//! boundary, so a store can never invent a payload shape the database does not
//! understand.
//!
//! One row is one [`super::ElementSnapshot::payload`]: the `cad:Element` envelope
//! of [`cad_domain::ymodel::descriptor::CAD_ELEMENT`] plus the element's geometry
//! payload (ADR-0037 D4/D8/D10). The field set is exactly the descriptor's:
//!
//! ```text
//! {"class":"cad:Element", "type_key":…, "space":…, "layer":…,
//!  "source_handle":…, "invisible":…, "render_attributes":…, "geometry":…}
//!
//! space: {"kind":"model"} | {"kind":"paper","id":<LayoutId>}
//!      | {"kind":"block","id":<BlockId>}     ids are persistent composites
//! ```
//!
//! Contract rules: (1) every identifier is a `(kind << 45) | seq` persistent id
//! ([`cad_domain::ymodel::PersistentId`]) and decoding checks the family, so an
//! entity id in `layer` is refused — a bare sequence would collide on disk;
//! (2) `space` is tagged because a Model id alone cannot tell paper from block,
//! and `"model"` carries no id (one there is an unknown field); (3) enum variants
//! are tagged objects with stable string tags (`{"kind":"explicit","value":…}`),
//! never `Debug` output; (4) numbers go through [`cad_domain::ymodel::json`], so
//! a legacy non-finite value survives as `{"$f64":"nan"}`; (5) decoding refuses
//! a missing field, an extra field, an unknown class or tag and a wrong JSON
//! type, because the writer re-serializes whole shards (ADR-0037 D11).
//!
//! # What a row does *not* carry
//!
//! The element's identity is the shard key ([`super::ElementSnapshot::id`]), not
//! a payload field; [`decode`] leaves sequence 0 for the hydrate path to replace.
//! `draw_order` and `DbObject::revision` are runtime values too: decode uses the
//! defaults `cad-db` builds rows with (`0`, `Revision(0)`).

#![allow(unused_imports, unused_macros)]
use cad_domain::param::ParamBindings;
use cad_domain::ymodel::descriptor::CAD_ELEMENT;
use cad_domain::ymodel::id::{IdKind, PersistentId, PersistentIdOf};
use cad_domain::ymodel::{json, payload};
use cad_domain::{
    BlockClip, BlockId, ConstructLine, EntityId, GeometrySource, LayerId, LayoutId, ObjectId,
    Point3, Revision, SpaceId,
};
use serde_json::{Map, Number, Value};

use super::SnapshotError;
use crate::bim::BimElement;
use crate::entity::{
    AnnotativeAttributes, AnnotativePlacement, AnnotativeScaleOverride, DbEntity, DbObject,
    EntityColor, EntityLineType, EntityLineWeight, EntityRenderAttributes, EntityTransparency,
    LinetypePattern,
};
use crate::snapshot::parameters;
use crate::tables::DynamicBlockParameter;

/// The optional per-element BIM block (ADR-0042 D2).
pub(crate) mod bim;

mod class;
mod decode_annotative_override;
pub(crate) mod new;
#[cfg(test)]
mod tests;
pub(crate) use class::{
    decode, encode, encode_annotative, encode_annotative_override, encode_clip, encode_color,
    encode_geometry_source, encode_id, encode_linetype, encode_lineweight,
    encode_render_attributes, encode_space, encode_transparency, fields, variant, DecodedElement,
    Reader, CLASS,
};
pub(crate) use decode_annotative_override::decode_annotative_override;
pub(crate) use new::variant_object;
