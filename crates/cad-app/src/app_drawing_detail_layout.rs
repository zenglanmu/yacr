//! Bounds and viewport-layer helpers for `DETAILVIEW`: the model-XY box of the
//! entities one existing viewport shows and the layers that viewport owns.

use cad_db::{DbEntity, DrawingDatabase, PaperViewport};
use cad_domain::{LayerId, Point3, SemanticGeometry};

pub(crate) fn bounds_of(entities: &[DbEntity]) -> Option<(Point3, Point3)> {
    let mut min = Point3 {
        x: f64::INFINITY,
        y: f64::INFINITY,
        z: 0.0,
    };
    let mut max = Point3 {
        x: f64::NEG_INFINITY,
        y: f64::NEG_INFINITY,
        z: 0.0,
    };
    let mut grew = false;
    let mut include = |x: f64, y: f64| {
        if x.is_finite() && y.is_finite() {
            min.x = min.x.min(x);
            min.y = min.y.min(y);
            max.x = max.x.max(x);
            max.y = max.y.max(y);
            grew = true;
        }
    };
    for entity in entities {
        match &entity.geometry {
            SemanticGeometry::Line { start, end } => {
                include(start.x, start.y);
                include(end.x, end.y);
            }
            SemanticGeometry::Polyline { points, .. } => {
                for point in points {
                    include(point.x, point.y);
                }
            }
            SemanticGeometry::Circle { center, radius, .. }
            | SemanticGeometry::Arc { center, radius, .. } => {
                include(center.x - radius, center.y - radius);
                include(center.x + radius, center.y + radius);
            }
            SemanticGeometry::Point(point) => include(point.x, point.y),
            _ => {}
        }
    }
    grew.then_some((min, max))
}

/// The layers one viewport shows (its `layer_overrides` freeze everything else).
pub(crate) fn own_layers(drawing: &DrawingDatabase, viewport: &PaperViewport) -> Vec<LayerId> {
    drawing
        .layers()
        .filter(|layer| !viewport.layer_overrides.contains_key(&layer.id))
        .map(|layer| layer.id)
        .collect()
}
