//! `SHAPE` creation and `SHP2BLK` conversion contracts.
//!
//! `SHAPE` writes one `SemanticGeometry::Shape` row through the shared create
//! funnel (one transaction / one undo step) with the font resolved from the
//! explicit payload key or the drawing's `Standard` style. `SHP2BLK` converts the
//! selected rows into per-glyph outline block definitions plus one INSERT at each
//! original position, deleting the sources in one transaction.
//!
//! The outline engine is the process-wide font hook `TXTEXP` uses. The committed
//! `osifont.ttf` is always registered; `complex.shx` is third-party and not
//! committed (see `docs/fonts.md`), so it is read at run time through
//! `tests::font_fixture` and a checkout that never staged it skips the SHX cases
//! with an explicit message. Both modules install the same face set because the
//! first installation wins, and the SHX cases address a code `complex.shx`
//! really contains.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::command_payload::ShapeCommand;
use cad_db::{BlockDefinition, BlockMetadata, BlockRow, Style};
use cad_representation::FontEngine;
use std::sync::Arc;

mod install_outline_engine;
mod shp2blk_generated_names_do_not_overwrite_an_exis;
pub(crate) use install_outline_engine::{
    drawing, insert_shape, install_outline_engine, select, shape_app,
    shape_by_name_is_created_honestly_with_code_zero,
    shape_creates_the_exact_glyph_entity_in_one_undo_step, shape_font_available, shape_payload,
    shape_refusals_write_nothing, shape_without_any_font_is_refused_rather_than_inventing_one,
    shp2blk_defines_one_outline_block_and_places_every_insert,
};
pub(crate) use shp2blk_generated_names_do_not_overwrite_an_exis::{
    shp2blk_generated_names_do_not_overwrite_an_existing_block, shp2blk_refusals_write_nothing,
};
