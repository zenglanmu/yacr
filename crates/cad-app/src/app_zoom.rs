//! The **discrete** view commands: framing (`FIT`), `ZOOM WINDOW` and
//! `ZOOM PREVIOUS`.
//!
//! Split out of `application.rs` to keep both files inside the code-size budget.
//! Nothing here is a second camera authority: every function mutates the
//! viewport of the [`crate::Command`] it is handed, through the same
//! [`crate::Camera`] value the rest of the application uses, and none of them
//! writes the drawing, the database revision or a `cad-history` entry — a view
//! command is session state only.
//!
//! ## One rect → (centre, scale) rule
//!
//! [`Application::framing_rect`] is the **single** mapping from a world
//! rectangle to the plan camera that frames it, used by `FIT` and by
//! `ZOOM WINDOW` with different margins:
//!
//! ```text
//! cx    = (min.x + max.x) / 2
//! cy    = (min.y + max.y) / 2
//! ex    = max(max.x - min.x, 1e-6)
//! ey    = max(max.y - min.y, 1e-6)
//! scale = max(ex / w, ey / h) * margin          (w, h = logical size, floored at 1)
//! ```
//!
//! `max(ex / w, ey / h)` is what makes the **tighter** axis decide: the
//! rectangle then fits horizontally *and* vertically, centred on the viewport.
//!
//! The margin is the one declared difference between the two commands:
//!
//! * `FIT` uses [`FIT_MARGIN`] (`1.05`), the pre-existing one-pixel-in-twenty
//!   breathing room around the drawing;
//! * `ZOOM WINDOW` uses [`WINDOW_MARGIN`] (`1.0`), i.e. the picked rectangle
//!   fills the viewport **exactly**. That is our choice, declared here: AutoCAD
//!   also fills the window, but any residual padding it applies is not
//!   documented, so claiming parity on a few-percent margin would be a guess.
//!   An exact fit is reproducible and contract-tested.

#![allow(unused_imports, unused_macros)]
use super::*;

use cad_db::{BoundsAccumulator, DrawingDatabase};
use cad_representation::{viewport_transform, ViewportState};
use cad_spatial::pick_world_bounds;

mod fit_margin;
mod framing_rect;
mod selected_object_bounds;
pub use fit_margin::{canonical_logical_rect, FIT_MARGIN, WINDOW_MARGIN};
pub(crate) use fit_margin::{paper_layout_bounds, ActiveSpaceFrame, FitResult};
