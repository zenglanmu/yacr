//! User-coordinate-system (UCS) geometry on top of [`WorkPlane`].
//!
//! A UCS is a right-handed orthonormal frame: `origin` is its WCS origin, `u`
//! is the local X axis and `v` is the local Y axis; `normal = u × v` is local Z.
//! These helpers are the single conversion between UCS coordinates and world
//! coordinates used by typed input, pointer projection, UCS construction and
//! point-cloud placement.

use crate::{CadError, CadResult, Point3, Transform3, WorkPlane, WorldAxis};

/// Length below which a vector is treated as zero for UCS basis construction.
const MIN_UCS_AXIS_LEN: f64 = 1e-12;
/// Dot-product threshold used by the canonical-world-plane predicate.
const WORLD_AXIS_EPSILON: f64 = 1e-12;

fn finite(point: Point3) -> bool {
    point.x.is_finite() && point.y.is_finite() && point.z.is_finite()
}

fn add(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x + b.x,
        y: a.y + b.y,
        z: a.z + b.z,
    }
}

fn sub(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x - b.x,
        y: a.y - b.y,
        z: a.z - b.z,
    }
}

fn scale(v: Point3, factor: f64) -> Point3 {
    Point3 {
        x: v.x * factor,
        y: v.y * factor,
        z: v.z * factor,
    }
}

fn dot(a: Point3, b: Point3) -> f64 {
    a.x * b.x + a.y * b.y + a.z * b.z
}

fn cross(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.y * b.z - a.z * b.y,
        y: a.z * b.x - a.x * b.z,
        z: a.x * b.y - a.y * b.x,
    }
}

fn length(v: Point3) -> f64 {
    dot(v, v).sqrt()
}

fn normalize(v: Point3) -> Option<Point3> {
    let len = length(v);
    if !len.is_finite() || len <= MIN_UCS_AXIS_LEN {
        return None;
    }
    Some(scale(v, 1.0 / len))
}

/// Rotate `v` about the unit `axis` through the origin by `radians` (Rodrigues).
fn rotate_about_axis(v: Point3, axis: Point3, radians: f64) -> Point3 {
    let (sin, cos) = radians.sin_cos();
    let k = axis;
    let parallel = scale(k, dot(k, v) * (1.0 - cos));
    let perpendicular = scale(v, cos);
    let cross_term = scale(cross(k, v), sin);
    add(add(perpendicular, cross_term), parallel)
}

impl WorkPlane {
    /// The canonical world XY plane at elevation `z`.
    pub fn world_xy(z: f64) -> Self {
        WorkPlane {
            origin: Point3 { x: 0.0, y: 0.0, z },
            u: Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
            v: Point3 {
                x: 0.0,
                y: 1.0,
                z: 0.0,
            },
        }
    }

    /// The unit local Z axis (`u × v`), or `None` when the basis is degenerate or
    /// non-finite.
    pub fn normal(&self) -> Option<Point3> {
        if !finite(self.origin) || !finite(self.u) || !finite(self.v) {
            return None;
        }
        normalize(cross(self.u, self.v))
    }

    /// Whether the plane is the canonical world XY orientation (`u = +X`,
    /// `v = +Y`, arbitrary elevation). The 2D plan renderer and every existing
    /// `+Z` planar tool are defined on this orientation.
    pub fn is_world_xy(&self) -> bool {
        if !finite(self.origin) || !finite(self.u) || !finite(self.v) {
            return false;
        }
        (self.u.x - 1.0).abs() <= WORLD_AXIS_EPSILON
            && self.u.y.abs() <= WORLD_AXIS_EPSILON
            && self.u.z.abs() <= WORLD_AXIS_EPSILON
            && self.v.x.abs() <= WORLD_AXIS_EPSILON
            && (self.v.y - 1.0).abs() <= WORLD_AXIS_EPSILON
            && self.v.z.abs() <= WORLD_AXIS_EPSILON
    }

    /// Build a right-handed orthonormal UCS from an origin, an X-axis point and
    /// a point on the positive Y side (AutoCAD's `UCS 3point`). The X point
    /// defines local X; the Y point is orthogonalised against X, so the two
    /// input directions must be non-parallel.
    pub fn from_three_points(origin: Point3, x_point: Point3, y_point: Point3) -> CadResult<Self> {
        if !finite(origin) || !finite(x_point) || !finite(y_point) {
            return Err(CadError::InvalidInput(
                "ucs.invalid_points: UCS origin and axis points must be finite".into(),
            ));
        }
        let u = normalize(sub(x_point, origin)).ok_or_else(|| {
            CadError::InvalidInput(
                "ucs.degenerate: the X-axis point must differ from the UCS origin".into(),
            )
        })?;
        let y_raw = sub(y_point, origin);
        let y_perp = sub(y_raw, scale(u, dot(u, y_raw)));
        let v = normalize(y_perp).ok_or_else(|| {
            CadError::InvalidInput(
                "ucs.degenerate: the Y-axis point must not lie on the UCS X axis".into(),
            )
        })?;
        Ok(WorkPlane { origin, u, v })
    }

    /// Map a local UCS point to world coordinates.
    ///
    /// Only the linear basis is applied; the local point's Z is measured along
    /// the plane normal. No projection onto the plane is performed (the caller's
    /// point is already in the desired local space).
    pub fn world_point(&self, local: Point3) -> Point3 {
        let n = self.normal().unwrap_or(Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        });
        add(
            add(
                add(self.origin, scale(self.u, local.x)),
                scale(self.v, local.y),
            ),
            scale(n, local.z),
        )
    }

    /// Map a world point into this UCS's local coordinates (axis projections).
    pub fn local_point(&self, world: Point3) -> Point3 {
        let relative = sub(world, self.origin);
        let n = self.normal().unwrap_or(Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        });
        Point3 {
            x: dot(relative, self.u),
            y: dot(relative, self.v),
            z: dot(relative, n),
        }
    }

    /// The rigid transform that maps local UCS coordinates (column 0 = local X,
    /// column 1 = local Y, column 2 = local Z, translation = origin) to world.
    pub fn transform(&self) -> Transform3 {
        Transform3::from_basis(self.u, self.v, self.origin)
    }

    /// Translate the UCS origin by a world-space vector (basis unchanged).
    pub fn translated_world(&self, delta: Point3) -> Self {
        WorkPlane {
            origin: add(self.origin, delta),
            u: self.u,
            v: self.v,
        }
    }

    /// Rotate the UCS about one of its **own** axes through its origin, by
    /// `radians` (right-handed). This is AutoCAD's `UCS X/Y/Z <angle>`.
    pub fn rotated_local(&self, axis: WorldAxis, radians: f64) -> CadResult<Self> {
        let n = self.normal().ok_or_else(|| {
            CadError::InvalidInput("ucs.degenerate: the current UCS basis is degenerate".into())
        })?;
        if !radians.is_finite() {
            return Err(CadError::InvalidInput(
                "ucs.invalid_angle: the UCS rotation angle must be finite".into(),
            ));
        }
        let (rotated_u, rotated_v) = match axis {
            WorldAxis::X => (self.u, rotate_about_axis(self.v, self.u, radians)),
            WorldAxis::Y => (rotate_about_axis(self.u, self.v, radians), self.v),
            WorldAxis::Z => (
                rotate_about_axis(self.u, n, radians),
                rotate_about_axis(self.v, n, radians),
            ),
        };
        // Re-orthonormalise after rotation (rotation preserves lengths in exact
        // arithmetic; this guards accumulated drift from copied bases).
        let u = normalize(rotated_u).ok_or_else(|| {
            CadError::InvalidInput("ucs.degenerate: rotated UCS X axis vanished".into())
        })?;
        let v_unit = normalize(rotated_v).ok_or_else(|| {
            CadError::InvalidInput("ucs.degenerate: rotated UCS Y axis vanished".into())
        })?;
        let n_unit = normalize(cross(u, v_unit)).ok_or_else(|| {
            CadError::InvalidInput("ucs.degenerate: rotated UCS basis is degenerate".into())
        })?;
        let v_ortho = normalize(cross(n_unit, u)).ok_or_else(|| {
            CadError::InvalidInput("ucs.degenerate: rotated UCS basis is degenerate".into())
        })?;
        Ok(WorkPlane {
            origin: self.origin,
            u,
            v: v_ortho,
        })
    }

    /// Validate that this is a finite right-handed orthonormal frame.
    pub fn validate(&self) -> CadResult<()> {
        let n = self.normal().ok_or_else(|| {
            CadError::InvalidInput("ucs.degenerate: the work plane has no valid normal".into())
        })?;
        let unit = |v: Point3| (length(v) - 1.0).abs() <= 1e-6;
        if !unit(self.u)
            || !unit(self.v)
            || !unit(n)
            || dot(self.u, self.v).abs() > 1e-6
            || dot(self.u, n).abs() > 1e-6
            || dot(self.v, n).abs() > 1e-6
        {
            return Err(CadError::InvalidInput(
                "ucs.degenerate: the work plane basis must be orthonormal".into(),
            ));
        }
        Ok(())
    }
}

/// Intersect a world-space ray with a finite work plane, returning the world
/// point. Used by pointer projection when the camera looks along a UCS plane.
pub fn ray_work_plane(ray: crate::Ray3, plane: &WorkPlane) -> Option<Point3> {
    if !finite(ray.origin) || !finite(ray.direction) {
        return None;
    }
    let normal = plane.normal()?;
    let denom = dot(ray.direction, normal);
    if !denom.is_finite() || denom.abs() <= 1e-12 {
        return None;
    }
    let t = dot(sub(plane.origin, ray.origin), normal) / denom;
    if !t.is_finite() {
        return None;
    }
    Some(add(ray.origin, scale(ray.direction, t)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(x: f64, y: f64, z: f64) -> Point3 {
        Point3 { x, y, z }
    }

    #[test]
    fn world_plane_is_the_identity_mapping() {
        let plane = WorkPlane::world_xy(0.0);
        assert!(plane.is_world_xy());
        assert_eq!(plane.world_point(p(2.0, 3.0, 4.0)), p(2.0, 3.0, 4.0));
        assert_eq!(plane.local_point(p(2.0, 3.0, 4.0)), p(2.0, 3.0, 4.0));
        assert_eq!(plane.normal(), Some(p(0.0, 0.0, 1.0)));
    }

    #[test]
    fn world_point_and_local_point_round_trip_for_a_rotated_translated_ucs() {
        let plane = WorkPlane::world_xy(0.0)
            .translated_world(p(10.0, 20.0, 30.0))
            .rotated_local(WorldAxis::Z, std::f64::consts::FRAC_PI_2)
            .unwrap();
        assert!(!plane.is_world_xy());
        assert!((plane.u.x).abs() < 1e-12 && (plane.u.y - 1.0).abs() < 1e-12);
        assert!((plane.v.x + 1.0).abs() < 1e-12 && plane.v.y.abs() < 1e-12);
        let local = p(3.0, 4.0, 0.0);
        let world = plane.world_point(local);
        let back = plane.local_point(world);
        assert!((back.x - local.x).abs() < 1e-12);
        assert!((back.y - local.y).abs() < 1e-12);
        assert!(back.z.abs() < 1e-12);
        assert!((world.x - 6.0).abs() < 1e-12);
        assert!((world.y - 23.0).abs() < 1e-12);
        assert!((world.z - 30.0).abs() < 1e-12);
    }

    #[test]
    fn rotating_about_local_x_keeps_x_and_tilts_y_toward_z() {
        let plane = WorkPlane::world_xy(0.0)
            .rotated_local(WorldAxis::X, std::f64::consts::FRAC_PI_2)
            .unwrap();
        assert_eq!(plane.u, p(1.0, 0.0, 0.0));
        assert!(plane.v.z > 0.999);
        let n = plane.normal().unwrap();
        assert!((n.y + 1.0).abs() < 1e-9);
    }

    #[test]
    fn three_point_ucs_orthogonalises_the_y_point_and_rejects_degenerate_input() {
        let plane =
            WorkPlane::from_three_points(p(1.0, 2.0, 3.0), p(2.0, 2.0, 3.0), p(1.0, 2.0, 4.0))
                .unwrap();
        assert!((plane.u.x - 1.0).abs() < 1e-12);
        assert!((plane.v.z - 1.0).abs() < 1e-12);
        assert!((plane.normal().unwrap().y + 1.0).abs() < 1e-12);
        assert!(
            WorkPlane::from_three_points(p(0.0, 0.0, 0.0), p(0.0, 0.0, 0.0), p(0.0, 1.0, 0.0))
                .is_err()
        );
        assert!(
            WorkPlane::from_three_points(p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0), p(2.0, 0.0, 0.0))
                .is_err()
        );
    }

    #[test]
    fn ray_plane_intersection_finds_the_plane_point() {
        let plane = WorkPlane::world_xy(5.0);
        let ray = crate::Ray3 {
            origin: p(1.0, 2.0, 10.0),
            direction: p(0.0, 0.0, -1.0),
        };
        assert_eq!(ray_work_plane(ray, &plane), Some(p(1.0, 2.0, 5.0)));
    }
}
