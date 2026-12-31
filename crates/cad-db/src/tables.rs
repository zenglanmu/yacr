//! Layer, block, layout and style tables.

#![allow(unused_imports, unused_macros)]
use crate::entity::LinetypePattern;
use cad_domain::*;

mod layer;
mod to_degrees;
pub use layer::{
    ActiveAnnotationScale, BlockDefinition, BlockMetadata, DynamicBlockParameter,
    DynamicBlockParameterValue, DynamicBlockState, DynamicBlockVisibility, Layer, LayerAttributes,
    LayerColor, LayerLineWeight, Layout, LineType, PaperViewport, PlotRotation, Scale, Style,
    StyleAttributes, DEFAULT_LINETYPE_NAME, FONT_TOKEN_MAX, HEIGHT_MAX, OBLIQUE_ANGLE_MAX,
    WIDTH_FACTOR_MAX,
};
pub use to_degrees::{PlotMargins, PlotPaperUnits, PlotProvenance, PlotSettingsRecord, PlotType};
