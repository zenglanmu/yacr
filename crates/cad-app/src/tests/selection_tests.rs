#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{BlockDefinition, DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::{
    BlockId, DatabaseId, DocumentId, EntityId, InstancePath, LayerId, MLeaderTextAngle, ObjectId,
    Revision, StyleId, Transform3,
};

mod selection_cycle_candidates;
mod selection_tests_entity;
mod selection_tests_enum_options_come_from_the_real_tables_sorted;
mod selection_tests_text_multiline_is_a_capability_of_the_single_tex;
mod text_property_rows;
pub(crate) use selection_tests_entity::{
    circle_and_insert_report_geometry_specific_rows, database, empty_selection_is_explicitly_empty,
    entity, multi_select_lists_common_keys_with_mixed_markers,
    multi_selection_with_different_layers_reports_a_mixed_layer,
    multi_selection_with_the_same_layer_keeps_one_shared_value, point,
    property_rows_carry_a_stable_group_and_kind, ref_of,
    selection_distinguishes_insert_instances_via_instance_path,
    single_line_selection_reports_identity_and_geometry,
    single_selection_rows_order_and_values_are_pinned, toggle_and_remove_are_identity_exact,
};
pub(crate) use selection_tests_enum_options_come_from_the_real_tables_sorted::{
    entity_typed, enum_options_are_capped_after_sorting,
    enum_options_come_from_the_real_tables_sorted, image_and_mask_report_only_stored_metadata,
    layer_is_editable_only_for_a_directly_addressed_entity, leader_geometry,
    multi_selection_row_is_editable_only_when_every_ref_supports_it,
    selection_text_carries_multileader_text_and_stays_none_for_the_rest, text_geometry,
    text_without_font_is_explicitly_unknown, unresolved_entity_is_reported_honestly,
};
pub(crate) use selection_tests_text_multiline_is_a_capability_of_the_single_tex::text_multiline_is_a_capability_of_the_single_text_target;
