//! Platform-independent identities and semantic contracts.
#![allow(unused_imports, unused_macros)]
#![allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::field_reassign_with_default,
    clippy::large_enum_variant,
    clippy::if_same_then_else
)]

use std::fmt;

pub mod appearance;
pub mod application;
pub mod assembly;
pub mod attribute;
mod block_clip;
pub mod body;
pub mod brep;
/// Retained true semantics (`base`, unit `direction`, `ray` vs `xline`) of an
/// `XLINE` / `RAY` entity whose stored display geometry is a finite segment.
pub mod construct_line;
mod dimension;
mod dimension_synthesis;
pub mod display;
pub mod field;
/// Shared DXF GDT-font (`gdt.shx`) parsing, symbol table and vector glyphs.
pub mod gdt;
pub mod georeference;
pub mod hatch;
pub mod hatch_entity;
pub mod material;
mod multileader;
// The MULTILEADER text angle type (`174`/`175`) and the creation override bits,
// split out for the code-size gate.
mod multileader_angle;
// The MULTILEADER creation path (ADR 0019 F.2), split out for the code-size gate.
mod multileader_create;
// The MULTILEADER annotation content kinds and their payloads (block / MText /
// tolerance), split out for the code-size gate; `multileader` re-exports them.
mod multileader_content;
pub mod param;
mod pbr;
pub mod relation;
pub mod resource;
pub mod scene;
pub mod section;
pub mod table_entity;
mod texture;
pub mod view;
pub use appearance::{
    sanitize_linetype_scale, EntityColor, EntityLineType, EntityLineWeight, EntityTransparency,
    LinetypePattern,
};
pub use application::ApplicationDomain;
pub use assembly::{MateKind, MateRow, MateTable, MATE_CAP};
pub use attribute::{
    AttributeAppearance, AttributeDefinition, AttributeFlags, AttributeText, AttributeValue,
};
pub use block_clip::{validate_clip_depth, BlockClip, ClipDepthError};
pub use body::{Body3d, BodyDisplay, BodyExact, BodyKind};
pub use brep::{BrepCurve, BrepData, BrepFace, BrepLoop, BrepPlacement, BrepShell, BrepSurface};
pub use construct_line::ConstructLine;
pub use hatch_entity::*;
pub use multileader::*;
pub use multileader_angle::*;
pub use multileader_create::MAX_CREATED_LEADER_VERTICES;
pub use pbr::MeshPbr;
pub use resource::{
    bundled_kind_of_extension, is_valid_bundled_key, BundledKind, UnknownBundledKind,
    RESOURCE_KEY_HEX_LEN, RESOURCE_KEY_MAX_LEN,
};
pub use table_entity::*;
pub use texture::{is_valid_texture_key, TEXTURE_KEY_HEX_LEN, TEXTURE_KEY_MAX_LEN};
pub use view::{
    NamedView, NamedViewError, NamedViewTable, SourceSurface, SourceSurfaceKind,
    SourceSurfaceTable, SourceSurfaceView, ViewCamera, ViewCrop, ViewProjection, ViewRange,
    MAX_NAMED_VIEW_NAME_CHARS, NAMED_VIEW_CAP, SOURCE_SURFACE_CAP,
};

#[cfg(test)]
mod dimension_tests;
pub use dimension::{
    break_gaps_for_crossings, breaks_overlap, compare_breaks, merge_breaks,
    rebuild_dimension_breaks, BreakRebuild, DimensionAssocAnchor, DimensionAssociativity,
    DimensionBreak, DimensionBreakSource, DimensionBreakSourceKind, DimensionBreakTarget,
    DimensionDefinition, DimensionGeometry, DimensionJog, DimensionKind, DimensionPoints,
    DimensionStyleValues, DimensionTextFormat, DIMBREAK_GAP_WIDTH, MAX_DIMENSION_BREAK_SOURCES,
};
pub use dimension_synthesis::{
    angular_lines_synthesis, angular_synthesis, arrowhead, format_measurement, line_between,
    linear_synthesis, ordinate_synthesis, perpendicular, project_onto_line, radial_synthesis,
    readable_angle, resolve_measurement_text, SynthesizedDimension,
};
pub use field::{
    FieldChild, FieldHostKind, FieldObjectRef, FieldRow, FieldSpan, MAX_FIELDS_PER_HOST,
    MAX_FIELD_NESTING_DEPTH, MAX_FIELD_OBJECT_REFS,
};
pub use georeference::{
    GeoReference, GeoReferenceAxis, GeoReferenceKind, GEOREFERENCE_DEFINITION_MAX_CHARS,
    GEOREFERENCE_NAME_MAX_CHARS, GEOREFERENCE_UNIT_MAX_CHARS, GEOREFERENCE_WKT_MAX_CHARS,
};
/// The ADR's `BoundaryEdge`, re-exported under a qualifying name so the
/// importer's acadrust `BoundaryEdge` stays unambiguous; the unaliased type is
/// [`hatch_entity::BoundaryEdge`].
pub use hatch_entity::BoundaryEdge as HatchBoundaryEdge;
pub use hatch_entity::{
    HatchAssocPath, HatchAssociativity, HatchFill, HatchGeometry, HatchGradient, HatchLoop,
    HatchLoopFlags, HatchPattern, HatchPatternLine, HatchPatternType, HatchPlane, HatchStyle,
};
macro_rules! ids {
    ($($name:ident),*) => {$(
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(pub u128);
    )*};
}
ids!(
    DocumentId,
    DatabaseId,
    ObjectId,
    EntityId,
    LayerId,
    BlockId,
    LayoutId,
    StyleId,
    LinetypeId,
    ScaleId,
    DimStyleId,
    MLeaderStyleId,
    ViewportId,
    TransactionId,
    RequestId,
    ResourceId
);
mod semantic;
pub use semantic::*;
mod work_plane;
pub use work_plane::ray_work_plane;
pub mod constraint;
pub mod guide;
#[path = "lib/lib_default.rs"]
mod lib_default;
#[path = "lib/lib_mesh.rs"]
mod lib_mesh;
#[path = "lib/lib_revision.rs"]
mod lib_revision;
#[cfg(test)]
mod lib_tests;
pub mod ymodel;
pub(crate) use lib_mesh::canonical_edge_bits;
pub use lib_mesh::{mesh_edge_key, Mesh};
pub use lib_revision::{
    pending, text_line_spacing_factor_from_dxf, text_width_factor_from_dxf, wrap_width_from_dxf,
    Bounds3, CadError, CadResult, Completeness, Diagnostic, DocumentIdentity, EntityCapability,
    GeometrySource, ImageAdjust, ImageClip, InstancePath, Point3, Precision, Ray3, Registration,
    Revision, SceneIdentity, SelectionRef, SpaceId, SubElementId, SupportStatus, TaskStamp,
    TextAlignH, TextAlignV, TolerancePolicy, Transform3, Unit, UnitContext, WorkPlane, WorldAxis,
    DEFAULT_TEXT_LINE_SPACING_FACTOR, DEFAULT_TEXT_WIDTH_FACTOR, MAX_TEXT_LINE_SPACING_FACTOR,
    MIN_TEXT_LINE_SPACING_FACTOR,
};
