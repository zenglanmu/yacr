//! Quaternion rotation for the orbit gesture.
//!
//! The camera's authoritative state is still the `eye` / `target` / `up` triple
//! (`up` is an exact screen-up once an orbit has run), but a yaw/pitch *increment*
//! is composed as a quaternion and applied to the whole frame. The old path
//! rotated only `eye - target` and then re-derived `up` from the world axes,
//! which is a yaw/pitch parameterisation with the same pole singularity as Euler
//! angles: at an exact top-down view the pitch axis fell back to `+X` and the
//! re-derived `up` flipped from `+Y` to `+Z`, turning the screen 180 degrees on
//! the first upward drag.
//!
//! Composing in the rotation group removes the singular parameterisation: the
//! pitch axis is the current screen right (never `cross(world_z, horizontal)`),
//! and `up` is rotated with the frame instead of being guessed. The pole policy
//! is explicit in [`super::OrbitPoleMode`]; this module only does the rotation
//! algebra.

use super::*;

/// A unit quaternion mapping camera-local coordinates to world coordinates.
///
/// Local axes follow [`ViewBasis`]: `+X` is screen right, `+Y` screen up and
/// `-Z` the view direction, so `right × up = -forward`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Quat {
    pub(super) w: f64,
    pub(super) x: f64,
    pub(super) y: f64,
    pub(super) z: f64,
}

impl Quat {
    /// The identity rotation.
    pub(super) const IDENTITY: Self = Self {
        w: 1.0,
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };

    /// A rotation of `angle` radians about `axis` (normalised here).
    ///
    /// A degenerate axis yields the identity rather than a NaN quaternion; the
    /// caller always passes a real basis axis, so this is only a defensive rule.
    pub(super) fn from_axis_angle(axis: Point3, angle: f64) -> Self {
        let Some(axis) = normalize3(axis) else {
            return Self::IDENTITY;
        };
        let (sin, cos) = (angle * 0.5).sin_cos();
        Self {
            w: cos,
            x: axis.x * sin,
            y: axis.y * sin,
            z: axis.z * sin,
        }
    }

    /// Hamilton product: `(self * rhs).rotate(v) == self.rotate(rhs.rotate(v))`.
    pub(super) fn mul(self, rhs: Self) -> Self {
        Self {
            w: self.w * rhs.w - self.x * rhs.x - self.y * rhs.y - self.z * rhs.z,
            x: self.w * rhs.x + self.x * rhs.w + self.y * rhs.z - self.z * rhs.y,
            y: self.w * rhs.y - self.x * rhs.z + self.y * rhs.w + self.z * rhs.x,
            z: self.w * rhs.z + self.x * rhs.y - self.y * rhs.x + self.z * rhs.w,
        }
    }

    /// Rotate one world-space vector by this quaternion.
    pub(super) fn rotate(self, v: Point3) -> Point3 {
        let u = Point3 {
            x: self.x,
            y: self.y,
            z: self.z,
        };
        let t = scale3(cross(u, v), 2.0);
        add(add(v, scale3(t, self.w)), cross(u, t))
    }

    /// The rotation that maps camera-local axes onto `basis`.
    pub(super) fn from_basis(basis: ViewBasis) -> Self {
        // Columns are the world images of local +X, +Y and +Z (-forward).
        let (m00, m01, m02) = (basis.right.x, basis.up.x, -basis.forward.x);
        let (m10, m11, m12) = (basis.right.y, basis.up.y, -basis.forward.y);
        let (m20, m21, m22) = (basis.right.z, basis.up.z, -basis.forward.z);
        let trace = m00 + m11 + m22;
        let quat = if trace > 0.0 {
            let s = (trace + 1.0).sqrt() * 2.0;
            Self {
                w: 0.25 * s,
                x: (m21 - m12) / s,
                y: (m02 - m20) / s,
                z: (m10 - m01) / s,
            }
        } else if m00 > m11 && m00 > m22 {
            let s = (1.0 + m00 - m11 - m22).sqrt() * 2.0;
            Self {
                w: (m21 - m12) / s,
                x: 0.25 * s,
                y: (m01 + m10) / s,
                z: (m02 + m20) / s,
            }
        } else if m11 > m22 {
            let s = (1.0 + m11 - m00 - m22).sqrt() * 2.0;
            Self {
                w: (m02 - m20) / s,
                x: (m01 + m10) / s,
                y: 0.25 * s,
                z: (m12 + m21) / s,
            }
        } else {
            let s = (1.0 + m22 - m00 - m11).sqrt() * 2.0;
            Self {
                w: (m10 - m01) / s,
                x: (m02 + m20) / s,
                y: (m12 + m21) / s,
                z: 0.25 * s,
            }
        };
        quat.normalized()
    }

    /// Renormalise against accumulated floating-point drift.
    pub(super) fn normalized(self) -> Self {
        let length = (self.w * self.w + self.x * self.x + self.y * self.y + self.z * self.z).sqrt();
        if !length.is_finite() || length < 1e-12 {
            return Self::IDENTITY;
        }
        Self {
            w: self.w / length,
            x: self.x / length,
            y: self.y / length,
            z: self.z / length,
        }
    }

    /// The world view direction (`local -Z`).
    pub(super) fn forward(self) -> Point3 {
        self.rotate(Point3 {
            x: 0.0,
            y: 0.0,
            z: -1.0,
        })
    }

    /// The world screen-up direction (`local +Y`).
    pub(super) fn up(self) -> Point3 {
        self.rotate(Point3 {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        })
    }

    /// The world screen-right direction (`local +X`).
    pub(super) fn right(self) -> Point3 {
        self.rotate(Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        })
    }
}
