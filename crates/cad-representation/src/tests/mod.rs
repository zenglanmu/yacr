//! Unit tests.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{
    BlockDefinition, DbObject, DrawingDatabaseBuilder, EntityLineType, EntityRenderAttributes,
    EntityTransparency, Layer,
};
use cad_kernel_adapter::{
    BrepCurve, BrepData, BrepFace, BrepLoop, BrepShell, BrepSurface, BrepTessellator,
    GeometryHandle, SolidExchange, SolidTessellator, TessellationBudget, TessellationRequest,
    TessellationTolerance,
};
use cad_resources::{image_resource_key, DecodedImage, ResourceLimits};

mod annotative;
mod attributes;
mod attributes_block;
mod basic;
mod blocks;
mod body3d;
mod bulge_arcs;
mod bylayer_color;
mod bylayer_style;
mod bylayer_transparency;
mod conic;
mod construction;
mod display_modes;
mod dynamic_block;
mod image;
mod kernel_mesh;
mod layer_zero_inheritance;
mod linetype;
mod mask;
mod material_paint;
mod point_cloud;
mod polyline_width;
mod primitive_points;
mod soften;
mod table_appearance;
mod xclip;
mod xclip_depth;

mod emitted_points;
mod entity;
pub(crate) use emitted_points::{
    arc_geometry, assert_points_close, circle_geometry, curve_entity, emitted_conics,
    emitted_points, geometry_db, insert_with_transform,
};
pub(crate) use entity::{
    annotative_attributes, assert_point_eq, attrs, attrs_linetype, attrs_styled, chord_baseline,
    context, dynamic_block_db, emitted_member_xs, emitted_text_height, empty_db, entity,
    image_context, image_entity, image_entity_with_clip, insert_entity, line_db, line_entity,
    line_primitives, p, p3, selection, square_brep, tessellate, text_entity, white_pixel,
};
