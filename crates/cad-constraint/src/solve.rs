//! The finite-difference least-squares loop and its residuals.

#![allow(unused_imports, unused_macros)]
use crate::Point;

mod constraint;
mod jacobian;
pub(crate) use constraint::{
    direction, point, radius_value, residual_norm, residuals, FD_STEP, RANK_TOLERANCE,
};
pub use constraint::{
    solve, solve_with_radii, Constraint, Solution, SolveError, SolveOptions, SolveStatus,
};
pub(crate) use jacobian::{jacobian, matrix_rank, solve_linear};
