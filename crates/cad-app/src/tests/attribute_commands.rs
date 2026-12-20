//! Block-attribute command contracts (ADR-0055 M3).
//!
//! Every command here is exercised through the ordinary [`Application::execute`]
//! funnel. The tests pin the three promises the command layer makes:
//!
//! * one successful write = one transaction / one revision / one undo step;
//! * a refusal (duplicate tag, unknown tag, constant value, locked position, bad
//!   selection) writes nothing and records no history;
//! * a definition change that must reach references writes **every** referencing
//!   `INSERT` in the same transaction (`ATTSYNC`, `ATTREDEF`, `BATTORDER`).
//!
//! `BURST` converts values (constant values included) to `TEXT`; `ATTDISP` is a
//! display setting and is covered in [`crate::tests::extended_attrs5`].

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{
    BlockDefinition, DbEntity, DbObject, DrawingDatabaseBuilder, Layer, LayerAttributes, Style,
};
use cad_domain::{
    AttributeDefinition, AttributeFlags, AttributeText, InstancePath, SelectionRef, StyleId,
    TextAlignH, TextAlignV, TextLineSpacing,
};

mod attedit_refuses_unknown_constant_and_locked_posi;
mod import;
mod manager;
mod ref_of;
pub(crate) use attedit_refuses_unknown_constant_and_locked_posi::{
    attdef_bare_is_the_read_only_definition_report, attdef_writes_lock_annotative_and_text_options,
    attdef_writes_style_and_justification_and_refuses_unknown_style,
    attedit_refuses_unknown_constant_and_locked_position_without_writing,
    eattedit_is_refused_in_viewer_mode,
    eattedit_locked_position_locks_only_the_position_override,
    eattedit_refuses_unknown_style_and_locked_layers_without_writing,
    eattedit_writes_text_options_and_properties_in_one_transaction,
    attredef_propagates_the_new_definition_to_every_reference,
    attsync_resets_eattedit_overrides_and_keeps_values,
    attsync_materializes_missing_values_on_every_reference,
    battorder_keeps_constant_attributes_in_place_and_refuses_their_move,
    battorder_refuses_an_incomplete_order_without_writing,
    battorder_rewrites_every_definition_and_reference_order,
    block_attribute_status_projects_the_text_and_property_rows,
    burst_converts_values_including_constants_to_text_and_deletes_the_source,
};
pub(crate) use ref_of::{
    application_with_attributes, application_with_rich_attributes,
    attdef_adds_one_member_in_one_transaction_and_carries_the_next_insert,
    attdef_duplicate_tag_is_refused_without_a_write,
    attedit_selection_edits_only_the_selected_reference, attribute_text, attribute_value,
    definition_geometry, definition_payload, drawing, edit_payload, entity, execute,
    gatte_edits_every_reference_and_keeps_one_undo_step, insert_geometry, ref_of, revision_of,
    tags_and_values,
};
