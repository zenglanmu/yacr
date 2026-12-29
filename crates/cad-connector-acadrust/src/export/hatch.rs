//! Reverse mapping: a first-class [`HatchGeometry`] → a real DXF `HATCH`.
//!
//! The exported record is the **definition**, never the derived display: a
//! HATCH persists its boundary loops, pattern identity, pattern definition
//! rows, style and seed points, and every consumer recomputes the clipped
//! lines (ADR 0018 §0.3/C). Writing the display instead would turn a hatch into
//! loose polylines and a mesh on the next open.
//!
//! Each property this writer cannot express is declared, not approximated:
//!
//! * associativity is not modelled, so group `71` is **always** `0` (§0.4);
//! * group `47` only exists when a loop carries the `DERIVED` bit, mirroring
//!   what the writer does (ADR B3);
//! * a gradient's `color_name`/`book_name` are dropped on import, so they cannot
//!   be written back (ADR U-12).

use acadrust::entities::{
    BoundaryEdge as DxfEdge, BoundaryPath, BoundaryPathFlags, CircularArcEdge, EllipticArcEdge,
    GradientColorEntry, Hatch as DxfHatch, HatchGradientPattern, HatchPattern as DxfPattern,
    HatchPatternLine as DxfPatternLine, HatchPatternType as DxfPatternType,
    HatchStyleType as DxfStyleType, LineEdge, PolylineEdge, SplineEdge,
};
use acadrust::types::{Color, Vector2, Vector3};
use acadrust::CadDocument;
use cad_db::DbEntity;
use cad_domain::hatch::GradientStop;
use cad_domain::{
    CadResult, EntityId, HatchBoundaryEdge, HatchFill, HatchGeometry, HatchGradient, HatchLoop,
    HatchPatternType, HatchStyle,
};

use super::accumulator::PendingHatchAssoc;
use super::common::{common_for, v3};
use super::entity::{EntityContext, ExportAccumulator};
use super::report::{ExportDiagnostic, ExportOutcome, ExportReport, MappingOutcome};
include!("emit_hatch.rs");
include!("dxf_gradient.rs");
