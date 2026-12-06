//! `SELECTSIMILAR` contract tests.
//!
//! Pinned here: the union with the existing selection, the AutoCAD
//! `SELECTSIMILARMODE` 130 default similarity set (**type + layer + name**, with
//! colour/linetype/linetype scale/lineweight/plot style/name/object style
//! opt-in and transparency absent), each Settings dimension toggled
//! independently, object-style matching for TEXT, the model-space and paper-space
//! catalogues (matching only within the active space), the resolved effective
//! layer for layer-0 block members, the typed-payload contract, the
//! non-empty-selection requirement, and the fact that the command writes
//! nothing (no revision bump, no undo entry).

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{
    BlockDefinition, DbEntity, DbObject, DrawingDatabaseBuilder, EntityColor, EntityLineType,
    EntityLineWeight, EntityRenderAttributes, EntityTransparency, Layer, Layout, LinetypePattern,
    Style,
};

mod execute;
mod object_style_matches_text_by_style_name_only_whe;
pub(crate) use execute::{
    adding_similar_objects_keeps_the_selection_and_is_read_only, base_attributes, circle_entity,
    every_optional_similarity_dimension_is_independently_toggled, execute, line_entity, model_ids,
    model_ref, revision, select, selected_ids, settings_payload, similar_app, text_entity,
    two_lines_and_a_circle, undo_depth,
};
pub(crate) use object_style_matches_text_by_style_name_only_whe::{
    a_foreign_payload_is_refused, a_seed_from_another_space_is_refused_by_name,
    a_selected_ref_outside_the_catalogue_is_stale, block_app, empty_selection_is_refused_by_name,
    member_ref, name_matches_only_members_of_the_same_root_block_reference,
    object_style_matches_text_by_style_name_only_when_enabled,
    paper_space_seeds_match_only_paper_space_objects,
    type_only_matches_every_line_including_other_layers,
};
