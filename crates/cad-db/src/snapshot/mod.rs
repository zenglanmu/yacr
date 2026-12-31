//! The pure-data view of a document that the persistence layer reads and writes
//! (ADR-0037 D1/D11).
//!
//! A [`DocumentSnapshot`] is the only thing `cad-store-zip` ever sees: a header,
//! a revision, a list of element shards, a set of table rows and the document's
//! base-colour texture bytes (ADR-0038 D3). The store turns it into archive bytes
//! and back; it never touches [`DrawingDatabase`].
//!
//! The direction of the dependency matters:
//!
//! * the **store** owns bytes ⇄ `Value` (container layout, hashing, compression);
//! * **`cad-db`** owns `Value` ⇄ rows ([`DrawingDatabase::snapshot`] and
//!   [`DrawingDatabase::from_snapshot`]).
//!
//! So the row codecs in [`elements`] and [`tables`] stay crate-private while the
//! snapshot types are public. A store cannot invent a payload shape the database
//! does not understand, and the database cannot depend on the archive library.
//!
//! Row payloads are `serde_json::Value` on purpose: the archive is JSON (D11),
//! and keeping the boundary at JSON means neither side needs a second
//! serialization format. Field-level rules (the `$f64` escape, canonical key
//! order) live in `cad_domain::ymodel::json` / `payload` and are shared.

#![allow(unused_imports, unused_macros)]
pub(crate) mod bim;
pub(crate) mod build;
pub(crate) mod color_scheme;
pub(crate) mod configurations;
pub(crate) mod design_options;
pub(crate) mod display;
pub(crate) mod elements;
pub(crate) mod features;
pub(crate) mod field;
pub(crate) mod georeference;
pub(crate) mod global_parameters;
pub(crate) mod groups;
mod guide;
pub(crate) mod keynote_library;
pub(crate) mod material;
pub(crate) mod parameters;
pub(crate) mod phasing;
pub(crate) mod project_info;
pub(crate) mod rebar_cover;
pub(crate) mod relations;
pub(crate) mod relations_in_context;
pub(crate) mod resources;
pub(crate) mod scene;
mod section;
pub(crate) mod source_surfaces;
pub(crate) mod tables;
pub(crate) mod variables;
pub(crate) mod view_filters;
pub(crate) mod view_templates;
pub(crate) mod views;
pub(crate) mod worksets;

use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

use cad_domain::ymodel::{DocumentHeader, ModelKey, PersistentId, Shard};
use cad_domain::{BundledKind, EntityId, Revision};

use crate::scope::TableKind;

mod bytes_equal;
mod config_descriptions_tier;
mod current_plot_style_tier;
mod dim_style_tier;
mod dimension_arc_jog_tier;
mod dimension_assoc_tier;
mod dimension_jog_break_tier;
mod dimension_text_format_tier;
mod drawing_revisions_tier;
mod drawing_view_records_tier;
mod drawing_view_rotations_tier;
mod has_bom_rollup;
mod header_settings;
mod layer_settings_tier;
mod mate_alignment_tier;
mod midpoint_arc_tier;
mod page_setup_tier;
mod pierce_arc_tier;
mod pierce_constraint_tier;
mod pierce_ellipse_tier;
mod shard_snapshot;
mod symmetric_lines_tier;
mod symmetric_radials_tier;
mod tangent_ellipse_tier;
mod tangent_side_tier;
mod xref_tier;
pub(crate) use has_bom_rollup::uses_p1_tag;
pub use has_bom_rollup::SnapshotError;
pub(crate) use shard_snapshot::{binary_contents_match, binary_keys_and_lengths_match};
pub use shard_snapshot::{
    table_entry, DocumentSnapshot, ElementSnapshot, ModelKind, ModelRecord, ShardSnapshot,
    TableSnapshot, CLASSES_ENTRY, DOCUMENT_ENTRY, MODELS_ENTRY,
};
