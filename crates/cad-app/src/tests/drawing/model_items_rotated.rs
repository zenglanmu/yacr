//! `DRAWMODELITEMS` selecting a `VIEW_<direction>` copy layer created with
//! `DRAWVIEW ... ROTATE <deg>` replays the extra paper-plane rotation the
//! `DRAWVIEW` copy used (same angle and pre-rotation projected bounds centre)
//! before mapping model points through the selected viewport. The record is
//! session state only: unrotated views and `ROTATE 0` record nothing, and a
//! redraw without rotation removes any stale entry. Measurements stay true
//! model values, and the unselected first-view fallback is unchanged.

use super::*;
use crate::tests::inquiry::app_from_builder;
include!("unrotated_rotate.rs");
include!("front_rotate.rs");
