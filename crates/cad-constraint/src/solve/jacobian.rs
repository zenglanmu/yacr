#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn jacobian(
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
pub(crate) fn solve_linear(matrix: &[Vec<f64>], rhs: &[f64]) -> Option<Vec<f64>> {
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
pub(crate) fn matrix_rank(matrix: &[Vec<f64>], columns: usize) -> usize {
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
