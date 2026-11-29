//! `PSBSCALE`/`PSTSCALE` contracts for the **compound annotation** kinds:
//! `MULTILEADER` and `TABLE` text must scale by the same active-viewport
//! paper/model factor that the standalone `TEXT`/`MTEXT` path already applied.
//!
//! Pinned here:
//!
//! * both commands scale a `MULTILEADER`'s annotation text height (and the style
//!   snapshot's height with it) while leaving roots, lines and the plane frame
//!   untouched;
//! * both commands scale every `TABLE` cell height and the style snapshot height
//!   while leaving column widths, row heights and text untouched;
//! * one transaction / one undo step for the whole selection;
//! * the two domains stay disjoint and **named**: a standalone text entity under
//!   `PSBSCALE` is `psbscale.not_block`, a block reference under `PSTSCALE` is
//!   `pstscale.not_text`, a line under either is refused, and every refusal
//!   writes nothing.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{BlockDefinition, DrawingDatabaseBuilder, Layer, Layout, PaperViewport};

mod doc;
mod pstscale_scales_multileader_and_table_text_by_th;
pub(crate) use doc::{
    assert_near, block, block_leader, cell, command_with, drawing, entity, fixture, geometry,
    leader, line, p3, point, pstscale_scales_the_multileader_content_payloads_too, rect_viewport,
    refusal, revision, select, table, text, tolerance_leader, undo_depth, DOC,
};
pub(crate) use pstscale_scales_multileader_and_table_text_by_th::{
    psbscale_scales_the_same_compound_annotation_text,
    pstscale_scales_multileader_and_table_text_by_the_viewport_factor,
    the_two_scale_domains_stay_named_and_disjoint,
};
