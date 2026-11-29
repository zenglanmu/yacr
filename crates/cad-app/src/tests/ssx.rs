//! `SSX` Express-Tool selection-filter contract tests.
//!
//! Pins the typed criteria API end to end against a real database: the exact id
//! set of each criterion, overwrite (one value per criterion), removal, the
//! template `Pick`/bare-`SSX` seed, current-space scoping (nested block members
//! are never selected), the named unmodelled-criterion refusals and the
//! read-only guarantee (no revision bump, no undo entry, no `ChangeSet`).

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{
    BlockDefinition, DbEntity, DbObject, DrawingDatabaseBuilder, EntityColor, EntityLineType,
    EntityRenderAttributes, Layer, LinetypePattern, Style,
};

mod line_plain;
mod ssx_pick_and_bare_ssx_seed_from_the_template_obj;
pub(crate) use line_plain::{
    app_with, entity, ids, line, model_ref, revision, run, set,
    ssx_each_criterion_selects_its_exact_id_set, ssx_overwrites_a_criterion_and_clear_removes_it,
    text, undo_depth, BLOCK_MEMBER, CIRCLE, INSERT, LINE_PLAIN, LINE_RED, TEXT_NOTE, TEXT_STANDARD,
};
pub(crate) use ssx_pick_and_bare_ssx_seed_from_the_template_obj::{
    ssx_is_current_space_only_and_never_selects_nested_block_members, ssx_is_read_only,
    ssx_pick_and_bare_ssx_seed_from_the_template_object, ssx_refuses_unmodelled_criteria_by_name,
};
