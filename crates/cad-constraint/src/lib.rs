//! Carrier-neutral 2D sketch constraints and a bounded least-squares solver.
//!
//! This crate is deliberately **pure**: no database, GPU, IO, clock or kernel.
//! It projects a small point vector onto the constraint set with a
//! finite-difference Gauss-Newton/Levenberg-Marquardt loop. The caller owns the
//! mapping from document entities to points and writes the solved geometry back
//! through its own transaction.
//!
//! First slice: straight line segments (two points each) plus a radius variable
//! for circles/arcs (see [`solve_with_radii`]). Supported constraints: coincident,
//! horizontal, vertical, parallel, perpendicular, equal length, driving
//! distance/length, two-line angle, radius/diameter, axis/coordinate drives,
//! line-circle/arc tangency, line-ellipse tangency (the ellipse is a constant
//! support curve), point-on-line/point-on-arc-midpoint midpoint, point-pair
//! and circle/arc (center
//! plus radius) symmetry about a line, point-on-line/point-on-circle/
//! point-on-arc-segment/point-on-ellipse-segment piercing and fixed point
//! placement.
//! Splines and 3D mates are out of scope; the
//! application layer refuses them by name rather than approximating.
//!
//! # Status
//!
//! * `Solved` — residual within tolerance and the Jacobian has full column rank.
//! * `UnderConstrained` — residual within tolerance but rank-deficient (the
//!   remaining degrees of freedom are reported as `variables - rank`).
//! * `Conflict` — the iteration ended above tolerance; the caller must write
//!   nothing. `NotConverged` is returned when the iteration budget is exhausted.
//!
//! There is no claim of global convergence: this is a local projection from the
//! supplied starting geometry.

#[cfg(test)]
mod midpoint_arc_tests;
#[cfg(test)]
mod pierce_arc_tests;
#[cfg(test)]
mod pierce_ellipse_tests;
#[cfg(test)]
mod pierce_ellipse_arc_tests;
mod solve;
#[cfg(test)]
mod symmetric_lines_tests;
#[cfg(test)]
mod symmetric_radials_tests;
#[cfg(test)]
mod tangent_ellipse_tests;
#[cfg(test)]
mod tangent_side_tests;
#[cfg(test)]
mod tests;

pub use solve::{
    solve, solve_with_radii, Constraint, Solution, SolveError, SolveOptions, SolveStatus,
};

/// One 2D point variable.
pub type Point = [f64; 2];
