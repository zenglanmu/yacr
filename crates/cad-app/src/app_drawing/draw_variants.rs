//! The 2026-11-07 draw variants: WIPEOUT, `POLYGON CIRCUMSCRIBED`, and the
//! **authored-geometry** builders of PLINE/ELLIPSE/SPLINE.
//!
//! Split out of `drawing_create.rs` (which is at the file-size ceiling) so both
//! commands keep their full contracts next to each other. The methods are inherent
//! methods on [`Application`] in this same crate, so the dispatch in
//! `drawing_create::drawing_command` and the shared `commit_new_entity` funnel are
//! unchanged.
//!
//! The three builders at the bottom ([`authored_polyline_geometry`],
//! [`authored_ellipse_geometry`], [`authored_spline_geometry`]) are the single
//! validation point for the **programmatic** `CommandPayload::Geometry` arm of
//! PLINE, ELLIPSE and SPLINE. They author the shapes the *interactive* capture
//! cannot express yet (bulged/closed polylines, ellipse arcs and rotated ellipses,
//! CV splines of degree 2/3) while refusing — never silently rewriting — every
//! input outside the modeled 2D domain, with a stable `<selector>.<reason>` code
//! and no write. The click-capture arms of the same commands are untouched: they
//! keep their own fixed construction (see `drawing_create`).

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::command_payload::{UtilityPayload, WipeoutPayload};

mod authored_ellipse_geometry;
mod create_ellipse;
mod create_wipeout;
pub(crate) use authored_ellipse_geometry::{
    authored_ellipse_geometry, authored_spline_geometry, wipeout_geometry, MIN_WIPEOUT_AREA,
    MIN_WIPEOUT_VERTEX_SEPARATION,
};
pub(crate) use create_ellipse::{
    authored_polyline_geometry, draw_refusal, MIN_AUTHORED_BULGE, MIN_AUTHORED_VERTEX_SEPARATION,
};
