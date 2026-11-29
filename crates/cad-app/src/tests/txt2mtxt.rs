//! `TXT2MTXT` settings contracts: combine on/off, text ordering, word-wrap
//! (including the first *stored* boundary rule), per-source height preservation
//! through the MTEXT `\H` code, and `UNIFORM <factor>` line spacing (stored
//! factor + one undo step, and the named refusal for an unusable factor).
//!
//! The base command contract lives in `tests/text_commands.rs`; these tests pin
//! the 2026-11 settings payload and the one-transaction source replacement.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};

mod p3;
mod txt2mtxt_skips_a_height_override_for_unbalanced;
pub(crate) use p3::{
    app_with, combined_geometry, entity, execute, p3, ref_of, revision, select, text_entity,
    txt2mtext_payload, txt2mtxt_combine_off_creates_one_mtext_per_source,
    txt2mtxt_preserves_a_differing_source_height_as_a_per_run_height_code,
    txt2mtxt_selection_order_and_word_wrap_settings_are_honoured,
    txt2mtxt_uniform_line_spacing_stamps_the_factor_and_one_undo_step,
    txt2mtxt_uniform_refuses_an_unusable_factor_by_name_without_writing,
    txt2mtxt_without_uniform_keeps_the_first_source_spacing, undo_depth, with_height, with_wrap,
};
pub(crate) use txt2mtxt_skips_a_height_override_for_unbalanced::{
    txt2mtxt_keeps_the_first_stored_wrap_width_when_the_first_source_has_none,
    txt2mtxt_separate_preserves_each_source_height_and_clears_wrap_only_when_off,
    txt2mtxt_skips_a_height_override_for_unbalanced_braces_and_names_it,
};
