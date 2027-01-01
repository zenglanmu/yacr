//! `OVERKILL` — AutoCAD 2026's *Delete Duplicate Objects* (`-OVERKILL`).
//!
//! The dialog model is one comparison precision (**tolerance**) plus per-property
//! ignore toggles and four option groups. This module implements that model over
//! the modelled entity set; [`OverkillSettings`] is the typed payload and
//! [`Application::overkill`] the write path.
//!
//! ## What is compared
//!
//! Two selected entities are compared only when they are in the **same space**
//! and every property the settings do **not** ignore is equal:
//!
//! * layer id (unless `ignore_layer`),
//! * stored display colour / linetype *name* / lineweight / transparency (each
//!   unless its ignore toggle is set),
//! * the entity's own linetype scale, within the tolerance (unless
//!   `ignore_linetype_scale`).
//!
//! Thickness, plot style and material are **not modelled** on a `cad-db` entity.
//! The default settings ignore them (the only honest answer); asking to *compare*
//! one is the named `overkill.<property>_not_modelled` refusal rather than a
//! silently weaker comparison.
//!
//! ## What is removed / combined
//!
//! 1. **Duplicate objects** of the comparable kinds (LINE, LWPOLYLINE, CIRCLE,
//!    ARC, SPLINE) within the tolerance; the survivor is the lowest
//!    `(draw_order, id)`, so a delete can never pick the wrong copy.
//! 2. **Polyline segment optimisation** (when `optimize_segments` and not
//!    `do_not_break_polylines`): zero-length segments and immediately repeated
//!    (out-and-back) straight segments are removed from each polyline. A polyline
//!    that collapses below two vertices is deleted.
//! 3. **Collinear LINE combines**: partially overlapping segments
//!    (`combine_partial_overlap`) and segments that merely touch end to end
//!    (`combine_end_to_end`) are replaced by their union. The keeper is the
//!    lowest `(draw_order, id)` and is updated in place; the other LINE is
//!    deleted.
//! 4. **Arcs over circles**: an ARC that lies on a comparable CIRCLE's
//!    circumference is redundant and is deleted.
//! 5. **Duplicate segments across objects** (when `optimize_segments`): a
//!    standalone LINE or ARC that exactly reproduces one segment of a comparable
//!    LWPOLYLINE is deleted. The polyline is the keeper for this cross-object
//!    comparison and is never modified by it (`do_not_break_polylines` only
//!    controls step 2).
//!
//! `maintain_associative` has no association model to maintain; it is a **named
//! no-op** reported by `overkill.associative_noop`. Polyline segment *width* is
//! not modelled either; `ignore_polyline_segment_width` is reported as a no-op
//! (`overkill.segment_width_not_modelled`) and the other value changes nothing.
//!
//! Every write is **one transaction / one undo step**. A refused command opens no
//! transaction, bumps no revision and records no undo entry.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{EntityLineType, EntityRenderAttributes};

mod compare;

use compare::{
    points_equal, properties_match, same_duplicate_geometry, vdot, vnorm, vscale, vsub, within,
};

mod counts;
#[allow(clippy::module_inception)]
mod overkill;
mod overkill_settings;
pub(crate) use counts::{overkill_settings, Counts};
pub use overkill_settings::OverkillSettings;
pub(crate) use overkill_settings::{
    collinear_merge, optimize_polyline, polyline_segments, Candidate, Collinear,
    PolylineOptimization,
};
