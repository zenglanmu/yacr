//! `SECTIONVIEW ... VIEWSCALE <factor>`: the optional view scale enlarges the
//! section viewport transform about its paper centre; the section rectangle,
//! hatch, label, parent cut marker, layer overrides and clipping boundary stay
//! identical. Omitted and `1.0` keep the historical transform bit for bit.

use super::*;
use crate::tests::inquiry::app_from_builder;
include!("omitted_view.rs");
include!("angle_scale.rs");
