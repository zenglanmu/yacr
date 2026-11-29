//! `ByLayer` linetype and lineweight resolve from the layer table at draw time.
//!
//! The importer keeps the symbolic `EntityLineType::ByLayer` /
//! `EntityLineWeight::ByLayer` provenance instead of baking the layer's pattern
//! and millimetres onto the entity, so the representation resolves them here.
//! These tests pin the resolution rules (1/100 mm -> mm, the documented default,
//! a layer whose own weight is `ByLayer`, the layer's linetype *name* looked up
//! in the drawing's linetype table), the block-content rule, and the property
//! that makes the change worthwhile: a layer linetype/lineweight edit changes its
//! `ByLayer` entities on the next expansion with **no** entity write.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{LayerAttributes, LayerLineWeight, LineType as DbLineType, LinetypePattern};

mod block_content_on_a_non_zero_layer_keeps_its_own;
mod layer_attributes;
pub(crate) use block_content_on_a_non_zero_layer_keeps_its_own::{
    a_by_block_linetype_inherits_the_parents_resolved_scale,
    a_by_layer_linetype_applies_the_entity_linetype_scale,
    an_explicit_linetype_keeps_its_variant_scale_unchanged,
    block_content_on_a_non_zero_layer_keeps_its_own_layer,
};
pub(crate) use layer_attributes::{
    a_missing_layer_attribute_row_uses_the_documented_defaults, add_layer, add_linetype,
    by_layer_linetype_name_absent_from_the_table_is_continuous_and_unresolved,
    by_layer_linetype_resolves_the_layer_pattern_from_the_linetype_table,
    by_layer_lineweight_resolves_from_the_owning_layer_row,
    editing_a_layer_linetype_and_lineweight_changes_both_with_no_entity_write, expand,
    explicit_linetype_and_lineweight_are_untouched_by_the_layer_table, layer_attributes,
    line_on_layer, set_style, set_style_with_scale, set_symbolic,
};
