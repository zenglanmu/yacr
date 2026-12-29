//! `DRAWMODELITEMS` with a selected `VIEW_<direction>` copy layer rotates the
//! model points, normals and axes by the same `DRAWVIEW` projection rotation
//! the copy used before mapping them through the selected viewport. Model
//! measurements stay true 3D values; curves whose rotated normal is edge-on to
//! the view are skipped, while tilted circles and arcs are dimensioned at
//! their projected ellipse/elliptical-arc positions.

use super::*;
use crate::tests::inquiry::app_from_builder;
include!("view_layer_rotation.rs");
include!("iso_selection.rs");
