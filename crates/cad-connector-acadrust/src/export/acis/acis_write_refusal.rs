#![allow(unused_imports, unused_macros)]
use super::*;

/// Why a B-rep is not written as ACIS.
///
/// Each variant maps to one stable [`AcisWriteRefusal::code`], which the export
/// report records verbatim; the message names the geometry that caused it.
/// These refusals are format-independent: the same B-rep is refused, with the
/// same code, in a DXF and in a DWG export.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum AcisWriteRefusal {
    /// A face is supported by something other than a plane.
    CurvedFace { face_id: u32 },
    /// A planar face has a boundary segment that is not a straight line.
    NonLineCurve { face_id: u32 },
    /// The body has no shell, or a shell without faces.
    NoShell,
    /// The body has more than one shell (a void needs an inner shell).
    MultipleShells { n: usize },
    /// The placement is not a similarity (shear / non-uniform scale), or is
    /// otherwise unusable.
    Placement,
    /// Anything else the writer will not emit (degenerate or non-manifold
    /// topology, non-finite geometry, ...).
    Invalid(String),
}
impl AcisWriteRefusal {
    /// Stable machine code recorded in the export report.
    pub(crate) fn code(&self) -> &'static str {
        match self {
            AcisWriteRefusal::CurvedFace { .. } => "acis.curved_face_not_written",
            AcisWriteRefusal::NonLineCurve { .. } => "acis.non_line_curve_not_written",
            AcisWriteRefusal::NoShell => "acis.no_shell_not_written",
            AcisWriteRefusal::MultipleShells { .. } => "acis.multi_shell_not_written",
            AcisWriteRefusal::Placement => "acis.placement_not_written",
            AcisWriteRefusal::Invalid(_) => "acis.invalid_topology_not_written",
        }
    }

    /// Human detail for the report, naming the offending face/edge.
    pub(crate) fn message(&self) -> String {
        match self {
            AcisWriteRefusal::CurvedFace { face_id } => format!(
                "face {face_id} is not supported by a plane; this writer emits ACIS for \
                 planar-faced solids only (acis.planar_only)"
            ),
            AcisWriteRefusal::NonLineCurve { face_id } => format!(
                "face {face_id} has a boundary loop segment that is not a straight line; this \
                 writer emits ACIS for line-bounded planar faces only (acis.planar_only)"
            ),
            AcisWriteRefusal::NoShell => {
                "the body has no shell of faces to write as a solid".to_string()
            }
            AcisWriteRefusal::MultipleShells { n } => format!(
                "the body has {n} shells (a void or a multi-lump body); this writer emits one \
                 closed shell per 3DSOLID (acis.single_shell_only)"
            ),
            AcisWriteRefusal::Placement => {
                "the body placement is not a proper similarity (it has shear, a non-uniform \
                 scale or a reflection with a negative determinant) or is not finite; baking it \
                 into the SAT points and surface frames would invert the shell or skew it"
                    .to_string()
            }
            AcisWriteRefusal::Invalid(detail) => detail.clone(),
        }
    }
}
