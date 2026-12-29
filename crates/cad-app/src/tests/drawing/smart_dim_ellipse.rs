//! `DRAWSMARTDIM` on a selected full model ELLIPSE: major-axis diameter
//! `Ø` text plus one leader line from the projected major-axis endpoint.

use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{Layout, PaperViewport};
use cad_domain::{Completeness, LayoutId, Transform3};
include!("smart_dim_writes_major.rs");
include!("smart_dim_refuses_degenerate.rs");
