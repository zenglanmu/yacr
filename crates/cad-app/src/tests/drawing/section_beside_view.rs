//! `SECTIONVIEW` on a sheet that already has a projected side view: the
//! existing second viewport keeps the right-top band, the section takes the
//! right-bottom band (three viewports total), and the historical one-viewport
//! layout stays unchanged.

use super::*;
use crate::tests::inquiry::app_from_builder;
include!("sectionview_after.rs");
include!("sectionview_beside.rs");
