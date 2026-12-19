//! The 2026-11-07 layout / viewport command implementations.
//!
//! The **read** commands (`LAYOUT LIST`, `LAYOUT SET`, `VPMAX`, `VPMIN`) are
//! real, and so are the table/viewport **writes** promoted now that `cad-db`
//! owns the sanctioned post-import layout write paths: `LAYOUT NEW|RENAME|DELETE`,
//! `LAYOUTMERGE`, `LAYOUTWIZARD` (including its optional authored page setup and
//! bounded viewport arrangement),
//! `MVIEW` (rectangular and polygonal), `VPORTS`/`-VPORTS`, `VPCLIP RECT` and
//! `VPCLIP` polygon, `VPSCALE`, `LAYVPI` and the `ALIGNSPACE`/`VPSYNC`
//! viewport-alignment writes each publish exactly one revision and one undo
//! step. The typed `PAGESETUP`/`PSETUPIN` writes live here too
//! (`page_setup_write`). `LAYVPI` writes real per-viewport layer overrides
//! ([`cad_db::PaperViewport::layer_overrides`]): the no-argument form applies
//! them to every viewport of the active layout **except the current one** (the
//! session `CVPORT` marker, AutoCAD's own default) and the explicit-index form to
//! one viewport; neither touches the global layer table. `VPSCALE` and `VPCLIP`
//! target the same marker unless their payload carries an explicit index. The
//! full boundary is in [`crate::command_id::layout`].
//!
//! `MVIEW` and both `VPCLIP` forms (rectangle and polygon, with their viewport
//! targeting) live in the sibling `app_layout_mview` and `app_layout_vpclip`
//! modules; `ALIGNSPACE`/`VPSYNC` live in
//! `app_layout_viewport_align`. They are declared here (with an explicit
//! `#[path]`) so this module keeps one dispatch and stays inside the 1000-line
//! code gate.

#![allow(unused_imports, unused_macros)]
use super::*;

#[path = "app_layout_mview.rs"]
mod mview;
#[path = "app_layout_viewport_align.rs"]
mod viewport_align;
#[path = "app_layout_vpclip.rs"]
mod vpclip;
// `CHSPACE` (model space <-> the active layout's paper space) is a paper-space
// write built on this module's viewport helpers, so it is declared here too.
#[path = "app_layout_chspace.rs"]
mod chspace;
// `LAYOUT COPY` (the duplicate form) is another layout-table write; it is split
// out so this module stays inside the 1000-line code gate.
#[path = "app_layout_copy.rs"]
mod copy;

use cad_db::{DrawingDatabase, PaperViewport, PlotRotation};
use cad_history::{drawing_patch, layout_patch, DrawingUndoRecord};

use crate::app_drawing::{layout_row, next_transaction_id};
use crate::app_layout_geometry::{
    clip_center, grid_viewports, grid_viewports_on_sheet, resolve_viewport_scale, sheet_size,
};
use crate::app_layout_names::{
    find_layout_named, resolve_layout_name, validate_layout_name, LayoutSummary,
};
use crate::app_layout_session::VPMAX_RESTORE_VIEW;

// The 2026-11-11 paper-space writes (`MVSETUP`, `PSBSCALE`, `PSTSCALE`), split
// out so this file stays inside the code-size gate. It reuses this module's
// viewport helpers, so it is declared here rather than at the crate root.
#[path = "app_layout_paper.rs"]
pub(crate) mod paper_writes;

mod authored_plot_record;
mod layout_command;
mod page_setup_library;
mod write_vports_grid;
pub(crate) use authored_plot_record::{authored_plot_record, validate_paper_setup};
pub(crate) use write_vports_grid::{layout_viewports, require_paper_space};
