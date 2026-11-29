//! Layer projection and temporary visibility overrides (spec F03).
//!
//! The drawing database is the only authority for the layer table: `Layer` rows
//! (id, name, `visible`) come straight from [`DrawingDatabase::layers`] and are
//! never rewritten here. What this module adds is a **session-scoped override
//! set**: a temporary hide/show the user applies while viewing. It is stored in
//! [`LayerOverrideSet`], consulted when deciding whether an entity is drawn, and
//! cleared by `RestoreLayers`. It never mutates the DWG layer table, never
//! raises the database revision and therefore never forces a re-parse
//! (spec §4.8, audit F03).
//!
//! Override semantics are deliberately explicit:
//!
//! - no override for a layer → the database `visible` flag decides;
//! - override `Some(true)`  → shown even if the database layer says hidden;
//! - override `Some(false)` → hidden even if the database layer says visible.
//!
//! Each row also carries the layer's stored [`cad_db::LayerAttributes`], so the
//! layer panel and the attribute write path (`SETLAYERPROPERTY`) read the same
//! state. Carrying them changes no behaviour: only `off`/`frozen` are reflected
//! in the `visible` flag, and that flag is the database's, not this module's.

#![allow(unused_imports, unused_macros)]
use std::collections::BTreeMap;

use cad_db::{DbEntity, DrawingDatabase, Layer, LayerAttributes};
use cad_domain::{CadResult, LayerId, Revision};
use cad_query::{QueryPage, QueryRequest, QueryService};

mod layer_row;
#[cfg(test)]
mod tests;
pub use layer_row::{
    database_layer, filter_layer_rows, layer_revision, layer_rows, query_layers,
    visible_model_entities, LayerOverrideSet, LayerRow,
};
