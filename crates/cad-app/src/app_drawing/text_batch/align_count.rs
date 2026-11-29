//! `TEXTALIGN` (15 alignment modes and `DISTRIBUTE` gap spacing from estimated
//! extents) and `TCOUNT` (deterministic reading-order numbering).

#![allow(unused_imports, unused_macros)]
use super::shared::*;
use super::*;

mod text_align;
mod text_align_targets;
pub(crate) use text_align_targets::{
    align_x, align_y, current_mode_name, horizontal_anchor, reading_order, shift_bounds,
    vertical_anchor,
};
