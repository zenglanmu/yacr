//! Read-only queries over [`DrawingDatabase`] and the display-state snapshots.

#![allow(unused_imports, unused_macros)]
use std::sync::Arc;

use cad_domain::*;

use super::DrawingDatabase;
use crate::dim_style::DimStyle;
use crate::entity::{DbEntity, EntityRenderAttributes};
use crate::mleader_style::{MLeaderStyle, MLeaderStyleResolution};
use crate::tables::{
    ActiveAnnotationScale, BlockDefinition, BlockMetadata, DynamicBlockParameter,
    DynamicBlockVisibility, Layer, LayerAttributes, Layout, LineType, PlotMargins, PlotPaperUnits,
    PlotProvenance, PlotRotation, PlotSettingsRecord, PlotType, Scale, Style, StyleAttributes,
};
use crate::xref::ExternalReference;

mod external_reference;
mod id;
mod visibility_membership;
pub use visibility_membership::{
    EntityDisplayState, VisibilityMembership, VisibilityStateMembership,
};
