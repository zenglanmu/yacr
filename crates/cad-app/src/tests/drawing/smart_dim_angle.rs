//! `DRAWSMARTDIM` on two selected model LINEs: acute angle dimension
//! (one paper ARC centered at the line intersection plus the angle TEXT).

use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{Layout, PaperViewport};
use cad_domain::{Completeness, LayoutId, Transform3};
include!("smart_dim_angle_writes.rs");
include!("smart_dim_angle_refuses.rs");
