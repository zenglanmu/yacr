//! `DRAWVIEW` five-projected-view sheet: after the first `DRAWVIEW` creates
//! `VIEW_TOP` plus one side view, further directions append up to four side
//! views (`top + 4`, five paper viewports). The historical two-, three- and
//! four-view bands are unchanged; the five-view sheet splits the right column
//! into three equal bands with the A4 `8 mm` gutter. A fifth side view is
//! refused by `drawing.view_limit` with the new four-side wording. The fourth
//! side view still honours `SCALE`/`ROTATE`, existing views re-fit at their own
//! scale, and `STANDARD`/`SECTIONVIEW`/`DETAILVIEW` keep their old limits.

use super::view_curves_helpers::*;
use super::*;
include!("five_projected.rs");
include!("fourth_side.rs");
