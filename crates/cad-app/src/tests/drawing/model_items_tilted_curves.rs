//! `DRAWMODELITEMS`: tilted (non-facing, non-edge-on) model CIRCLE/ARC rows
//! are dimensioned at their projected ellipse/elliptical-arc positions while
//! the value text keeps the true model diameter/radius. Facing circles and
//! arcs keep the old circular radius path; edge-on circles and arcs are still
//! skipped. The `DRAWVIEW ... ROTATE <deg>` extra paper-plane rotation applies
//! to the new tilted paths too.

use super::*;
use crate::tests::inquiry::app_from_builder;
include!("iso_tilted.rs");
include!("side_circle.rs");
