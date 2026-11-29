//! The real, acadrust-free tessellator for a neutral B-rep payload, including
//! assembly, budget enforcement and open-edge detection.

#![allow(unused_imports, unused_macros)]
use super::*;

mod brep_tessellator_2;
mod tessellate_brep;
pub(crate) use brep_tessellator_2::{
    face_is_nurbs, refusal_detail, refusal_diagnostics, tessellate_exchange_neutral, with_refusal,
};
pub use brep_tessellator_2::{tessellate_exchange, tessellate_exchange_with, BrepTessellator};
pub(crate) use tessellate_brep::{detect_open_edges, tessellate_brep};
