//! `SHAPE` creation and `SHP2BLK` conversion.
//!
//! # `SHAPE <name-or-code> <x> <y> [size] [rotation_deg]`
//!
//! One real `SemanticGeometry::Shape` glyph on the active layer, inserted through
//! the shared create funnel ([`Application::commit_new_entity`]: one transaction,
//! one undo step, model space). The payload is
//! [`crate::CommandPayload::Shape`].
//!
//! * **code form** — a positive `u32` token is the font's shape number, the value
//!   the representation layer actually resolves (`FontEngine::shape_glyph`). This
//!   is the form that draws.
//! * **name form** — a non-numeric token is stored as `shape_name` with
//!   `code = 0`. This build's SHX parser keeps shape numbers only (the shape name
//!   is stripped with the glyph bytes), so a name cannot be resolved to a code.
//!   The entity is created honestly and the representation layer keeps reporting
//!   its existing `shape '<name>' is referenced by name; only shape codes are
//!   resolved` partial — the command never invents a code.
//!
//! Font resolution is the payload's explicit key, else the drawing's `Standard`
//! text style font ([`resolve_created_text_style`], the same one TEXT/MTEXT
//! creation uses). Neither present is `shape.font_missing`; this build never
//! bundles or guesses a typeface.
//!
//! Named refusals (all before any transaction, so nothing is written):
//! `shape.payload` · `shape.invalid_point` · `shape.invalid_code` ·
//! `shape.invalid_name` · `shape.invalid_size` · `shape.invalid_rotation` ·
//! `shape.font_missing`.
//!
//! # `SHP2BLK`
//!
//! Converts the selected `SHAPE` rows into block definitions of their **outline
//! polylines** plus one INSERT at each original position, deleting the sources —
//! all in one transaction / one undo step.
//!
//! The outlines come from the process-wide font engine the display uses
//! ([`crate::app_extended_w9_reports::text_explode::outline_fonts`], the same hook
//! `TXTEXP` uses: `cad-app` holds no font bytes). One block is defined **per
//! distinct (font, shape code)**; its members are the unit-size, unrotated glyph
//! outlines at the block origin (`base_point = (0,0,0)`), and every converted
//! shape becomes one `SemanticGeometry::Insert` with
//! `T(position) · R(rotation) · S(size)` — the importer's
//! `T(insertion) · T(−base_point)` composition with a zero base. Grouping by glyph
//! stores each outline once and keeps every source placement exact; a single
//! block for the whole selection could not hold two different glyphs.
//!
//! Block names are generated (font stem + `_SHAPE<code>`) with a numeric suffix on
//! collision, so an existing definition is never overwritten.
//!
//! Named refusals: `shp2blk.payload` · `shp2blk.no_selection` ·
//! `shp2blk.not_addressable` · `shp2blk.not_shape` · `shp2blk.not_model_space` ·
//! `shp2blk.font_unavailable` (no engine installed, or the glyph could not be
//! outlined) · `shp2blk.shape_by_name` · `shp2blk.font_missing` ·
//! `shp2blk.no_outlines` · `shp2blk.block_name` (no free generated name).
//!
//! **Residual boundary**: the produced block definition is not linked back to the
//! SHX font (a later glyph edit is impossible), and a name-referenced SHAPE
//! (`code == 0`) cannot be converted at all because its glyph is unresolvable
//! here (`shp2blk.shape_by_name`).

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::app_extended_w9_reports::text_explode::outline_fonts;
use crate::draw_tool::rotation_transform;
use cad_db::{BlockDefinition, BlockMetadata, BlockPatch, BlockRow, DbObject};
use cad_history::{drawing_patch, drawing_patch_deleted, DrawingPatch, DrawingUndoRecord};

mod create_shape;
mod illegal_block_name_chars;
mod resolve_shape_selection;
pub(crate) use illegal_block_name_chars::{
    refusal, unsupported, GlyphKey, GlyphOutline, ILLEGAL_BLOCK_NAME_CHARS,
    MAX_GENERATED_NAME_ATTEMPTS,
};
pub(crate) use resolve_shape_selection::{
    block_name_stem, fresh_block_name, next_model_draw_order, outline_contour, polyline_closed,
    resolve_shape_selection,
};
