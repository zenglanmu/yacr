//! Dimension and LEADER entry points: subtype dispatch, text placement and the
//! unsupported/degenerate fallbacks.
//!
//! Submodule of [`crate::dimension`].
//!
//! The seven modelled subtypes (ADR 0017 A.1/A.3) map to the domain
//! [`DimensionGeometry`] via [`DimensionGeometry::synthesized`], so the
//! block-less import and the creation path share one display builder (ADR 0017
//! A.4 invariant 1). Arc-length and large-radial dimensions are **not** in the
//! ADR kind set; they keep the pre-P5a compound synthesis (declared in the
//! capability table), using the shared synthesis helpers the domain exposes.

#![allow(unused_imports, unused_macros)]
use super::*;
use acadrust::entities::{Dimension, DimensionBase, Leader, LeaderPathType};

mod dimension_text;
mod place_dimension_member;
pub(crate) use dimension_text::unit_degradation;
pub(crate) use place_dimension_member::{dimension_definition, place_dimension_member};
