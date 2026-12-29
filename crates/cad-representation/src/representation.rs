//! Display representations and the representation context.

#![allow(unused_imports, unused_macros)]
use super::*;
use std::sync::atomic::{AtomicU64, Ordering};

mod conic_stats;
pub(crate) mod new;
pub use conic_stats::{
    AnnotationScaleRef, AttributeDisplay, ConicStats, DisplayRepresentation, RepresentationContext,
    XRAY_BODY_ALPHA,
};
