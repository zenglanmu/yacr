//! `XPLODE` property/attribute-control contracts.
//!
//! Split out of `extended_edit4` so both files stay inside the 1000-line code
//! gate. Each test pins the actual database effect: every child receives the
//! typed properties in **one** transaction / one undo step, the block-definition
//! `ATTDEF` entities are emitted when values are dropped, and every refusal
//! writes nothing.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{
    BlockDefinition, DbEntity, DbObject, DrawingDatabaseBuilder, EntityColor, EntityLineType,
    EntityLineWeight, EntityRenderAttributes, EntityTransparency, Layer, LinetypePattern, Style,
};
use cad_domain::{
    AttributeDefinition, AttributeFlags, AttributeText, AttributeValue, StyleId, TextAlignH,
    TextAlignV, TextLineSpacing,
};

mod p3;
mod xplode_refuses_unsupported_or_conflicting_contro;
pub(crate) use p3::{
    attribute_text, block, build, definition, drawing_of, insert, line, p3, part, property,
    revision, select, two_line_block, undo_depth, value, xplode,
    xplode_applies_layer_and_color_to_every_child_in_one_undo,
    xplode_drops_values_and_emits_the_block_definitions,
    xplode_inherit_resolves_layer_zero_and_byblock_against_the_reference,
};
pub(crate) use xplode_refuses_unsupported_or_conflicting_contro::{
    positioned_block_app, xplode_refuses_a_non_insert_selection_without_writing,
    xplode_refuses_non_uniform_and_frozen_layer_sources_without_writing,
    xplode_refuses_unsupported_or_conflicting_controls_without_writing,
};
