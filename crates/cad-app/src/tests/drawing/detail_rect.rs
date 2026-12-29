//! `DETAILVIEW RECT x1 y1 x2 y2`: an axis-aligned rectangular detail boundary
//! clips the top model geometry, writes a closed four-LINE border and a
//! parent-view rectangle marker, and adds the same paper viewport as the
//! circular form.

use super::*;
use crate::tests::inquiry::app_from_builder;
include!("rect_detail_clips.rs");
include!("rect_detail_refuses.rs");
