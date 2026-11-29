#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn dot_2d(a: [f64; 2], b: [f64; 2]) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}
pub(crate) fn cross_2d(a: [f64; 2], b: [f64; 2]) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}
pub(crate) fn distance_2d(a: [f64; 2], b: [f64; 2]) -> f64 {
    sub_2d(a, b)[0].hypot(sub_2d(a, b)[1])
}
pub(crate) fn unit_2d(v: [f64; 2]) -> Option<[f64; 2]> {
    let length = v[0].hypot(v[1]);
    if !length.is_finite() || length <= 1e-12 {
        None
    } else {
        Some([v[0] / length, v[1] / length])
    }
}
/// Wrap `angle` into `(-π, π]`.
pub(crate) fn angle_delta(a: f64, b: f64) -> f64 {
    let mut delta = (a - b) % std::f64::consts::TAU;
    if delta > std::f64::consts::PI {
        delta -= std::f64::consts::TAU;
    }
    if delta <= -std::f64::consts::PI {
        delta += std::f64::consts::TAU;
    }
    delta
}
