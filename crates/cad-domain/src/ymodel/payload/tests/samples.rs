//! Payload samples, one per semantic geometry variant plus the nested
//! alternatives the one-per-class samples do not reach.
//!
//! Split out of `tests/mod.rs` for the code-size ceiling. The samples are built
//! through the restore constructors wherever the validating constructors would
//! refuse synthetic data (`DimensionGeometry`, `HatchGeometry`,
//! `MultiLeaderGeometry`, `TableGeometry`) — the same path a document load
//! takes.

#![allow(unused_imports, unused_macros)]
use super::{origin, p, z_axis};
use crate::dimension::DisplaySource;
use crate::{
    BlockId, Body3d, BodyDisplay, BodyExact, BodyKind, BoundaryEdge, BrepCurve, BrepData, BrepFace,
    BrepLoop, BrepPlacement, BrepShell, BrepSurface, Completeness, DimensionDefinition,
    DimensionGeometry, DimensionKind, DimensionPoints, DimensionStyleValues, HatchFill,
    HatchGeometry, HatchGradient, HatchLoop, HatchLoopFlags, HatchPatternType, HatchPlane,
    HatchStyle, ImageAdjust, ImageClip, MLeaderBackground, MLeaderBlockContent, MLeaderBreak,
    MLeaderColor, MLeaderColumns, MLeaderContent, MLeaderLine, MLeaderLineBreak, MLeaderLineExtras,
    MLeaderPathType, MLeaderReserved, MLeaderRoot, MLeaderRootExtras, MLeaderStyleValues,
    MLeaderText, MLeaderTextAngle, Mesh, MeshPbr, MultiLeaderGeometry, PlaneFrame, Precision,
    Revision, SemanticGeometry, StyleId, SubElementId, TableBorder, TableCellAlignH,
    TableCellAlignV, TableCellAlignment, TableCellBorders, TableCellGeometry, TableCellMargins,
    TableColumnGeometry, TableDisplayAppearance, TableFrame, TableGeometry, TableRowGeometry,
    TableRowStyle, TableStyleValues, TextAlignH, TextAlignV, TextLineSpacing, TextLineSpacingStyle,
    Transform3,
};

// ---------------------------------------------------------------------------
// Samples for the analytic classes.
// ---------------------------------------------------------------------------

mod mesh_sample;
mod mleader_sample;
pub(crate) use mesh_sample::{
    attribute_definition_sample, body_sample, boundary_edges, brep_sample, dimension_sample,
    dimension_style_sample, display_child, hatch_loop_sample, hatch_sample, image_sample,
    insert_with_attributes_sample, mesh_sample, mleader_style_sample, pointcloud_sample,
    text_sample, PBR_EMISSIVE_KEY, PBR_NORMAL_KEY, PBR_OCCLUSION_KEY, PBR_TEXTURE_KEY,
};
pub(crate) use mleader_sample::{
    mleader_sample, table_cell_sample, table_row_style_sample, table_sample, table_style_sample,
};
