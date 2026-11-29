//! Layer, block, layout and style tables.

#![allow(unused_imports, unused_macros)]
use crate::entity::LinetypePattern;
use cad_domain::*;

mod layer;
mod to_degrees;
pub use layer::{
    ActiveAnnotationScale, BlockDefinition, BlockMetadata, DynamicBlockState,
    DynamicBlockVisibility, Layer, LayerAttributes, LayerColor, LayerLineWeight, Layout, LineType,
    PaperViewport, PlotRotation, Scale, Style, DEFAULT_LINETYPE_NAME,
};
pub use to_degrees::{PlotMargins, PlotPaperUnits, PlotProvenance, PlotSettingsRecord, PlotType};
