//! Tables row codecs: `serde_json::Value` ⇄ rows (crate-private; only
//! [`super::DocumentSnapshot`] crosses the store boundary).
//!
//! Contract: one object per row; **every** identifier, including ids referenced
//! from a row, is a persistent composite id (a bare sequence collides across
//! families); every `f64` goes through `ymodel::json::{encode_f64, decode_f64}`
//! so legacy non-finite values survive; enum variants are `{"kind": "<tag>"}`
//! objects with kebab-case names, except [`ExternalReferenceStatus`], whose
//! tags are its stable `as_str()` spellings.
//! Decoding is strict both ways: a missing or extra field, a wrong type, an id
//! of the wrong family or an unknown tag is refused with
//! `SnapshotError::invalid`, naming the table and row id.
//!
//! `Layer::visible` is derived (`!(off || frozen)`, like `drawing::layer_edit`)
//! and style name indexes are rebuilt by the caller. `block_name_order` *is*
//! persisted: last-duplicate-wins lookup cannot be rebuilt from a map keyed by
//! id (see `encode_blocks`). An absent table decodes to an empty map;
//! `Layouts` never contains `LayoutId(0)`. The body is hand-packed to fit the
//! 1000-line file gate and is `rustfmt::skip`ped as a unit.
#![allow(unused_imports, unused_macros)]
use super::{table_entry, SnapshotError, TableSnapshot};
use crate::dim_style::DimStyle;
use crate::drawing::DrawingDatabase;
use crate::entity::LinetypePattern;
use crate::mleader_style::MLeaderStyle;
use crate::scope::TableKind;
use crate::tables::{
    BlockDefinition, BlockMetadata, DynamicBlockParameter, DynamicBlockParameterValue,
    DynamicBlockState, DynamicBlockVisibility, Layer, LayerAttributes, LayerColor, LayerLineWeight,
    Layout, LineType, PaperViewport, PlotMargins, PlotPaperUnits, PlotProvenance, PlotRotation,
    PlotSettingsRecord, PlotType, Scale, Style, StyleAttributes,
};
use crate::xref::{ExternalReference, ExternalReferenceStatus, XrefPathType};
use cad_domain::ymodel::json::{decode_f64, decode_point3, encode_f64, encode_point3};
use cad_domain::ymodel::{PersistentId, PersistentIdOf};
use cad_domain::{
    BlockId, Completeness, DimStyleId, EntityId, LayerId, LayoutId, LinetypeId, MLeaderColor,
    MLeaderPathType, MLeaderStyleId, MLeaderTextAngle, Point3, ScaleId, StyleId, Transform3,
};
pub(crate) use codec::{
    decode, decode_dynamic_parameter, decode_layer_attributes, encode, encode_dynamic_parameter,
    encode_layer_attributes, pid, value_of_id,
};
use serde_json::{Map, Value};
use std::collections::BTreeMap;
#[rustfmt::skip]
mod codec;
