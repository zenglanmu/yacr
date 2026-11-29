//! `FIND` over the text a stored value **draws** (2026-11-15), across the whole
//! drawing.
//!
//! The search haystack for every text channel — MTEXT, MULTILEADER text,
//! single-line `AcDbText` and table cells — is the plain-text projection produced
//! by the same tokenizer that renders it (`cad_representation::mtext_projection`);
//! a replacement is spliced back into the markup so every untouched formatting run
//! keeps its own codes, and the cases the control-content grammar cannot express
//! are refused by name instead of written approximately.
//!
//! Pinned here: a match split across two runs, a `\P` paragraph break matched as
//! a break (never as the literal `\P`), a needle that exists only in markup not
//! reported, ASCII case-insensitivity, one undo step for a replace across
//! entities, an `AcDbText` matched on its drawn `%%d`/`\~` escapes, the
//! `find.mtext_partial_code` refusal for a partial `\S` fraction and a partial
//! `^I` tab, the `find.mtext_replacement_not_literal` refusal, a layout text
//! found/replaced with the layout named in the report, a replace touching model
//! space plus two layouts in one undo step, a table cell matched on its drawn
//! escape, a refusal that writes nothing in any space, and block-definition text
//! reported as a read-only channel.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{BlockDefinition, DbEntity, DbObject, DrawingDatabaseBuilder, Layer, Layout};
use cad_domain::{
    TableCellBorders, TableCellGeometry, TableColumnGeometry, TableFrame, TableGeometry,
    TableParts, TableRowGeometry,
};

mod find_refuses_a_partial_match_inside_a_stacked_fr;
mod find_replace_touches_model_space_and_two_layouts;
mod mtext_bold;
pub(crate) use find_refuses_a_partial_match_inside_a_stacked_fr::{
    app_with, block_app, cell, entity_in_space,
    find_finds_and_replaces_a_layout_text_and_names_the_layout,
    find_refuses_a_partial_match_inside_a_stacked_fraction,
    find_refuses_a_partial_match_inside_a_tab_code,
    find_refuses_a_replacement_that_the_markup_would_redraw, layout, layout_app, multi_space_app,
    refusal_app, stored_cell, table_app, BLOCK_INSERT, BLOCK_MEMBER, DETAIL_TEXT, MODEL_TEXT,
    NOTES_MTEXT, SHEET_FRACTION, TABLE,
};
pub(crate) use find_replace_touches_model_space_and_two_layouts::{
    find_matches_a_table_cell_on_its_drawn_escape, find_refusal_writes_nothing_in_any_space,
    find_replace_touches_model_space_and_two_layouts_in_one_undo_step,
    find_reports_block_definition_text_as_a_read_only_channel,
};
pub(crate) use mtext_bold::{
    entity, find_app, find_does_not_report_a_needle_that_only_exists_in_mtext_markup,
    find_is_case_insensitive_on_mtext_plain_text, find_matches_an_acdbtext_on_its_drawn_escapes,
    find_matches_mtext_paragraph_breaks_as_breaks_not_as_markup,
    find_matches_plain_text_across_mtext_runs_and_keeps_the_run_codes,
    find_replace_across_entities_is_one_undo_step, report_message, revision, run, shown, stored,
    text, undo_depth, MTEXT_BOLD, MTEXT_BREAK, MTEXT_FRACTION, MTEXT_GOLD, MTEXT_TAB, TEXT_ESCAPE,
    TEXT_RAW,
};
