//! Pure model-XY helpers for the `DETAILVIEW ELLIPSE` boundary: segment
//! clipping to an axis-aligned ellipse, its bounding box, and the exact
//! boundary ELLIPSE entity.
//!
//! The ellipse is the region
//! `((x - cx) / rx)^2 + ((y - cy) / ry)^2 <= 1` with positive semi-axes
//! `rx`/`ry` and no rotation. Every segment is handled in the unit disc:
//! `u = (x - cx) / rx`, `v = (y - cy) / ry` maps the ellipse onto the unit
//! circle, the shared disc clip solves for the segment parameter interval, and
//! the original segment is evaluated at that interval (the affine map keeps
//! `t` unchanged). Degenerate-segment and boundary tolerances are exactly the
//! circle clip's (`clip_to_disc`).

use cad_db::DbEntity;
use cad_domain::{EntityId, LayerId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId};

use super::app_drawing_detail::clip_to_disc;

/// The parameter interval of `a + t(b - a)`, `t` in `0..=1`, inside the
/// axis-aligned ellipse. `rx` and `ry` must be positive and finite. A segment
/// that only touches the boundary contributes no interval unless it has
/// positive length inside (the same `hi - lo > 1e-9` rule as the circle clip
/// and its callers).
pub(crate) fn clip_to_ellipse(
    a: (f64, f64),
    b: (f64, f64),
    center: (f64, f64),
    rx: f64,
    ry: f64,
) -> Option<(f64, f64)> {
    let to_unit = |p: (f64, f64)| ((p.0 - center.0) / rx, (p.1 - center.1) / ry);
    clip_to_disc(to_unit(a), to_unit(b), (0.0, 0.0), 1.0)
}

/// The axis-aligned model bounding box of the ellipse.
pub(crate) fn ellipse_bounds(center: (f64, f64), rx: f64, ry: f64) -> ((f64, f64), (f64, f64)) {
    (
        (center.0 - rx, center.1 - ry),
        (center.0 + rx, center.1 + ry),
    )
}

/// The exact boundary entity: one full ELLIPSE in the model XY plane with its
/// major axis along +X (`major_axis = (rx, 0, 0)`), minor axis `(0, ry, 0)`
/// (`ratio = ry / rx`), start angle 0 and a full `2π` sweep.
pub(crate) fn ellipse(
    id: EntityId,
    layer: LayerId,
    center: (f64, f64),
    rx: f64,
    ry: f64,
) -> DbEntity {
    DbEntity {
        object: cad_db::DbObject {
            id: ObjectId(id.0),
            type_key: "AcDbEllipse".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id,
        layer,
        space: SpaceId::Model,
        geometry: SemanticGeometry::Ellipse {
            center: Point3 {
                x: center.0,
                y: center.1,
                z: 0.0,
            },
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            major_axis: Point3 {
                x: rx,
                y: 0.0,
                z: 0.0,
            },
            ratio: ry / rx,
            start: 0.0,
            sweep: std::f64::consts::TAU,
        },
        draw_order: 9000,
    }
}
