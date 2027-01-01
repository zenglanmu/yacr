//! Host controller contract tests, grouped by theme.
//!
//! The shared imports below are re-globbed by each child module, so the theme
//! modules (`tools`, `document`, `status`, `snap`, `toggles`) all see the same
//! host types, `p(...)` point helper and snap-cache probe without duplication.

use super::databases::{p, snap_target_build_count};
use super::*;

mod align;
mod array;
mod chamfer_fillet;
mod clipboard;
mod constraint_import;
mod curve_edits;
mod dimension;
mod dirty_scope;
mod document;
mod domain;
mod draw_pick;
mod dyn_input;
mod dyn_lock;
mod explode;
mod hatch_pick;
mod header_variables;
mod layer_state_import;
mod mesh_jobs;
mod mleader_tool;
mod mtext;
mod multiple;
mod ortho;
mod persisted_settings;
mod polar;
mod polygon;
mod properties;
mod slice_plane;
mod snap;
mod snap_grid;
mod solids;
mod status;
mod stretch;
mod text_edit;
mod toggles;
mod tool_parameter;
mod tools;
mod typed_dimensions;
mod vendor_rows;
mod wipeout;
