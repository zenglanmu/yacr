#![allow(unused_imports, unused_macros)]
use super::*;

/// Tessellate a circle/arc/ellipse through the shared representation conic.
pub(crate) fn conic_points(geometry: &SemanticGeometry) -> Option<Vec<Point3>> {
    const TAU: f64 = std::f64::consts::TAU;
    let conic = match geometry {
        SemanticGeometry::Circle {
            center,
            normal,
            radius,
        } => {
            let (u, v) = plane_axes(*normal);
            ConicSegment {
                center: *center,
                major: scale(u, *radius),
                minor: scale(v, *radius),
                start: 0.0,
                sweep: TAU,
                full: true,
            }
        }
        SemanticGeometry::Arc {
            center,
            normal,
            radius,
            start,
            sweep,
        } => {
            let (u, v) = plane_axes(*normal);
            ConicSegment {
                center: *center,
                major: scale(u, *radius),
                minor: scale(v, *radius),
                start: *start,
                sweep: *sweep,
                full: sweep.abs() >= TAU - 1e-9,
            }
        }
        SemanticGeometry::Ellipse {
            center,
            normal,
            major_axis,
            ratio,
            start,
            sweep,
        } => {
            let major_len = length(*major_axis);
            if !major_len.is_finite() || major_len <= 1e-12 {
                return None;
            }
            let major_unit = scale(*major_axis, 1.0 / major_len);
            let minor_dir = normalize(cross(normalize(*normal), major_unit));
            if length(minor_dir) <= 1e-12 {
                return None;
            }
            ConicSegment {
                center: *center,
                major: *major_axis,
                minor: scale(minor_dir, major_len * ratio.abs()),
                start: *start,
                sweep: *sweep,
                full: sweep.abs() >= TAU - 1e-9,
            }
        }
        _ => return None,
    };
    Some(conic.chord_points())
}
/// The AutoCAD arbitrary-axis frame, matching the conic tessellation's own frame
/// so an arc's start angle denotes the same point here.
pub(crate) fn plane_axes(normal: Point3) -> (Point3, Point3) {
    let n = if length(normal) < 1e-24 {
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        }
    } else {
        normalize(normal)
    };
    const ONE_64TH: f64 = 1.0 / 64.0;
    let axis = if n.x.abs() < ONE_64TH && n.y.abs() < ONE_64TH {
        cross(
            Point3 {
                x: 0.0,
                y: 1.0,
                z: 0.0,
            },
            n,
        )
    } else {
        cross(
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            n,
        )
    };
    let u = if length(axis) < 1e-24 {
        Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        }
    } else {
        normalize(axis)
    };
    (u, normalize(cross(n, u)))
}
pub(crate) fn scale(a: Point3, factor: f64) -> Point3 {
    Point3 {
        x: a.x * factor,
        y: a.y * factor,
        z: a.z * factor,
    }
}
pub(crate) fn cross(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.y * b.z - a.z * b.y,
        y: a.z * b.x - a.x * b.z,
        z: a.x * b.y - a.y * b.x,
    }
}
pub(crate) fn length(a: Point3) -> f64 {
    (a.x * a.x + a.y * a.y + a.z * a.z).sqrt()
}
pub(crate) fn normalize(a: Point3) -> Point3 {
    let len = length(a);
    if len <= 1e-24 {
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        }
    } else {
        scale(a, 1.0 / len)
    }
}
/// Same preflight `select_all` performs: refuse cyclic, over-deep, missing-block
/// or opaque/unsupported trees instead of publishing a partial catalogue. A
/// vendor-backed opaque entity is accepted by that shared preflight (ADR-0028
/// D2), so box selection and `SELECTALL` agree on what is enumerable.
pub(crate) fn validate_branch_with_vendor(
    database: &DrawingDatabase,
    session: &SessionState,
    entity: &DbEntity,
    scope: cad_db::LayerScope,
    stack: &mut Vec<BlockId>,
    vendor: Option<&crate::vendor::VendorRepresentationStore>,
) -> CadResult<()> {
    crate::select_all::validate_branch_with_vendor(database, session, entity, scope, stack, vendor)
}
