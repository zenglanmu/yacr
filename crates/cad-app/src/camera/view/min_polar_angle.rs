#![allow(unused_imports, unused_macros)]
use super::*;

/// The closest an upright orbit gets to a pole, in radians of elevation.
pub(crate) const MIN_POLAR_ANGLE: f64 = 1e-3;
/// The largest upright elevation, in radians (`±(π/2 − 1e-3)`).
pub(crate) const MAX_ELEVATION: f64 = std::f64::consts::FRAC_PI_2 - MIN_POLAR_ANGLE;
/// How close to a pole (in radians from vertical) [`OrbitPoleMode::Roll`]
/// starts treating a horizontal drag as a screen roll.
pub(crate) const POLE_ROLL_BAND_RADIANS: f64 = std::f64::consts::PI / 18.0;
