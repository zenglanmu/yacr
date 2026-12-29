//! `DRAWMODELITEMS` with a `DETAIL_*` or `SECTION_*` copy-layer selection:
//! the selected copy layer picks the matching detail/section viewport
//! (transform and clip) and projects the top model geometry with the identity
//! (model XY) rotation those copies were written in. `VIEW_*` directions keep
//! their existing rotation rules; model and mixed selections still fall back
//! to the first supported viewport.

use super::*;
use crate::tests::inquiry::app_from_builder;
include!("view_layer.rs");
include!("model_items_selected_detail.rs");
