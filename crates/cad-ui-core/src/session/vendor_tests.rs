#![allow(unused_imports, unused_macros)]
use super::*;
use cad_app::{VendorRecord, VendorSource};

mod vendor_tests_base64_round_trips_and_rejects_garbage;
mod vendor_tests_record;
pub(crate) use vendor_tests_base64_round_trips_and_rejects_garbage::{
    a_semantics_pass_stages_yans_and_settles_like_a_records_pass,
    base64_round_trips_and_rejects_garbage, encode_base64,
    the_plugin_semantics_frame_is_validated_before_it_is_stored, yane_frame, yane_row,
};
pub(crate) use vendor_tests_record::{
    a_block_insert_primitive_keeps_its_handle_scale_and_rotation,
    a_block_insert_with_a_zero_scale_is_rejected, a_primitive_result_settles_once_and_reports,
    a_record_pass_may_not_settle_as_an_empty_success, corrupt_frames_are_rejected_in_order,
    diagnostics_are_bounded_and_eof_is_exact, line, parses_a_real_plugin_result, record,
    records_frame_is_the_frozen_v1_layout, result_frame, result_frame_with,
    staging_without_enable_is_refused, stale_tokens_and_generations_are_rejected,
};
