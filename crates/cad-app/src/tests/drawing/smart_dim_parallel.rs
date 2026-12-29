//! `DRAWSMARTDIM` on two selected parallel model LINEs: perpendicular distance
//! written as a linear dimension (dimension line, end ticks, value text).
//! Collinear pairs are refused with zero writes.

use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{Layout, PaperViewport};
use cad_domain::{Completeness, LayoutId, Transform3};
include!("smart_dim_parallel_writes.rs");
include!("smart_dim_parallel_refuses.rs");
