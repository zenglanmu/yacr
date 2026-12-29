//! `DRAWSMARTDIM`: auto-typed linear/diameter/radius dimension on the selected
//! model line, circle or arc.

use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{Layout, PaperViewport};
use cad_domain::{Completeness, LayoutId, Transform3};
include!("smart_dim_writes.rs");
include!("smart_dim_refuses.rs");
