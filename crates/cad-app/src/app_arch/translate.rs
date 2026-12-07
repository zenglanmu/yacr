//! Pure z translation for native architecture geometry.
//!
//! Moving a level is a **world +Z translation** of the associated entities. A
//! body's exact B-rep moves through its placement, and the stored display cache
//! (mesh vertices and edge polylines) moves with it; a pure translation leaves
//! normals, UVs, bulges and arc angles unchanged, so no re-tessellation or
//! kernel pass is needed.
//!
//! A body's `kernel_record` sidecar describes the old pcurves; it is dropped on
//! translation rather than kept as a stale record. The neutral B-rep (with the
//! updated placement) is still exact.

use cad_domain::{Body3d, BodyExact, BrepPlacement, SemanticGeometry};

use super::*;

/// Translate one native geometry by `delta` in world Z.
///
/// A variant this command cannot translate is a named refusal: the caller must
/// not stage a partial level move. Architecture entities are lines, polylines,
/// text, meshes and bodies; anything else is outside this write path.
pub(crate) fn translate_z(geometry: &mut SemanticGeometry, delta: f64) -> CadResult<()> {
    match geometry {
        SemanticGeometry::Line { start, end } => {
            start.z += delta;
            end.z += delta;
        }
        SemanticGeometry::Polyline { points, .. } => {
            for point in points {
                point.z += delta;
            }
        }
        SemanticGeometry::Circle { center, .. }
        | SemanticGeometry::Arc { center, .. }
        | SemanticGeometry::Ellipse { center, .. } => {
            center.z += delta;
        }
        SemanticGeometry::Spline { control_points, .. } => {
            for point in control_points {
                point.z += delta;
            }
        }
        SemanticGeometry::Point(point) => {
            point.z += delta;
        }
        SemanticGeometry::Mesh(mesh) => {
            for vertex in &mut mesh.vertices {
                vertex.z += delta;
            }
        }
        SemanticGeometry::Body3d(body) => translate_body_z(body, delta),
        SemanticGeometry::Text { position, .. } => {
            position.z += delta;
        }
        SemanticGeometry::Insert { transform, .. } => {
            transform.matrix[2][3] += delta;
        }
        other => {
            return Err(CadError::Unsupported(format!(
                "leveledit.geometry_unsupported: {} cannot follow a level",
                crate::app_drawing::class_name(other)
            )))
        }
    }
    Ok(())
}

fn translate_body_z(body: &mut Body3d, delta: f64) {
    if let BodyExact::Exact(brep) = &mut body.exact {
        match &mut brep.placement {
            Some(placement) => placement.translation.z += delta,
            None => {
                let mut placement = BrepPlacement::identity();
                placement.translation.z = delta;
                brep.placement = Some(placement);
            }
        }
        // The sidecar describes the source pcurves, not the moved body.
        brep.kernel_record = None;
    }
    for vertex in &mut body.display.mesh.vertices {
        vertex.z += delta;
    }
    for edge in &mut body.display.edges {
        for point in edge {
            point.z += delta;
        }
    }
}
