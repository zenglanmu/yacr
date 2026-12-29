//! `DRAWVIEW <orthographic> ... HIDDEN ROTATE <deg>`: both the visible
//! (`VIEW_<dir>`) and hidden (`VIEW_HIDDEN_<dir>`) copy layers spin about the
//! centre of their combined pre-rotation projected bounds. The pair keeps its
//! layer/space/id/draw_order/type_key (and the hidden layer's `DASHED`
//! reference), the side viewport re-fits the combined rotated bounds, `VIEW_TOP`
//! stays put, and the rotation record is keyed by the visible layer so
//! `DRAWMODELITEMS` applies it for a selection on either layer or across the
//! pair. `ROTATE 0` matches an omitted rotation and records nothing; the
//! existing plain `DRAWVIEW ... ROTATE` paths stay byte-for-byte untouched.

#![allow(unused_imports, unused_macros)]
use super::hidden_view_selection_helpers::*;
use super::hidden_view_selection_helpers::{revision, viewport_transform};
use super::view_curves_helpers::*;
use super::*;
include!("hidden_front.rs");
include!("hidden_rotate.rs");
include!("hidden_rotate_keeps.rs");
