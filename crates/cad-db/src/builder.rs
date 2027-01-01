//! The sanctioned construction path for a [`DrawingDatabase`].
#![allow(unused_imports, unused_macros)]
use crate::dim_style::DimStyle;
use crate::drawing::DrawingDatabase;
use crate::entity::{DbEntity, EntityRenderAttributes};
use crate::mleader_style::MLeaderStyle;
use crate::tables::{
    ActiveAnnotationScale, BlockDefinition, BlockMetadata, DynamicBlockParameter,
    DynamicBlockParameterValue, DynamicBlockVisibility, Layer, LayerAttributes, Layout, LineType,
    PlotSettingsRecord, Scale, Style, StyleAttributes,
};
use crate::xref::ExternalReference;
use cad_domain::ymodel::IdCounters;
use cad_domain::*;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

mod field;
mod finish;
mod next_construction_nonce;
mod set_block_metadata;
mod set_entity_construct_line;
pub use next_construction_nonce::DrawingDatabaseBuilder;
pub(crate) use next_construction_nonce::{next_construction_nonce, NEXT_CONSTRUCTION_NONCE};
