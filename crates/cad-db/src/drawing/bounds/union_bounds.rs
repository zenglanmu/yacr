#![allow(unused_imports, unused_macros)]
use super::*;

/// The smallest box containing both inputs, or the non-empty one when the other
/// is empty.
///
/// Both inputs come from [`BoundsAccumulator::finish`], i.e. their coordinates
/// are finite and `min <= max` on every axis, so folding all four corners back
/// through the accumulator is the exact union (and keeps the non-finite filter
/// in one place).
pub(crate) fn union_bounds(
    left: Option<(Point3, Point3)>,
    right: Option<(Point3, Point3)>,
) -> Option<(Point3, Point3)> {
    match (left, right) {
        (Some((left_min, left_max)), Some((right_min, right_max))) => {
            let mut acc = BoundsAccumulator::new();
            acc.add_point(left_min);
            acc.add_point(left_max);
            acc.add_point(right_min);
            acc.add_point(right_max);
            acc.finish()
        }
        (Some(bounds), None) | (None, Some(bounds)) => Some(bounds),
        (None, None) => None,
    }
}
