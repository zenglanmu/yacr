//! Model source expansion for `DETAILVIEW`: top-model entities outside the
//! drawing-copy layers, with `Body3d` sources expanded into exact B-rep edges
//! and body CIRCLE/ARC rows restricted to the model XY plane.

use cad_db::DrawingDatabase;
use cad_domain::{Point3, SemanticGeometry, SpaceId};

use crate::app_drawing_detail::Boundary;
use crate::app_drawing_detail_curves::{is_model_source_layer, Copies};
use crate::app_drawing_view_body::expand_source;

/// Normal tolerance for the model XY plane (the same value `DETAILVIEW` uses
/// for its ellipse/spline source checks).
const XY_TOLERANCE: f64 = 1e-9;

/// Add every top-model `DETAILVIEW` source: model-space entities outside the
/// drawing-copy layers, with `Body3d` sources expanded into exact B-rep edges.
pub(crate) fn add_model_sources(
    drawing: &DrawingDatabase,
    boundary: &Boundary,
    copies: &mut Copies,
) {
    for entity in drawing.entities() {
        if entity.space != SpaceId::Model || !is_model_source_layer(drawing, entity.layer) {
            continue;
        }
        let body = matches!(entity.geometry, SemanticGeometry::Body3d(_));
        for expanded in crate::app_drawing_view_body::expand_source(entity) {
            if let Some(geometry) = body_edge_geometry(&expanded.geometry, body) {
                copies.add(&geometry, boundary);
            }
        }
    }
}

/// The model-XY geometry of one `expand_source` row, or `None` when a body
/// CIRCLE/ARC leaves the model XY plane (normal not ±Z within
/// `XY_TOLERANCE`). A −Z ARC uses `arbitrary_axis(−Z) = (−X, +Y, −Z)`,
/// so it is re-expressed in `Copies::add`'s +Z frame: `start' = π − start`,
/// `sweep' = −sweep`.
fn body_edge_geometry(geometry: &SemanticGeometry, body: bool) -> Option<SemanticGeometry> {
    if !body {
        return Some(geometry.clone());
    }
    let xy = |n: &Point3| {
        n.x.abs() <= XY_TOLERANCE
            && n.y.abs() <= XY_TOLERANCE
            && (n.z.abs() - 1.0).abs() <= XY_TOLERANCE
    };
    match geometry {
        SemanticGeometry::Circle { normal, .. } | SemanticGeometry::Arc { normal, .. }
            if !xy(normal) =>
        {
            None
        }
        SemanticGeometry::Arc {
            center,
            normal,
            radius,
            start,
            sweep,
        } if normal.z < 0.0 => Some(SemanticGeometry::Arc {
            center: *center,
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            radius: *radius,
            start: std::f64::consts::PI - *start,
            sweep: -*sweep,
        }),
        _ => Some(geometry.clone()),
    }
}
