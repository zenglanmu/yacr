//! `MLEADER CONTENT …`: block content and tolerance content through the typed
//! creation line, plus their DXF round trip.
//!
//! The four content kinds are entity `172` values (`0` none, `1` block, `2`
//! MText, `3` tolerance). These tests pin, per kind: the typed line creates it,
//! the drawing stores it, the display draws it, the exporter writes it and the
//! importer reads it back — and that every refusal writes nothing.

#![allow(unused_imports, unused_macros)]
use super::*;

use cad_connector_acadrust::export::{
    export, AcisVersion, DxfTarget, ExportFormat, ExportLimits, ExportRequest, ExportSpace,
};
use cad_connector_acadrust::{AcadrustImporter, ImportLimits, ImportRequest, Importer};
use cad_db::{BlockDefinition, MLeaderStyle};
use cad_domain::{MLeaderContentKind, MLeaderStyleId, MLeaderToleranceContent, Transform3};

mod a_block_content_that_cannot_be_written_is_flatte;
mod a_block_definition_without_metadata_is_refused_b;
mod block_app_with;
pub(crate) use a_block_content_that_cannot_be_written_is_flatte::{
    a_block_content_that_cannot_be_written_is_flattened_with_the_reason,
    a_block_or_tolerance_style_row_is_a_default_not_a_refusal,
    the_block_content_transform_is_rotation_times_scale,
    the_default_content_kinds_export_byte_identically,
};
pub(crate) use a_block_definition_without_metadata_is_refused_b::{
    a_block_definition_without_metadata_is_refused_by_name,
    a_non_finite_style_height_cannot_reach_the_frame, content_block_refusals_write_nothing,
    content_tolerance_creates_stores_and_draws_the_frame,
    content_tolerance_round_trips_and_refuses_an_empty_frame, dxf_pairs, first_value,
    mtext_and_content_less_creation_are_unchanged, record, triple, written_block_placement,
};
pub(crate) use block_app_with::{
    a_zero_base_point_block_writes_the_same_groups_as_before, approx, approx_point, block_app,
    block_app_with, block_app_with_style, content_block_creates_stores_and_draws_the_named_block,
    content_block_places_the_blocks_base_point_on_the_content_point,
    content_block_round_trips_through_the_one_writer_and_reader, export_bytes, request, round_trip,
    the_leader,
};
