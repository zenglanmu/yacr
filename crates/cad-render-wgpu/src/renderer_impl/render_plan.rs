//! Frame preparation and planning phases of [`Renderer::render_with_projection`].
//!
//! The preparer commits the frame's view/light bookkeeping and grows the
//! frame-constant tables (target, cursor buffer, selection flags, inverted mask
//! ring). The planner then builds the draw-order cache and chooses this page's
//! accepted batch set. Both are pure phase boundaries: the caller resumes with
//! the same renderer state it would have had inline.

use super::overlay::OverlayPlan;
use super::*;
include!("frame_plan.rs");

impl Renderer {}
include!("prepare_render.rs");
include!("plan_render.rs");
