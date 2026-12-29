//! `DETAILVIEW` copies a model CIRCLE/ARC wholly inside the boundary as an
//! exact CIRCLE/ARC entity, samples the partially crossing curves into clipped
//! LINE-segment approximations (`drawing.detail_approx`) and copies model
//! POINT entities inside or on the boundary as POINT entities, for the circle,
//! rectangle, rotated-ellipse and concave polygon boundary forms.

use super::*;
use crate::tests::inquiry::app_from_builder;
include!("circle_detail.rs");
include!("rect_boundary.rs");
