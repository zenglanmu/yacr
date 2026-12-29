//! `DRAWVIEW ... ROTATE <deg>`: the requested projected copy (`VIEW_<dir>`)
//! spins in the paper plane about its own pre-rotation projected bounds
//! centre. The `VIEW_TOP` copy, the left viewport and the layer names stay
//! unchanged; the right viewport re-fits the rotated bounds and `SCALE` keeps
//! its meaning (a factor on the right viewport's paper-per-model scale).
//! `ROTATE 0` is bit-identical to an omitted rotation, and `DRAWVIEW STANDARD`
//! refuses any `ROTATE` (including zero) by `drawing.view_rotate`.

use super::view_curves_helpers::*;
use super::*;
include!("drawview_front.rs");
include!("drawview_non.rs");
