//! Typed `DRAWTITLE` and `DRAWDIM` command lines.
//!
//! `DRAWTITLE <FIELD> <text>` rewrites one title-block field (`title`, `sheet`,
//! `scale`). The text is the whole remainder (spaces preserved), limited to the
//! same 256 bytes the host accepts.
//!
//! `DRAWDIM <x1> <y1> <x2> <y2>` places one linear dimension annotation between
//! two **paper** points on the active projected view; `cad-app` maps them back
//! through the viewport and measures the model distance.

#![allow(unused_imports, unused_macros)]
use cad_app::{CommandId, CommandPayload, DrawingTitleInput};
use cad_domain::Point3;

mod datumaxis_argument;
mod datumplane_argument;
mod door_argument;
mod draftcheck_argument;
mod drawtitle_argument;
mod elevation_argument;
mod feature_history_argument;
mod framing_argument;
mod gridline_argument;
mod level_argument;
mod level_edit_argument;
mod make2d_argument;
mod paper_table_argument;
mod rollback_argument;
mod room_argument;
mod slab_argument;
mod symbols_argument;
mod thicken_argument;
mod wall_argument;
mod window_argument;
