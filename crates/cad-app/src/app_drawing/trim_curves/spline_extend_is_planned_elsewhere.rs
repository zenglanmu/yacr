#![allow(unused_imports, unused_macros)]
use super::*;

/// A SPLINE EXTEND is planned by `super::super::extend_spline` (tangent continuation), never
/// by the shared parameter-window planner below; reaching one of its match arms is a
/// caller bug, and this is its stated reason.
pub(crate) const SPLINE_EXTEND_IS_PLANNED_ELSEWHERE: &str =
    "EXTEND of a SPLINE target is planned by \
     extend_spline (end-tangent continuation), not by the shared parameter-window planner";
pub(crate) const TAU: f64 = std::f64::consts::TAU;
/// The world tolerance the cut predicates use (the computation predicate
/// tolerance, widened to the topology join tolerance).
pub(crate) fn cut_tolerance() -> f64 {
    let policy = TolerancePolicy::default();
    policy
        .computation_world
        .max(1e-12)
        .max(policy.topology_world)
}
/// What a resolved TRIM will do to the target.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum TrimPlan {
    /// The target is fully inside a closed boundary (or would be reduced to
    /// nothing): delete it.
    Delete,
    /// Replace the target's geometry with this value. The entity keeps its id,
    /// layer, space and display state.
    Replace(Box<SemanticGeometry>),
}
/// A resolved TRIM plus the honesty notes the command turns into diagnostics.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct TrimResolution {
    pub plan: TrimPlan,
    /// One entry per boundary pair whose cut point came from the engine's
    /// **sampled** fallback instead of an analytic solution. Empty when every
    /// cut was analytic; never silently dropped by the caller.
    pub notes: Vec<String>,
}
/// Why a TRIM plan could not be resolved.
///
/// The distinction is kept (rather than a bare `String`) because one refusal is a
/// **capability gap**, not bad input: closed-SPLINE containment. Reporting that as
/// `InvalidInput` would blame the user for a subset the command does not implement.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum PlanRefusal {
    /// Bad or ambiguous input (degenerate target, no intersection, a pick whose
    /// projection falls outside the target's span).
    Invalid(String),
    /// A combination this command does not implement (closed-SPLINE containment).
    Unsupported(String),
}
impl PlanRefusal {
    pub(crate) fn into_cad_error(self) -> CadError {
        match self {
            Self::Invalid(reason) => CadError::InvalidInput(reason),
            Self::Unsupported(reason) => CadError::Unsupported(reason),
        }
    }
}
impl From<String> for PlanRefusal {
    fn from(reason: String) -> Self {
        Self::Invalid(reason)
    }
}
impl From<&str> for PlanRefusal {
    fn from(reason: &str) -> Self {
        Self::Invalid(reason.to_string())
    }
}
/// A resolved EXTEND plus the same honesty notes.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ExtendResolution {
    pub geometry: SemanticGeometry,
    pub notes: Vec<String>,
}
/// The target curve's own parameter space.
#[derive(Debug, Clone)]
pub(crate) enum TargetCurve {
    /// `u ∈ [0, 1]` from `start` to `end`.
    Line { start: Point3, end: Point3 },
    /// `u ∈ [0, 1]` from `start` to `start + sweep` on the circle
    /// `(center, normal, radius)`. A full circle is `sweep == ±TAU`.
    Arc {
        center: Point3,
        normal: Point3,
        radius: f64,
        start: f64,
        sweep: f64,
    },
    /// `u ∈ [0, 1]` from `start` to `start + sweep` on the ellipse
    /// `(center, normal, major_axis, ratio)`: the point at angle `θ` is
    /// `center + cos θ·major_axis + sin θ·minor`, with the domain's own minor
    /// vector `cross(normal_unit, major_unit)·|major_axis|·|ratio|`. A full
    /// ellipse is `sweep == ±TAU`.
    ///
    /// TRIM/EXTEND build this variant (see [`Self::new_trim_extend`]); the other
    /// [`TargetCurve`] users keep their own kind list, so adding it here cannot
    /// silently widen BREAK/DIVIDE/LENGTHEN/TREX/EXTRIM.
    Ellipse {
        center: Point3,
        normal: Point3,
        major_axis: Point3,
        ratio: f64,
        start: f64,
        sweep: f64,
    },
    /// `u ∈ [0, 1]` across the raw knot domain, from `knots[degree]` to
    /// `knots[n]`. TRIM builds this variant; EXTEND resolves a SPLINE target with
    /// its own continuation rule (`super::super::extend_spline`) and never plans one
    /// through [`plan_extend`], because "extend" is a tangent ray rather than a
    /// window of this parameterisation.
    Spline(Box<SplineTarget>),
}
