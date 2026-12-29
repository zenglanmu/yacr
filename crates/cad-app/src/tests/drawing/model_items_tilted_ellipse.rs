//! `DRAWMODELITEMS`: a full model ELLIPSE in a tilted (non-facing, non-edge-on)
//! view is dimensioned at the major axis of its projected ellipse while the
//! value text keeps the true model major diameter `Ø<2·|major_axis|>`. The
//! projected major axis comes from the singular values of the view-plane
//! projection matrix `A = [u_view, w_view]`. Facing ellipses keep the old
//! major-axis path verbatim; edge-on, degenerate and partial elliptical arcs
//! are still skipped. `DRAWSMARTDIM` reuses the same projection for a tilted
//! single model ELLIPSE (see `smart_dim_tilted_ellipse.rs`), while facing
//! ellipses and edge-on refusals keep the old behavior.

use super::*;
use crate::tests::inquiry::app_from_builder;
include!("tau_app.rs");
include!("iso_tilted_ellipse.rs");
