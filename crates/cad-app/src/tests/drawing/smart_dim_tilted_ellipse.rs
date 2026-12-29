//! `DRAWSMARTDIM` on a full model ELLIPSE whose plane is tilted relative to the
//! sheet's first supported (top) view: the leader sits at the major axis of the
//! projected ellipse (SVD of the projected axis matrix) while the `Ø` text
//! keeps the true model major diameter `2·|major_axis|`. Facing ellipses keep
//! the old path verbatim; edge-on, degenerate and partial elliptical arcs are
//! refused with the existing `drawsmartdim.*` error codes and zero writes.
//!
//! `DRAWSMARTDIM` projects model sources through the first supported viewport
//! of the sheet (the `MAKEDRAWING`/`DRAWVIEW` top view, identity rotation) and
//! never consults a `DRAWVIEW ... ROTATE` record for a model selection. The
//! FRONT/ISO/DIMETRIC/TRIMETRIC cases below therefore place the model ellipse
//! pre-rotated by that view's `projection_rotation`: the top-view projection of
//! the rotated geometry is exactly the paper projection the view itself would
//! produce (`drop_z(R·G)`), and the model major diameter is unchanged.

use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{Layout, PaperViewport};
use cad_domain::{Completeness, LayoutId, Transform3};
include!("smart_dim_tilted.rs");
include!("smart_dim_tilted_ellipse_refuses.rs");
