//! MULTILEADER export tests (P7b-2, ADR 0019 decision E).
//!
//! The writer emits a real `MULTILEADER` entity, one `MLEADERSTYLE` object per
//! distinct style name and the two `CLASSES` entries. These tests assert the
//! written bytes (mask verbatim, tail codes, nesting, class strings) and the
//! **effective** round trip through acadrust's reader and our importer.
//!
//! Round-trip scope: masked-out raw values are **not** asserted to be
//! byte-identical, because P7b-1 stores only the resolved effective snapshot
//! (deviation 1). The style record written here is that snapshot, so a reload
//! reproduces the effective values even though the raw source record is not
//! reconstructed.

#![allow(unused_imports, unused_macros)]
use std::io::Cursor;

use acadrust::{DxfReader, EntityType};

use super::*;
use crate::tests_multileader_fixtures::*;

// ---------------------------------------------------------------------------
// Byte-level DXF helpers.
// ---------------------------------------------------------------------------

mod a_mirrored_insert_placement_flattens_and_records;
mod pairs;
mod the_report_names_every_multileader_deviation;
pub(crate) use a_mirrored_insert_placement_flattens_and_records::a_mirrored_insert_placement_flattens_and_records_the_text_refusal;
pub(crate) use pairs::{
    attachment_direction_is_written_where_acadrust_writes_it, bodies,
    classes_entries_carry_the_exact_names_and_flags,
    conflicting_shared_style_names_keep_the_first_and_say_so,
    first_class_multileader_kind_name_is_multileader, hex, leader_lines, leader_roots,
    leader_roots_nest_their_lines_and_write_every_vertex,
    multileader_is_written_as_a_real_multileader_entity,
    one_style_record_per_distinct_name_is_shared_by_both_entities, pairs,
    per_line_override_flags_and_arrowhead_fields_are_written, records, tail,
    the_override_mask_and_style_handle_are_written_verbatim_in_the_tail, value, values,
};
pub(crate) use the_report_names_every_multileader_deviation::{
    a_compound_still_flattens_and_never_becomes_a_multileader,
    a_contentless_multileader_writes_172_zero_and_round_trips,
    a_rigidly_placed_multileader_stays_a_real_multileader,
    a_scaled_insert_placement_flattens_the_multileader_instead_of_dropping_it, approx,
    approx_point, multileader_round_trips_its_effective_fields_through_acadrust,
    the_report_names_every_multileader_deviation,
    the_report_names_the_parsed_groups_the_model_never_reads,
};
