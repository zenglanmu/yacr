//! Sole acadrust integration boundary. No third-party entity escapes.
//!
//! Spec v2.0 §7.1: read bytes → acadrust parse → walk model/paper space and
//! block definitions → proxy supplement → normalise into the database. The
//! library is never modified and nothing here assumes internal hooks.

#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::field_reassign_with_default,
    clippy::large_enum_variant,
    clippy::if_same_then_else
)]

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::io::Cursor;

use acadrust::entities::EntityCommon;
use acadrust::entities::{
    AttachmentPoint, BoundaryEdge, DimensionBase, Hatch, TextHorizontalAlignment,
    TextVerticalAlignment,
};
use acadrust::{DwgReadOptions, DwgReader, DxfReader, EntityType, ReadStats};
use cad_db::{
    sanitize_linetype_scale, BlockDefinition, DbEntity, DbObject, DrawingDatabaseBuilder,
    EntityColor, EntityLineType, EntityLineWeight, EntityRenderAttributes, EntityTransparency,
    ExternalReference, ExternalReferenceStatus, Layer, LayerAttributes, LayerColor,
    LayerLineWeight, Layout, LineType as DbLineType, LinetypePattern, PaperViewport, Style,
};
use cad_domain::hatch::GradientStop;
use cad_domain::*;
use cad_geometry::{arbitrary_axis, tessellate_bspline, TessellationParams};
use cad_proxy::{DecodeLimits, ProxyPlayer, ProxySource};

// `std::time::Instant::now()` panics on wasm32-unknown-unknown ("time not
// implemented on this platform"); the browser gets `Performance.now()` through
// `web-time`. Native keeps the std type.
#[cfg(not(target_arch = "wasm32"))]
use std::time::Instant;
#[cfg(target_arch = "wasm32")]
use web_time::Instant;

mod constraints;
mod groups;
mod solid;
pub use solid::{
    acis_exchange, acis_raw_payload, sab_to_brep, sat_to_brep, solid_exchange_from_entity,
};

pub mod export;
pub use export::{DESCRIPTOR_DWG, DESCRIPTOR_DXF};
/// Read-only DesignCenter content index over the DXF/DWG import path.
pub mod design_center;
/// Read-only extraction of one source layer / linetype / text style for `ADCINSERT`.
pub mod design_center_definition;
/// Read-only extraction of one source block and its dependencies for `ADCINSERT`.
pub mod design_center_insert;
/// Read-only CTB/STB plot style table inspection (acadrust `plot_style`).
pub mod plot_style;
/// Read-only Sheet Set (DST) inspection (acadrust `sheet_set`).
pub mod sheet_set;
pub mod vendor;
pub use vendor::{VendorExtraction, VendorRecord, VendorSource, VendorXData};
include!("dwg_read.rs");

mod builder;
mod builder_views;
mod construct_line;
mod dimension;
mod dynamic;
mod entity;
pub mod field_eval;
mod fields_static;
mod format_report;
mod geometry;
mod georeference;
mod hatch;
mod header_variables;
mod layer_state_library;
mod mleader_style;
mod plot;
mod primitives;
mod style;
mod support;
mod table_cell_format_dxf;
mod xref;
pub use xref::attach_info as xref_attach_info;
pub use xref::{
    load_runtime_xref, load_runtime_xref_with_path_type, metres_per_unit, plan_xref_attach,
    plan_xref_merge, xref_unit_factor, xref_unit_token, LoadedRuntimeXref, RuntimeXrefLoadError,
    XrefAttachJob, XrefMergeJob, XrefMergeOutcome, RUNTIME_XREF_MAX_ENTITIES,
    RUNTIME_XREF_MAX_FILE_BYTES,
};

use xref::{xref_current_depth, xref_support_status};

mod annotative;

use annotative::*;
use dynamic::*;
use geometry::*;
use hatch::*;
use layer_state_library::read_layer_states;
use plot::{read_current_plot_style, read_page_setup_library, read_plot_settings};
use primitives::*;
use style::*;
use support::*;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_acadrust_070;
#[cfg(test)]
mod tests_constraints;
#[cfg(test)]
mod tests_dxf_fidelity_r54;
#[cfg(test)]
mod tests_export_constraints;
#[cfg(test)]
mod tests_export_constraints_pierce_arc;
#[cfg(test)]
mod tests_export_constraints_pierce_ellipse_arc;
#[cfg(test)]
mod tests_header_variables;
#[cfg(test)]
mod tests_layer_settings;

#[cfg(test)]
mod tests_dim_style_a1;
#[cfg(test)]
mod tests_dim_style_a2;
#[cfg(test)]
mod tests_dim_style_a3;
#[cfg(test)]
mod tests_dim_text_format;
#[cfg(test)]
mod tests_display_dimension_multileader;
#[cfg(test)]
mod tests_display_hatch_boundary;
#[cfg(test)]
mod tests_display_mline_tolerance;
#[cfg(test)]
mod tests_display_multileader;
#[cfg(test)]
mod tests_display_table_extended;
#[cfg(test)]
mod tests_display_tolerance_gdt;
#[cfg(test)]
mod tests_mleader_style_extended;
#[cfg(test)]
mod tests_multileader_adversarial;
#[cfg(test)]
mod tests_multileader_collect_roundtrip;
#[cfg(test)]
mod tests_multileader_created;
#[cfg(test)]
mod tests_multileader_export;
#[cfg(test)]
mod tests_multileader_fixtures;
#[cfg(test)]
mod tests_multileader_line_edit_roundtrip;
#[cfg(test)]
mod tests_table_export;
#[cfg(test)]
mod tests_xclip;
#[cfg(test)]
mod tests_xref;
