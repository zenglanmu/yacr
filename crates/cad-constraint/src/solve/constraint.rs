#![allow(unused_imports, unused_macros)]
use super::*;

/// One constraint over point indices.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Constraint {
    /// Two points share the same location.
    Coincident { a: usize, b: usize },
    /// The segment `a -> b` is parallel to the X axis.
    Horizontal { a: usize, b: usize },
    /// The segment `a -> b` is parallel to the Y axis.
    Vertical { a: usize, b: usize },
    /// `a1 -> b1` and `a2 -> b2` have parallel directions.
    Parallel {
        a1: usize,
        b1: usize,
        a2: usize,
        b2: usize,
    },
    /// `a1 -> b1` and `a2 -> b2` are perpendicular.
    Perpendicular {
        a1: usize,
        b1: usize,
        a2: usize,
        b2: usize,
    },
    /// Two segments have equal length.
    EqualLength {
        a1: usize,
        b1: usize,
        a2: usize,
        b2: usize,
    },
    /// The distance between two points is the driving value.
    Distance { a: usize, b: usize, value: f64 },
    /// The angle between `a1 -> b1` and `a2 -> b2` is the driving value, in
    /// radians in `(0, pi)` (an angle dimension is never a reflex angle).
    Angle {
        a1: usize,
        b1: usize,
        a2: usize,
        b2: usize,
        value: f64,
    },
    /// A circle/arc radius variable is the driving value.
    Radius { radius: usize, value: f64 },
    /// A circle/arc diameter variable is the driving value (`2 * radius`).
    Diameter { radius: usize, value: f64 },
    /// The signed horizontal (`axis = 0`) or vertical (`axis = 1`) separation of
    /// two points is the driving value. The application chooses the sign from
    /// the current geometry, so the persisted dimension stays positive.
    AxisDistance {
        a: usize,
        b: usize,
        axis: usize,
        value: f64,
    },
    /// One point's X (`axis = 0`) or Y (`axis = 1`) coordinate is the driving
    /// value relative to the world origin.
    Coordinate {
        point: usize,
        axis: usize,
        value: f64,
    },
    /// The segment `a -> b` is tangent to the circle/arc whose center is point
    /// `center` and whose radius is the radius variable `radius`.
    ///
    /// The signed distance of the center from the infinite line `a -> b` is
    /// `cross(b - a, center - a) / |b - a|` (positive on the left of
    /// `a -> b`). `side` is `Some(+1)` or `Some(-1)` and picks which of the two
    /// symmetric tangent placements the residual asks for:
    /// `signed_distance - side * radius`. `None` is the legacy form: the side
    /// is derived from the current geometry (`signed_distance < 0` → `-1`,
    /// otherwise `+1`) so the center stays on the side it currently occupies.
    Tangent {
        a: usize,
        b: usize,
        center: usize,
        radius: usize,
        side: Option<f64>,
    },
    /// The segment `a -> b` is tangent to the fixed ellipse with center
    /// `center` (model XY), unit major direction `e1`, unit minor direction
    /// `e2`, semi-major `major` and semi-minor `minor`.
    ///
    /// The ellipse is an entity constant, not a solver variable: only the line
    /// endpoints move. With `u = (b - a) / |b - a|` and the unit left normal
    /// `n = (-u.y, u.x)`, the signed distance of the center from the line is
    /// `dot(n, center - a)` (positive on the left of `a -> b`, the same
    /// convention as `Constraint::Tangent`). The support half-width of the
    /// ellipse along `n` is
    /// `h = sqrt((major * dot(n, e1))^2 + (minor * dot(n, e2))^2)`, always
    /// positive. The single residual is `signed - side * h`: `Some(+1)` or
    /// `Some(-1)` picks the tangent placement, and `None` derives the side from
    /// the current geometry (`signed < 0` -> `-1`, otherwise `+1`). A
    /// zero-length line is `SolveError::Degenerate`; non-finite/non-positive
    /// semi-axes or a non-finite frame are `SolveError::InvalidEllipse`; a
    /// side other than `+1`/`-1` is `SolveError::InvalidTangentSide`. The
    /// tangency point along the line is not constrained.
    TangentEllipse {
        a: usize,
        b: usize,
        center: [f64; 2],
        e1: [f64; 2],
        e2: [f64; 2],
        major: f64,
        minor: f64,
        side: Option<f64>,
    },
    /// The POINT `point` is the midpoint of the segment `a -> b`.
    ///
    /// The two residuals are `point - (a + b) / 2` in X and Y, so no side or
    /// direction is stored: the point stays between the two endpoints.
    Midpoint { point: usize, a: usize, b: usize },
    /// The POINT `point` is the mid-sweep point of the ARC whose center is
    /// point `center`, whose radius variable is `radius` and whose unit
    /// direction from the center to the mid-sweep point is the constant `e`
    /// in the solver plane.
    ///
    /// The application computes `e = (cos(start + sweep / 2), sin(start +
    /// sweep / 2))` from the ARC entity's stored angles (model XY, the same
    /// convention as the arc tessellation) when it builds the constraint; the
    /// arc sweep itself is not a solver variable. The two residuals are
    /// `p.x - (center.x + radius * e[0])` and
    /// `p.y - (center.y + radius * e[1])`, so the point lands on the arc's
    /// mid-sweep point. Center and radius are solver variables: a free arc may
    /// move and resize. A non-finite direction is
    /// `SolveError::InvalidMidpointArc`.
    MidpointArc {
        point: usize,
        center: usize,
        radius: usize,
        e: [f64; 2],
    },
    /// Points `p1` and `p2` are mirror images about the infinite line `a -> b`.
    ///
    /// With `u = (b - a) / |b - a|` (the same unit direction the other
    /// direction constraints use) and `m = (p1 + p2) / 2`, the two residuals
    /// are the signed distance of the midpoint from the line
    /// `cross(u, m - a)` (positive on the left of `a -> b`) and the component
    /// of `p2 - p1` along the line `dot(u, p2 - p1)`. Both zero mean the
    /// midpoint lies on the axis and the pair is perpendicular to it — the
    /// definition of a reflection. A zero-length axis is `SolveError::Degenerate`.
    SymmetricAboutLine {
        p1: usize,
        p2: usize,
        a: usize,
        b: usize,
    },
    /// Two CIRCLE/ARC entities are mirror images about the infinite line
    /// `a -> b`, including their centers and radii.
    ///
    /// `c1`/`c2` are the center point variables and `r1`/`r2` the radius
    /// variables. With `u = (b - a) / |b - a|` and
    /// `m = (c1 + c2) / 2`, the three residuals are the signed distance of the
    /// midpoint from the line `cross(u, m - a)`, the component of `c2 - c1`
    /// along the line `dot(u, c2 - c1)` (both zero mean the centers are
    /// reflections of each other) and `r1 - r2` (equal radii). A zero-length
    /// axis is `SolveError::Degenerate`.
    SymmetricRadials {
        c1: usize,
        c2: usize,
        r1: usize,
        r2: usize,
        a: usize,
        b: usize,
    },
    /// One point is pinned to the target `(x, y)`.
    ///
    /// The two residuals are `p.x - x` and `p.y - y`. A `FIX` relation is
    /// rebuilt as one `FixedPoint` per LINE endpoint, one for a POINT entity,
    /// and one for a CIRCLE/ARC center plus the existing `Radius` primitive
    /// for the radius.
    FixedPoint { point: usize, x: f64, y: f64 },
    /// The point `point` lies on the infinite line through `a` and `b`.
    ///
    /// With `u = (b - a) / |b - a|` (the same unit direction the other
    /// direction constraints use), the single residual is
    /// `cross(u, p - a)` — the signed distance of the point from the line,
    /// positive on the left of `a -> b`. A zero-length line is
    /// `SolveError::Degenerate`.
    PointOnLine { point: usize, a: usize, b: usize },
    /// The point `point` lies on the circle whose center is point `center`
    /// and whose radius variable is `radius`.
    ///
    /// The single residual is `|p - c| - r`. `r` is a solver variable, so the
    /// projection may move the point, the center and/or the radius; the
    /// radius value is not validated here (a non-positive radius still
    /// produces `|p - c| - r`, and the caller refuses an invalid final
    /// radius when writing back).
    PointOnCircle {
        point: usize,
        center: usize,
        radius: usize,
    },
    /// The point `point` lies on the ARC segment whose center is point
    /// `center`, whose radius variable is `radius`, and whose constant sweep
    /// runs from `start` by `sweep` radians (signed; the same model-XY
    /// angle convention as the arc tessellation, `start`/`sweep` are not
    /// solver variables).
    ///
    /// The two residuals are `p - q` in X and Y, where `q` is the point of
    /// the arc segment nearest to `p`. Let `v = p - c`, `dist = |v|`,
    /// `phi = atan2(v.y, v.x)` and `wrap(x)` reduce an angle to `[0, 2*pi)`:
    ///
    /// * `dist <= 1e-12` (the point coincides with the center): the direction
    ///   is undefined, so `q = c + r * dir(start + sweep / 2)` (the arc's
    ///   mid-sweep direction).
    /// * Otherwise the angle is inside the sweep when, for `sweep >= 0`,
    ///   `wrap(phi - start) <= sweep` (a full turn `sweep = 2*pi` contains
    ///   every angle), or, for `sweep < 0`, `wrap(start - phi) <= |sweep|`.
    ///   Both endpoints are included (`delta == sweep` / `delta == |sweep|`).
    ///   Inside: `q = c + r * (v / dist)` (radial projection; the residual is
    ///   the radial vector `(dist - r) * (v / dist)`, so its component along
    ///   the tangent is zero). Outside: with `E0 = c + r * dir(start)` and
    ///   `E1 = c + r * dir(start + sweep)`, `q` is whichever endpoint is
    ///   nearer to `p` (ties keep `E0`).
    ///
    /// `center` and `radius` are solver variables, so a free arc may move
    /// and resize; the arc's `start`/`sweep` are preserved by the write-back.
    /// A zero radius makes the arc degenerate to its center: every branch
    /// then yields `q = c` and the residual is `p - c` (no special case is
    /// needed). A non-finite `start`/`sweep`, or a non-finite radius value,
    /// is `SolveError::InvalidArc`. A non-positive radius is not validated
    /// here (the application refuses an invalid final radius on write-back).
    PointOnArc {
        point: usize,
        center: usize,
        radius: usize,
        start: f64,
        sweep: f64,
    },
    /// The point `point` lies on the fixed ellipse with center `center`, unit
    /// major direction `e1`, unit minor direction `e2`, semi-major `a` and
    /// semi-minor `b`.
    ///
    /// The ellipse is an entity constant, not a solver variable: only the
    /// POINT's XY coordinates move. With `d = p - center`, the single residual
    /// is `(dot(d, e1) / a)^2 + (dot(d, e2) / b)^2 - 1`; it is zero on the
    /// supporting ellipse. `a`/`b` must be finite and greater than `1e-9` and
    /// `e1`/`e2` finite, otherwise the solve fails with
    /// `SolveError::InvalidEllipse` (the application refuses a degenerate or
    /// non-XY-parallel ellipse before building the constraint).
    PointOnEllipse {
        point: usize,
        center: [f64; 2],
        e1: [f64; 2],
        e2: [f64; 2],
        a: f64,
        b: f64,
    },
    /// The point `point` lies on the ELLIPSE ARC segment of the fixed ellipse
    /// (`center`, unit `e1`/`e2`, semi-axes `major`/`minor`), where
    /// `E(theta) = center + major*cos(theta)*e1 + minor*sin(theta)*e2` covers
    /// the closed interval between `start` and `start + sweep` (the sign of
    /// `sweep` only orders the endpoints; `|sweep| >= 2*pi` is the whole
    /// ellipse). The ellipse and its sweep are constants; only the POINT XY
    /// moves.
    ///
    /// The two residuals are `p - q`, `q = E(theta*)` nearest to `p`. With
    /// `px = dot(p - center, e1)`, `py = dot(p - center, e2)`, the stationary
    /// equation is `f(theta) = (major^2 - minor^2)*sin(theta)*cos(theta) -
    /// major*px*sin(theta) + minor*py*cos(theta) = 0` (`f = -g'/2`). The
    /// solver scans 32 equal subintervals, bisects 40 times on sign changes,
    /// treats a sampled `|f| <= 1e-9` as a root, and picks the nearest of the
    /// roots and endpoints `E(lo)`/`E(hi)` (ties keep the earlier candidate:
    /// roots in angle order, then `lo`, then `hi`). A tiny/zero sweep reduces
    /// to its endpoint(s); `major == minor` uses the `PointOnArc` circle rule.
    /// Non-finite frame/angle/semi-axis or a non-positive semi-axis is
    /// `SolveError::InvalidEllipse`.
    PointOnEllipseArc {
        point: usize,
        center: [f64; 2],
        e1: [f64; 2],
        e2: [f64; 2],
        major: f64,
        minor: f64,
        start: f64,
        sweep: f64,
    },
}
/// Solver limits. The defaults are small on purpose: a sketch edit must not
/// become an unbounded background job.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SolveOptions {
    pub tolerance: f64,
    pub max_iterations: usize,
}
impl Default for SolveOptions {
    fn default() -> Self {
        Self {
            tolerance: 1e-9,
            max_iterations: 60,
        }
    }
}
/// Why a solve could not even be attempted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SolveError {
    /// A constraint names a point outside the supplied vector.
    IndexOutOfRange { index: usize, points: usize },
    /// A direction constraint was given a zero-length segment.
    Degenerate { a: usize, b: usize },
    /// A driving distance is negative or non-finite.
    InvalidDistance,
    /// A driving angle is outside `(0, pi)` or non-finite.
    InvalidAngle,
    /// A radius/diameter variable index is outside the supplied vector.
    RadiusIndexOutOfRange { index: usize, radii: usize },
    /// A driving radius/diameter is non-positive or non-finite.
    InvalidRadius,
    /// An axis is not 0/1, or a driving coordinate is non-finite.
    InvalidCoordinate,
    /// A tangent constraint's side is neither `+1` nor `-1`.
    InvalidTangentSide,
    /// A point-on-ellipse (arc) constraint has a non-positive/non-finite
    /// semi-axis, a non-finite axis direction or a non-finite start/sweep.
    InvalidEllipse,
    /// A midpoint-on-arc constraint has a non-finite direction.
    InvalidMidpointArc,
    /// A point-on-arc constraint has a non-finite start, sweep or radius.
    InvalidArc,
}
/// The solver verdict.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SolveStatus {
    Solved,
    UnderConstrained,
    Conflict,
    NotConverged,
}
/// One solved (or attempted) configuration.
#[derive(Debug, Clone, PartialEq)]
pub struct Solution {
    pub points: Vec<Point>,
    /// Final radius values, one per supplied radius variable.
    pub radii: Vec<f64>,
    /// Root-mean-square residual of the final configuration.
    pub residual: f64,
    pub iterations: usize,
    /// Rank of the final Jacobian (finite differences).
    pub rank: usize,
    /// Number of scalar variables (two per point).
    pub variables: usize,
    pub status: SolveStatus,
}
impl Solution {
    /// Remaining degrees of freedom (`variables - rank`), zero for a fully
    /// constrained sketch.
    pub fn degrees_of_freedom(&self) -> usize {
        self.variables.saturating_sub(self.rank)
    }
}
pub(crate) const FD_STEP: f64 = 1e-7;
pub(crate) const RANK_TOLERANCE: f64 = 1e-9;
/// Project `points` onto `constraints` from the supplied starting geometry.
///
/// A point-only sketch has no radius variables; use [`solve_with_radii`] when a
/// circle/arc radius is part of the model.
pub fn solve(
    points: &[Point],
    constraints: &[Constraint],
    options: SolveOptions,
) -> Result<Solution, SolveError> {
    solve_with_radii(points, &[], constraints, options)
}
/// Project points **and** radius variables onto `constraints`.
pub fn solve_with_radii(
    points: &[Point],
    radii: &[f64],
    constraints: &[Constraint],
    options: SolveOptions,
) -> Result<Solution, SolveError> {
    let variables = points.len() * 2 + radii.len();
    let mut state = points.to_vec();
    let mut state_radii = radii.to_vec();
    let mut lambda = 1e-9_f64;
    let mut iterations = 0usize;
    let mut residual = residual_norm(&state, &state_radii, constraints)?;

    while iterations < options.max_iterations && residual > options.tolerance {
        let jacobian = jacobian(&state, &state_radii, constraints, variables)?;
        let residual_vector = residuals(&state, &state_radii, constraints)?;
        let m = residual_vector.len();
        if m == 0 {
            break;
        }
        // Normal equations (J^T J + lambda I) dx = -J^T r.
        let mut normal = vec![vec![0.0; variables]; variables];
        let mut rhs = vec![0.0; variables];
        for row in 0..m {
            for i in 0..variables {
                if jacobian[row][i] == 0.0 {
                    continue;
                }
                rhs[i] -= jacobian[row][i] * residual_vector[row];
                for j in 0..variables {
                    normal[i][j] += jacobian[row][i] * jacobian[row][j];
                }
            }
        }
        for (i, row) in normal.iter_mut().enumerate() {
            row[i] += lambda;
        }
        let Some(delta) = solve_linear(&normal, &rhs) else {
            lambda *= 100.0;
            if lambda > 1e12 {
                break;
            }
            continue;
        };
        let mut candidate = state.clone();
        let mut candidate_radii = state_radii.clone();
        for (index, value) in delta.iter().enumerate() {
            if index < state.len() * 2 {
                candidate[index / 2][index % 2] += value;
            } else {
                candidate_radii[index - state.len() * 2] += value;
            }
        }
        let next = residual_norm(&candidate, &candidate_radii, constraints)?;
        if next < residual {
            state = candidate;
            state_radii = candidate_radii;
            residual = next;
            lambda = (lambda * 0.25).max(1e-12);
        } else {
            lambda *= 10.0;
            if lambda > 1e12 {
                break;
            }
        }
        iterations += 1;
    }

    let jacobian = jacobian(&state, &state_radii, constraints, variables)?;
    let rank = matrix_rank(&jacobian, variables);
    let status = if residual > options.tolerance {
        if iterations >= options.max_iterations {
            SolveStatus::NotConverged
        } else {
            SolveStatus::Conflict
        }
    } else if rank < variables {
        SolveStatus::UnderConstrained
    } else {
        SolveStatus::Solved
    };
    Ok(Solution {
        points: state,
        radii: state_radii,
        residual,
        iterations,
        rank,
        variables,
        status,
    })
}
pub(crate) fn point(state: &[Point], index: usize) -> Result<Point, SolveError> {
    state
        .get(index)
        .copied()
        .ok_or(SolveError::IndexOutOfRange {
            index,
            points: state.len(),
        })
}
pub(crate) fn direction(state: &[Point], a: usize, b: usize) -> Result<[f64; 2], SolveError> {
    let first = point(state, a)?;
    let second = point(state, b)?;
    let direction = [second[0] - first[0], second[1] - first[1]];
    let length = direction[0].hypot(direction[1]);
    if length <= 1e-12 {
        return Err(SolveError::Degenerate { a, b });
    }
    Ok([direction[0] / length, direction[1] / length])
}
pub(crate) fn radius_value(radii: &[f64], index: usize) -> Result<f64, SolveError> {
    radii
        .get(index)
        .copied()
        .ok_or(SolveError::RadiusIndexOutOfRange {
            index,
            radii: radii.len(),
        })
}
pub(crate) fn residuals(
    state: &[Point],
    radii: &[f64],
    constraints: &[Constraint],
) -> Result<Vec<f64>, SolveError> {
    let mut rows = Vec::new();
    for constraint in constraints {
        match *constraint {
            Constraint::Coincident { a, b } => {
                let first = point(state, a)?;
                let second = point(state, b)?;
                rows.push(first[0] - second[0]);
                rows.push(first[1] - second[1]);
            }
            Constraint::Horizontal { a, b } => {
                let first = point(state, a)?;
                let second = point(state, b)?;
                rows.push(first[1] - second[1]);
            }
            Constraint::Vertical { a, b } => {
                let first = point(state, a)?;
                let second = point(state, b)?;
                rows.push(first[0] - second[0]);
            }
            Constraint::Parallel { a1, b1, a2, b2 } => {
                let first = direction(state, a1, b1)?;
                let second = direction(state, a2, b2)?;
                // Cross product of unit directions: bounded, scale-free.
                rows.push(first[0] * second[1] - first[1] * second[0]);
            }
            Constraint::Perpendicular { a1, b1, a2, b2 } => {
                let first = direction(state, a1, b1)?;
                let second = direction(state, a2, b2)?;
                rows.push(first[0] * second[0] + first[1] * second[1]);
            }
            Constraint::EqualLength { a1, b1, a2, b2 } => {
                let first = point(state, a1)?;
                let second = point(state, b1)?;
                let third = point(state, a2)?;
                let fourth = point(state, b2)?;
                let left = (second[0] - first[0]).hypot(second[1] - first[1]);
                let right = (fourth[0] - third[0]).hypot(fourth[1] - third[1]);
                rows.push(left - right);
            }
            Constraint::Distance { a, b, value } => {
                if !value.is_finite() || value < 0.0 {
                    return Err(SolveError::InvalidDistance);
                }
                let first = point(state, a)?;
                let second = point(state, b)?;
                rows.push((second[0] - first[0]).hypot(second[1] - first[1]) - value);
            }
            Constraint::AxisDistance { a, b, axis, value } => {
                if axis > 1 || !value.is_finite() {
                    return Err(SolveError::InvalidCoordinate);
                }
                let first = point(state, a)?;
                let second = point(state, b)?;
                rows.push(second[axis] - first[axis] - value);
            }
            Constraint::Coordinate { point, axis, value } => {
                if axis > 1 || !value.is_finite() {
                    return Err(SolveError::InvalidCoordinate);
                }
                rows.push(
                    state.get(point).ok_or(SolveError::IndexOutOfRange {
                        index: point,
                        points: state.len(),
                    })?[axis]
                        - value,
                );
            }
            Constraint::Radius { radius, value } => {
                if !value.is_finite() || value <= 0.0 {
                    return Err(SolveError::InvalidRadius);
                }
                rows.push(radius_value(radii, radius)? - value);
            }
            Constraint::Diameter { radius, value } => {
                if !value.is_finite() || value <= 0.0 {
                    return Err(SolveError::InvalidRadius);
                }
                rows.push(2.0 * radius_value(radii, radius)? - value);
            }
            Constraint::Angle {
                a1,
                b1,
                a2,
                b2,
                value,
            } => {
                if !value.is_finite() || value <= 0.0 || value >= std::f64::consts::PI {
                    return Err(SolveError::InvalidAngle);
                }
                let first = direction(state, a1, b1)?;
                let second = direction(state, a2, b2)?;
                let angle = (first[0] * second[1] - first[1] * second[0])
                    .atan2(first[0] * second[0] + first[1] * second[1]);
                // Wrap to the short arc so a target just under pi converges from
                // either side instead of spinning the segment.
                let mut difference = angle - value;
                while difference > std::f64::consts::PI {
                    difference -= std::f64::consts::TAU;
                }
                while difference < -std::f64::consts::PI {
                    difference += std::f64::consts::TAU;
                }
                rows.push(difference);
            }
            Constraint::Tangent {
                a,
                b,
                center,
                radius,
                side,
            } => {
                let normal = direction(state, a, b)?;
                let origin = point(state, a)?;
                let hub = point(state, center)?;
                let signed = normal[0] * (hub[1] - origin[1]) - normal[1] * (hub[0] - origin[0]);
                let side = match side {
                    Some(side) => {
                        if !side.is_finite() || (side != 1.0 && side != -1.0) {
                            return Err(SolveError::InvalidTangentSide);
                        }
                        side
                    }
                    // A legacy row (no stored side) keeps the current side:
                    // the same sign rule the application layer used before the
                    // side was persisted, with `0.0` treated as `+1`.
                    None => {
                        if signed < 0.0 {
                            -1.0
                        } else {
                            1.0
                        }
                    }
                };
                rows.push(signed - side * radius_value(radii, radius)?);
            }
            Constraint::TangentEllipse {
                a,
                b,
                center,
                e1,
                e2,
                major,
                minor,
                side,
            } => {
                let valid = major.is_finite()
                    && major > 1e-9
                    && minor.is_finite()
                    && minor > 1e-9
                    && center.iter().all(|value| value.is_finite())
                    && e1.iter().all(|value| value.is_finite())
                    && e2.iter().all(|value| value.is_finite());
                if !valid {
                    return Err(SolveError::InvalidEllipse);
                }
                let direction = direction(state, a, b)?;
                let origin = point(state, a)?;
                // Unit left normal of `a -> b`; `dot(normal, center - a)` is
                // the same signed distance of the center used by `Tangent`.
                let normal = [-direction[1], direction[0]];
                let signed =
                    normal[0] * (center[0] - origin[0]) + normal[1] * (center[1] - origin[1]);
                let side = match side {
                    Some(side) => {
                        if !side.is_finite() || (side != 1.0 && side != -1.0) {
                            return Err(SolveError::InvalidTangentSide);
                        }
                        side
                    }
                    None => {
                        if signed < 0.0 {
                            -1.0
                        } else {
                            1.0
                        }
                    }
                };
                // Support half-width of the ellipse along the line normal: the
                // distance from the center to either tangent parallel to the
                // line.
                let along_major = normal[0] * e1[0] + normal[1] * e1[1];
                let along_minor = normal[0] * e2[0] + normal[1] * e2[1];
                let half_width = (major * along_major).hypot(minor * along_minor);
                rows.push(signed - side * half_width);
            }
            Constraint::Midpoint { point: hub, a, b } => {
                let first = point(state, a)?;
                let second = point(state, b)?;
                let current = point(state, hub)?;
                rows.push(current[0] - (first[0] + second[0]) * 0.5);
                rows.push(current[1] - (first[1] + second[1]) * 0.5);
            }
            Constraint::MidpointArc {
                point: at,
                center,
                radius,
                e,
            } => {
                if !(e[0].is_finite() && e[1].is_finite()) {
                    return Err(SolveError::InvalidMidpointArc);
                }
                let current = point(state, at)?;
                let hub = point(state, center)?;
                let value = radius_value(radii, radius)?;
                rows.push(current[0] - (hub[0] + value * e[0]));
                rows.push(current[1] - (hub[1] + value * e[1]));
            }
            Constraint::SymmetricAboutLine { p1, p2, a, b } => {
                let normal = direction(state, a, b)?;
                let origin = point(state, a)?;
                let first = point(state, p1)?;
                let second = point(state, p2)?;
                let mid = [(first[0] + second[0]) * 0.5, (first[1] + second[1]) * 0.5];
                rows.push(normal[0] * (mid[1] - origin[1]) - normal[1] * (mid[0] - origin[0]));
                rows.push(normal[0] * (second[0] - first[0]) + normal[1] * (second[1] - first[1]));
            }
            Constraint::SymmetricRadials {
                c1,
                c2,
                r1,
                r2,
                a,
                b,
            } => {
                let normal = direction(state, a, b)?;
                let origin = point(state, a)?;
                let first = point(state, c1)?;
                let second = point(state, c2)?;
                let mid = [(first[0] + second[0]) * 0.5, (first[1] + second[1]) * 0.5];
                rows.push(normal[0] * (mid[1] - origin[1]) - normal[1] * (mid[0] - origin[0]));
                rows.push(normal[0] * (second[0] - first[0]) + normal[1] * (second[1] - first[1]));
                rows.push(radius_value(radii, r1)? - radius_value(radii, r2)?);
            }
            Constraint::FixedPoint { point: at, x, y } => {
                if !x.is_finite() || !y.is_finite() {
                    return Err(SolveError::InvalidCoordinate);
                }
                let current = point(state, at)?;
                rows.push(current[0] - x);
                rows.push(current[1] - y);
            }
            Constraint::PointOnLine { point: at, a, b } => {
                let normal = direction(state, a, b)?;
                let origin = point(state, a)?;
                let current = point(state, at)?;
                rows.push(
                    normal[0] * (current[1] - origin[1]) - normal[1] * (current[0] - origin[0]),
                );
            }
            Constraint::PointOnCircle {
                point: at,
                center,
                radius,
            } => {
                let current = point(state, at)?;
                let hub = point(state, center)?;
                let value = radius_value(radii, radius)?;
                rows.push((current[0] - hub[0]).hypot(current[1] - hub[1]) - value);
            }
            Constraint::PointOnArc {
                point: at,
                center,
                radius,
                start,
                sweep,
            } => {
                if !start.is_finite() || !sweep.is_finite() {
                    return Err(SolveError::InvalidArc);
                }
                let current = point(state, at)?;
                let hub = point(state, center)?;
                let value = radius_value(radii, radius)?;
                if !value.is_finite() {
                    return Err(SolveError::InvalidArc);
                }
                let v = [current[0] - hub[0], current[1] - hub[1]];
                let dist = v[0].hypot(v[1]);
                let tau = std::f64::consts::TAU;
                let wrap = |angle: f64| {
                    let mut delta = angle % tau;
                    if delta < 0.0 {
                        delta += tau;
                    }
                    delta
                };
                let nearest = if dist <= 1e-12 {
                    // The point is at the center, so no radial direction is
                    // defined: fall back to the arc's mid-sweep direction.
                    let mid = start + sweep * 0.5;
                    [hub[0] + value * mid.cos(), hub[1] + value * mid.sin()]
                } else {
                    let phi = v[1].atan2(v[0]);
                    let inside = if sweep >= 0.0 {
                        wrap(phi - start) <= sweep
                    } else {
                        wrap(start - phi) <= -sweep
                    };
                    if inside {
                        [hub[0] + value * v[0] / dist, hub[1] + value * v[1] / dist]
                    } else {
                        let end = start + sweep;
                        let e0 = [hub[0] + value * start.cos(), hub[1] + value * start.sin()];
                        let e1 = [hub[0] + value * end.cos(), hub[1] + value * end.sin()];
                        let d0 = (current[0] - e0[0]).hypot(current[1] - e0[1]);
                        let d1 = (current[0] - e1[0]).hypot(current[1] - e1[1]);
                        if d0 <= d1 {
                            e0
                        } else {
                            e1
                        }
                    }
                };
                rows.push(current[0] - nearest[0]);
                rows.push(current[1] - nearest[1]);
            }
            Constraint::PointOnEllipse {
                point: at,
                center,
                e1,
                e2,
                a,
                b,
            } => {
                let valid = a.is_finite()
                    && a > 1e-9
                    && b.is_finite()
                    && b > 1e-9
                    && e1.iter().all(|value| value.is_finite())
                    && e2.iter().all(|value| value.is_finite());
                if !valid {
                    return Err(SolveError::InvalidEllipse);
                }
                let current = point(state, at)?;
                let d = [current[0] - center[0], current[1] - center[1]];
                let u = (d[0] * e1[0] + d[1] * e1[1]) / a;
                let v = (d[0] * e2[0] + d[1] * e2[1]) / b;
                rows.push(u * u + v * v - 1.0);
            }
            Constraint::PointOnEllipseArc {
                point: at,
                center,
                e1,
                e2,
                major,
                minor,
                start,
                sweep,
            } => {
                let valid = major.is_finite()
                    && major > 1e-9
                    && minor.is_finite()
                    && minor > 1e-9
                    && center.iter().all(|value| value.is_finite())
                    && e1.iter().all(|value| value.is_finite())
                    && e2.iter().all(|value| value.is_finite())
                    && start.is_finite()
                    && sweep.is_finite();
                if !valid {
                    return Err(SolveError::InvalidEllipse);
                }
                let current = point(state, at)?;
                let d = [current[0] - center[0], current[1] - center[1]];
                let px = d[0] * e1[0] + d[1] * e1[1];
                let py = d[0] * e2[0] + d[1] * e2[1];
                let tau = std::f64::consts::TAU;
                let eval = |theta: f64| -> [f64; 2] {
                    let cos = theta.cos();
                    let sin = theta.sin();
                    [
                        center[0] + major * cos * e1[0] + minor * sin * e2[0],
                        center[1] + major * cos * e1[1] + minor * sin * e2[1],
                    ]
                };
                let wrap = |angle: f64| {
                    let mut delta = angle % tau;
                    if delta < 0.0 {
                        delta += tau;
                    }
                    delta
                };
                if (major - minor).abs() <= 1e-12 * major.max(minor) {
                    // A circular ellipse uses the same nearest-point rule as
                    // `PointOnArc`; the angle is measured in the e1/e2 frame.
                    let dist = px.hypot(py);
                    let nearest = if dist <= 1e-12 {
                        eval(start + sweep * 0.5)
                    } else {
                        let phi = py.atan2(px);
                        let inside = if sweep >= 0.0 {
                            wrap(phi - start) <= sweep
                        } else {
                            wrap(start - phi) <= -sweep
                        };
                        if inside {
                            [
                                center[0] + major * d[0] / dist,
                                center[1] + major * d[1] / dist,
                            ]
                        } else {
                            let first = eval(start);
                            let last = eval(start + sweep);
                            let d0 = (current[0] - first[0]).hypot(current[1] - first[1]);
                            let d1 = (current[0] - last[0]).hypot(current[1] - last[1]);
                            if d0 <= d1 {
                                first
                            } else {
                                last
                            }
                        }
                    };
                    rows.push(current[0] - nearest[0]);
                    rows.push(current[1] - nearest[1]);
                } else {
                    // The covered angle set is the closed interval between
                    // `start` and `start + sweep`; a full turn is the whole
                    // period when `|sweep| >= 2*pi`.
                    let (lo, hi) = if sweep.abs() >= tau - 1e-12 {
                        (0.0, tau)
                    } else {
                        let end = start + sweep;
                        (start.min(end), start.max(end))
                    };
                    let stationarity = |theta: f64| -> f64 {
                        let (sin, cos) = theta.sin_cos();
                        (major * major - minor * minor) * sin * cos - major * px * sin
                            + minor * py * cos
                    };
                    let steps = 32usize;
                    let zero = 1e-9;
                    let mut roots: Vec<f64> = Vec::new();
                    let mut previous_theta = lo;
                    let mut previous = stationarity(lo);
                    if previous.abs() <= zero {
                        roots.push(lo);
                    }
                    for step in 1..=steps {
                        let theta = lo + (hi - lo) * (step as f64) / (steps as f64);
                        let value = stationarity(theta);
                        if value.abs() <= zero {
                            roots.push(theta);
                        } else if previous * value < 0.0 {
                            let (mut a, mut b) = (previous_theta, theta);
                            let mut fa = previous;
                            for _ in 0..40 {
                                let mid = 0.5 * (a + b);
                                let fm = stationarity(mid);
                                if fm == 0.0 {
                                    a = mid;
                                    b = mid;
                                    break;
                                }
                                if fa * fm <= 0.0 {
                                    b = mid;
                                } else {
                                    a = mid;
                                    fa = fm;
                                }
                            }
                            roots.push(0.5 * (a + b));
                        }
                        previous_theta = theta;
                        previous = value;
                    }
                    // Candidates are the stationary roots in ascending angle
                    // order followed by the two arc endpoints. Keeping only a
                    // strictly smaller squared distance makes ties
                    // deterministic (earlier candidate wins).
                    let mut best = [0.0; 2];
                    let mut best_sq = f64::INFINITY;
                    for theta in roots.into_iter().chain([lo, hi]) {
                        let candidate = eval(theta);
                        let dx = current[0] - candidate[0];
                        let dy = current[1] - candidate[1];
                        let sq = dx * dx + dy * dy;
                        if sq < best_sq {
                            best = candidate;
                            best_sq = sq;
                        }
                    }
                    rows.push(current[0] - best[0]);
                    rows.push(current[1] - best[1]);
                }
            }
        }
    }
    Ok(rows)
}
pub(crate) fn residual_norm(
    state: &[Point],
    radii: &[f64],
    constraints: &[Constraint],
) -> Result<f64, SolveError> {
    let rows = residuals(state, radii, constraints)?;
    if rows.is_empty() {
        return Ok(0.0);
    }
    let sum: f64 = rows.iter().map(|value| value * value).sum();
    Ok((sum / rows.len() as f64).sqrt())
}
