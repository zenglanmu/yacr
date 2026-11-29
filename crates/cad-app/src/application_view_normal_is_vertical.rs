#![allow(unused_imports, unused_macros)]
use super::*;

/// Whether a conic's plane normal is vertical (parallel to ±Z) within the
/// format's tolerance, so the curve lies in an XY-parallel plane.
///
/// A degenerate/zero normal is **not** vertical: it carries no usable plane, so
/// the conservative answer (treat it as 3D) is safer than calling it flat.
pub(crate) fn normal_is_vertical(normal: Point3) -> bool {
    let length = camera::length3(normal);
    if !length.is_finite() || length <= 1e-12 {
        return false;
    }
    (normal.x.abs() + normal.y.abs()) <= length * 1e-12
}
/// Add one geometry's **tight** `z` contribution to `bounds`.
///
/// Returns `true` when the geometry is 3D by construction (a body, a tilted
/// conic, a non-planar insert), so the caller can stop immediately. Point-based
/// variants are added directly; only annotations/hatches fall back to the
/// geometry crate's bounded tessellation.
pub(crate) fn add_tight_geometry_z(
    bounds: &mut cad_geometry::BoundsAccumulator,
    geometry: &SemanticGeometry,
) -> bool {
    match geometry {
        SemanticGeometry::Body3d(_) => true,
        SemanticGeometry::Circle { center, normal, .. }
        | SemanticGeometry::Arc { center, normal, .. }
        | SemanticGeometry::Ellipse { center, normal, .. } => {
            if !normal_is_vertical(*normal) {
                return true;
            }
            // A plan conic is flat at its centre's elevation; the culling sphere
            // would add ±radius in z.
            bounds.union_point(*center);
            false
        }
        SemanticGeometry::Insert { transform, .. } => {
            let matrix = &transform.matrix;
            if !matrix.iter().flatten().all(|value| value.is_finite()) {
                return true;
            }
            // A plan insert (rotation about Z, X/Y translation) keeps a flat block
            // flat; a tilt or out-of-plane translation does not. The block's own
            // entities are visited separately.
            matrix[2][0].abs() > 1e-12 || matrix[2][1].abs() > 1e-12 || matrix[2][3].abs() > 1e-12
        }
        SemanticGeometry::Line { start, end } => {
            bounds.union_point(*start);
            bounds.union_point(*end);
            false
        }
        SemanticGeometry::Polyline { points, .. } => {
            for point in points {
                bounds.union_point(*point);
            }
            false
        }
        SemanticGeometry::Spline { control_points, .. } => {
            // A B-spline lies in the convex hull of its control points; this is a
            // tight z bound without tessellating the curve.
            for point in control_points {
                bounds.union_point(*point);
            }
            false
        }
        SemanticGeometry::Mesh(mesh) => {
            for point in &mesh.vertices {
                bounds.union_point(*point);
            }
            false
        }
        SemanticGeometry::Point(point) => {
            bounds.union_point(*point);
            false
        }
        SemanticGeometry::Text { position, .. } | SemanticGeometry::Shape { position, .. } => {
            bounds.union_point(*position);
            false
        }
        SemanticGeometry::Compound(items) => {
            items.iter().any(|item| add_tight_geometry_z(bounds, item))
        }
        // Hatches, dimensions, multileaders, tables, images, opaque payloads:
        // their display geometry is the authoritative z source, and they are far
        // fewer than the line/polyline bulk handled above.
        other => {
            bounds.add_geometry(other);
            false
        }
    }
}
