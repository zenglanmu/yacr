//! The finite-difference least-squares loop and its residuals.

use crate::Point;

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

const FD_STEP: f64 = 1e-7;
const RANK_TOLERANCE: f64 = 1e-9;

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

fn point(state: &[Point], index: usize) -> Result<Point, SolveError> {
    state
        .get(index)
        .copied()
        .ok_or(SolveError::IndexOutOfRange {
            index,
            points: state.len(),
        })
}

fn direction(state: &[Point], a: usize, b: usize) -> Result<[f64; 2], SolveError> {
    let first = point(state, a)?;
    let second = point(state, b)?;
    let direction = [second[0] - first[0], second[1] - first[1]];
    let length = direction[0].hypot(direction[1]);
    if length <= 1e-12 {
        return Err(SolveError::Degenerate { a, b });
    }
    Ok([direction[0] / length, direction[1] / length])
}

fn radius_value(radii: &[f64], index: usize) -> Result<f64, SolveError> {
    radii
        .get(index)
        .copied()
        .ok_or(SolveError::RadiusIndexOutOfRange {
            index,
            radii: radii.len(),
        })
}

fn residuals(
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
        }
    }
    Ok(rows)
}

fn residual_norm(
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

fn jacobian(
    state: &[Point],
    radii: &[f64],
    constraints: &[Constraint],
    variables: usize,
) -> Result<Vec<Vec<f64>>, SolveError> {
    let base = residuals(state, radii, constraints)?;
    let point_variables = state.len() * 2;
    let mut rows = vec![vec![0.0; variables]; base.len()];
    for variable in 0..variables {
        let mut shifted = state.to_vec();
        let mut shifted_radii = radii.to_vec();
        let step = if variable < point_variables {
            let step = FD_STEP * (1.0 + shifted[variable / 2][variable % 2].abs());
            shifted[variable / 2][variable % 2] += step;
            step
        } else {
            let index = variable - point_variables;
            let step = FD_STEP * (1.0 + shifted_radii[index].abs());
            shifted_radii[index] += step;
            step
        };
        let next = residuals(&shifted, &shifted_radii, constraints)?;
        for row in 0..base.len() {
            rows[row][variable] = (next[row] - base[row]) / step;
        }
    }
    Ok(rows)
}

/// Dense Gaussian elimination with partial pivoting; `None` when singular.
fn solve_linear(matrix: &[Vec<f64>], rhs: &[f64]) -> Option<Vec<f64>> {
    let n = rhs.len();
    let mut a = matrix.to_vec();
    let mut b = rhs.to_vec();
    for column in 0..n {
        let pivot = (column..n).max_by(|left, right| {
            a[*left][column]
                .abs()
                .partial_cmp(&a[*right][column].abs())
                .unwrap_or(std::cmp::Ordering::Equal)
        })?;
        if a[pivot][column].abs() < 1e-14 {
            return None;
        }
        a.swap(column, pivot);
        b.swap(column, pivot);
        let divisor = a[column][column];
        for value in &mut a[column][column..] {
            *value /= divisor;
        }
        b[column] /= divisor;
        for row in 0..n {
            if row == column {
                continue;
            }
            let factor = a[row][column];
            if factor == 0.0 {
                continue;
            }
            let pivot_row = a[column][column..].to_vec();
            for (offset, value) in a[row][column..].iter_mut().enumerate() {
                *value -= factor * pivot_row[offset];
            }
            b[row] -= factor * b[column];
        }
    }
    Some(b)
}

fn matrix_rank(matrix: &[Vec<f64>], columns: usize) -> usize {
    let mut a = matrix.to_vec();
    let rows = a.len();
    if rows == 0 || columns == 0 {
        return 0;
    }
    let scale = a
        .iter()
        .flat_map(|row| row.iter())
        .fold(0.0_f64, |value, entry| value.max(entry.abs()))
        .max(1.0);
    let tolerance = RANK_TOLERANCE * scale;
    let mut rank = 0usize;
    for column in 0..columns {
        let pivot = (rank..rows).max_by(|left, right| {
            a[*left][column]
                .abs()
                .partial_cmp(&a[*right][column].abs())
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        let Some(pivot) = pivot else { break };
        if a[pivot][column].abs() <= tolerance {
            continue;
        }
        a.swap(rank, pivot);
        let divisor = a[rank][column];
        for value in &mut a[rank][column..] {
            *value /= divisor;
        }
        let pivot_row = a[rank][column..].to_vec();
        for (row, values) in a.iter_mut().enumerate() {
            if row == rank {
                continue;
            }
            let factor = values[column];
            if factor.abs() <= tolerance {
                continue;
            }
            for (offset, value) in values[column..].iter_mut().enumerate() {
                *value -= factor * pivot_row[offset];
            }
        }
        rank += 1;
        if rank == rows {
            break;
        }
    }
    rank
}
