//! `DIMARC` / `DIMJOGGED` typed payloads, split out of `payload_extra.rs` to
//! keep every code file inside the code-size gate.
//!
//! Both commands accept a selection-based form (payload `None`; the selected
//! ARC / CIRCLE-or-ARC supplies the measured geometry) and the typed coordinate
//! form carried here. Angles are radians in the payload; the session parser
//! converts the typed degrees exactly once.

use cad_domain::Point3;

/// `DIMARC <cx> <cy> <radius> <start_angle_deg> <end_angle_deg>`.
///
/// The five numbers describe the measured circular arc (the same data a picked
/// `ARC` entity carries). The dimension-arc location (DXF group 10) is placed
/// at the arc midpoint by the command, with no leader.
#[derive(Debug, Clone, PartialEq)]
pub struct DimArcCommand {
    pub center: Point3,
    pub radius: f64,
    /// Upstream `arc_start_parameter`, in radians.
    pub start_angle: f64,
    /// Upstream `arc_end_parameter`, in radians.
    pub end_angle: f64,
}

/// `DIMJOGGED` typed arguments.
///
/// * Selection form: `definition`/`chord` are `None`; the selected CIRCLE or
///   ARC supplies them (the true centre and a point on the curve toward the
///   jog point), while `override_center`/`jog_point`/`jog_angle` are typed.
/// * Explicit form: all four points and the angle are supplied, and no
///   selection is consumed.
///
/// `jog_angle` is the upstream DXF group 40 value in radians (the typed degrees
/// are converted by the session parser).
#[derive(Debug, Clone, PartialEq)]
pub struct DimJoggedCommand {
    pub definition: Option<Point3>,
    pub chord: Option<Point3>,
    pub override_center: Point3,
    pub jog_point: Point3,
    pub jog_angle: f64,
}
