//! Dimension and LEADER entry points: subtype dispatch, text placement and the
//! unsupported/degenerate fallbacks.
//!
//! Submodule of [`crate::dimension`].
//!
//! The modelled subtypes (ADR 0017 A.1/A.3 plus Round 56's arc-length and
//! large-radial) map to the domain [`DimensionGeometry`] via
//! [`DimensionGeometry::synthesized`], so the block-less import and the
//! creation path share one display builder (ADR 0017 A.4 invariant 1).

#![allow(unused_imports, unused_macros)]
use super::*;
use acadrust::entities::{Dimension, DimensionBase, Leader, LeaderPathType};

mod dimension_text;
mod place_dimension_member;
pub(crate) use dimension_text::unit_degradation;
pub(crate) use place_dimension_member::{dimension_definition, place_dimension_member};
