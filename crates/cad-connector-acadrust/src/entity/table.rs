//! TABLE cell-grid conversion and the table-border rendering helpers shared by
//! the entity submodules.
//!
//! Submodule of [`crate::entity`].

#![allow(unused_imports, unused_macros)]
use super::*;

mod grid_spacing;
mod table_semantics;
pub(crate) use grid_spacing::{
    border_linetype_unresolved, border_view, cell_margins_from_style, clamp_source_span,
    grid_spacing, lineweight_hundredths, push_edge, resolve_alignment, resolve_fill,
    resolve_text_color, resolve_text_height, resolve_text_style_name, row_style_for,
    row_style_snapshot, table_row_linetype_unresolved, table_style_snapshot, BorderView,
    CellBorderSet,
};
