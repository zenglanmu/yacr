//! Display primitives and their scalar resolution helpers.

#![allow(unused_imports, unused_macros)]
use super::*;

mod display_fragment;
mod image_vertex;
pub use display_fragment::{
    precision_for_kernel_mesh, precision_for_source, resolve_alpha, resolve_color,
    resolve_linetype, resolve_lineweight, subdivide_dashes, DisplayFragment,
};
pub use image_vertex::{ConicSegment, DisplayPrimitive, ImageVertex, MASK_BOUNDARY_DEGENERATE};
