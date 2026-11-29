//! `XCLIP` persistence: reading a block reference's clip boundary from the
//! `ACAD_FILTER`/`SPATIAL_FILTER` object chain, and what the exporter does with
//! a stored clip.
//!
//! Every DXF here is produced by the real acadrust writer (or written as the
//! literal group-code layout ACAD emits) and read back through the real
//! acadrust reader before this importer sees it, so the evidence covers the
//! parse → `BlockClip` path rather than a hand-constructed object graph.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::export::{AcisVersion, DxfTarget};
use std::sync::Arc;

mod export_writes_the_clip_chain_so_an_imported_clip;
mod request;
pub(crate) use export_writes_the_clip_chain_so_an_imported_clip::{
    a_backwards_depth_pair_is_reported_and_not_stored,
    a_depth_filter_whose_normal_is_not_the_block_z_is_reported_by_name,
    a_one_sided_depth_flag_is_read_as_an_unbounded_side, acad_depth_document,
    acad_written_depth_flags_and_distances_are_read,
    export_writes_a_switched_off_clip_as_a_disabled_boundary,
    export_writes_the_clip_chain_so_an_imported_clip_round_trips, has_code, with_filter_fields,
    DEPTH_MATRIX_GROUPS,
};
pub(crate) use request::{
    acad_written_group_layout_is_read, any_stored_clip, clipped_insert_document, diagnostic_codes,
    import_bytes, import_document, model_insert_clip,
    nested_block_reference_clip_is_stored_on_the_inner_insert, request,
    unclipped_insert_imports_unclipped, xclip_boundary_is_read_into_block_local_space,
    xclip_polygon_boundary_keeps_every_vertex,
    xclip_switched_off_keeps_the_boundary_but_does_not_clip,
    xclip_with_a_single_boundary_point_is_refused_by_name,
};
