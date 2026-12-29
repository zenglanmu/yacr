use crate::layout::WorldRectBoundary;
use crate::*;

use cad_db::LayerScope;

use super::clip::ClipDepth;
use super::clip_emit::emit_clipped;
use super::default::chord_tessellation_params;
use super::depth::{
    conic_depth_span, depth_straddle_message, primitive_depth_kind, primitive_depth_span,
};
pub(super) use super::expand_helpers::report_xclip;
use super::expand_helpers::{clip_conic_region, emit_polyline, layer_linetype_pattern};
use super::mesh_texture::apply_material_texture;
use super::registry::ProviderRegistry;
include!("expand_entity.rs");
