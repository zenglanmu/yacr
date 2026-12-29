//! `DRAWVIEW <direction> ... HIDDEN`: visible (`VIEW_<dir>`) and hidden
//! (`VIEW_HIDDEN_<dir>`) static LINE copies from the existing MAKE2D
//! hidden-line pass, their paired viewport layer overrides, bounds/scale,
//! appending, the four-side limit, refusals, budgets, undo and persistence.
//! The historical no-`HIDDEN` path stays byte-for-byte on its old geometry,
//! layers and diagnostics.

use super::view_curves_helpers::*;
use super::*;
include!("front_hidden.rs");
include!("hidden_scale.rs");
