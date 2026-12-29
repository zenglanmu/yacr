//! `DRAWMODELITEMS` with a projected-view copy layer selected: the selected
//! `VIEW_*` layer picks that view's viewport (transform and clip) and its
//! `DRAWVIEW` projection rotation for the projected model items. Model
//! geometry, mixed layers, block members, foreign documents and unmapped
//! `VIEW_*` layers all fall back to the first supported viewport with the
//! identity rotation.

use super::*;
use crate::tests::inquiry::app_from_builder;
include!("model_items_selected_front.rs");
include!("view_layers.rs");
