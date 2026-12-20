//! Disposable CPU display descriptions; no surfaces or GPU commands.
//!
//! Spec v2.0 §4.8: providers turn a read-only entity view plus resource/style
//! context into display primitives and a completeness report. They never touch a
//! UI toolkit, GPU objects or the event loop, and they never mutate the database.

use cad_db::{
    DbEntity, DrawingDatabase, EntityColor, EntityLineType, EntityLineWeight,
    EntityRenderAttributes, EntityTransparency, LayerAttributes, LayerLineWeight, LinetypePattern,
};
use cad_domain::*;
use cad_geometry::{tessellate_geometry, TessellationParams};
use cad_kernel_adapter::{TessellationMesh, TessellationOutcome, TessellationResult};
use cad_resources::pointcloud::DecodedPointCloudCache;
use cad_resources::{image_resource_key, DecodedImage, DecodedImageCache, ResourceKey};
use std::sync::Arc;

/// Default display colour when a fragment carries no resolved source colour.
///
/// `[1, 1, 1]` is white, AutoCAD's nominal default entity colour (ACI 7), so the
/// fallback is a documented convention rather than an invented value.
pub const DEFAULT_RENDER_COLOR: [f32; 3] = [1.0, 1.0, 1.0];

/// Default lineweight in millimetres for an unresolved value or acadrust's
/// `LineWeight::Default`. AutoCAD's nominal default is 0.25 mm. The renderer
/// does **not** draw this width yet; it is carried so the gap is reported
/// (`docs/entity-style.md`).
pub const DEFAULT_LINEWEIGHT_MM: f32 = 0.25;

pub mod text;

pub mod shx;

pub mod layout;

pub use layout::{
    build_paper_space, build_paper_space_plot, build_paper_space_plot_with_viewport_overrides,
    build_paper_space_with_viewport_overrides, clip_image_quad_to_rect, clip_mesh_to_rect,
    clip_polygon_to_rect, clip_polyline_to_rect, clip_reason, enumerate_layouts,
    paper_per_model_from_view, viewport_reason, viewport_transform, ClipRefusal, LayoutDescriptor,
    SpaceSelection, ViewportState, ViewportTransform, ViewportUnsupported,
};

pub mod plot;

pub use plot::{
    describe as describe_plot, layout_plot_scale, map_model_through_stored_viewport,
    map_model_through_viewport, normalize_degrees, plan_plot, plan_plot_for_record,
    plan_plot_rotated, to_millimetres, PlotPage, PlotScale, PlotTarget, MM_PER_INCH,
};

pub mod plot_vector;

pub use plot_vector::{
    build_vector_document, build_vector_document_with_layers, render_pdf, render_pdf_pages,
    render_plot_pdf, render_plot_svg, render_svg, vector_diagnostic, VectorDocument, VectorPage,
    VectorPath, PAPER_BACKGROUND,
};

pub mod visibility;

pub use text::{
    mtext_projection, parse_mtext, sanitize_text, text_issue, FontEngine, MTextProjection,
    ParsedText, ProjectedChar, ShapedText, StackedFraction, TextColor, TextFormatIssue, TextLine,
    TextRun,
};
pub use visibility::{
    entity_effectively_visible, layer_is_visible, reference_effectively_visible,
    walk_reference_effective_layers,
};
mod primitive;
mod provider;
mod representation;
mod transform;

pub use primitive::*;
pub use provider::*;
pub use representation::*;
pub use transform::*;

#[cfg(test)]
mod tests;
