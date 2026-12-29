//! The view/camera half of `Application`.
//!
//! Split out of `application.rs` (2026-11-12) so both files stay inside the
//! 1000-line code gate. Every method is the same inherent impl on
//! [`Application`]; no public path changed.

#![allow(unused_imports, unused_macros)]
use super::*;

use crate::session_state::NavigationStepKind;

mod application_view_normal_is_vertical;
mod application_view_set_layer_visibilities;
mod application_view_zoom_at;
pub(crate) use application_view_normal_is_vertical::{add_tight_geometry_z, normal_is_vertical};
pub(crate) use application_view_set_layer_visibilities::enter_3d_observation;
