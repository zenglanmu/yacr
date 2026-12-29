//! `DRAWVIEW DIMETRIC` / `DRAWVIEW TRIMETRIC`: the two other orthogonal
//! axonometric views. Both use the shared `up = +Z` construction:
//!
//! * `DIMETRIC`: sight `(1, 1, 0.5)` normalised to `(2/3, 2/3, 1/3)`;
//!   paper x = `(-x + y)/√2`, paper y = `(-x - y + 4z)/(3√2)`. The model X
//!   and Y axes both project to `√5/3`, Z to `2√2/3` (two equal axes).
//! * `TRIMETRIC`: sight `(1, 0.75, 0.5)` normalised to `(4, 3, 2)/√29`;
//!   paper x = `(-3x + 4y)/5`, paper y = `(-8x - 6y + 25z)/(5√29)`. The
//!   model X/Y/Z axes project to `√(13/29)`, `√(20/29)` and `5/√29` (all
//!   different). Model +Z points up on the paper in both views.
//!
//! The views reuse every other `DRAWVIEW` rule: `VIEW_TOP` plus
//! `VIEW_DIMETRIC`/`VIEW_TRIMETRIC` copies, the right-band second viewport,
//! exact projection of circles/arcs to ellipses/elliptical arcs, exact
//! `Body3d` B-rep edges, static copies and the `drawing.view_created`
//! diagnostic.

use super::view_body_edges_helpers::*;
use super::view_curves_helpers::*;
use super::*;
include!("drawview_dimetric.rs");
include!("drawview_dimetric_trimetric.rs");
