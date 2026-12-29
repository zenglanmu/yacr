//! Selecting `DRAWVIEW ... HIDDEN` paired copy layers as one view.
//!
//! A HIDDEN viewport owns exactly two unfrozen copy layers, `VIEW_<dir>` and
//! `VIEW_HIDDEN_<dir>`. `DRAWMODELITEMS`, `DRAWSMARTDIM`, `CENTERMARK` and
//! `CENTERLINE` resolve either layer (and a selection spanning the pair) to
//! that one viewport; old single-copy-layer views behave as before and any
//! other double-layer state keeps the existing refusal and zero-write
//! behavior.

#![allow(unused_imports, unused_macros)]
use super::hidden_view_selection_helpers::*;
use super::hidden_view_selection_helpers::{revision, viewport_transform};
use super::view_curves_helpers::*;
use super::*;
include!("model_items_selected.rs");
include!("hidden_pair.rs");
