//! `DRAWVIEW` on a sheet that already has a projected view: further
//! directions append their own `VIEW_<direction>` copy layer and paper
//! viewport up to four side views (`top + 4`). `VIEW_TOP` is never duplicated;
//! each viewport only leaves its own copy layer unfrozen; a repeated direction
//! stays `drawing.view_exists` and a fifth side view is `drawing.view_limit`.
//! A later side view can also be rotated (`DRAWVIEW ... ROTATE`) without
//! touching the top or the earlier side view, and its layer stays selectable
//! for `DRAWMODELITEMS`/`DRAWSMARTDIM`.

use super::view_curves_helpers::*;
use super::*;
include!("second_third.rs");
include!("second_view.rs");
