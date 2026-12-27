//! Pure model-XY helpers for the `DETAILVIEW ELLIPSE` boundary: segment
//! clipping to an optionally rotated ellipse, its axis-aligned bounding box,
//! the exact boundary ELLIPSE entity and the parent-view `A` label anchor.
//!
//! The ellipse is the image of `(rx cos t, ry sin t)` under the
//! counter-clockwise rotation `angle` (radians about model +Z) and the
//! translation by `(cx, cy)`, i.e. the region
//! `((x - cx) cos θ + (y - cy) sin θ)^2 / rx^2 +
//! (-(x - cx) sin θ + (y - cy) cos θ)^2 / ry^2 <= 1`
//! with positive semi-axes `rx`/`ry`. Every segment is handled in the unit
//! disc: rotating by `-θ` and scaling `u, v` by `1/rx`, `1/ry` maps the
//! ellipse onto the unit circle, the shared disc clip solves for the segment
//! parameter interval, and the original segment is evaluated at that interval
//! (the affine map keeps `t` unchanged). `angle == 0` is the historical
//! axis-aligned ellipse. Degenerate-segment and boundary tolerances are
//! exactly the circle clip's (`clip_to_disc`).

use cad_db::DbEntity;
use cad_domain::{EntityId, LayerId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId};

use super::app_drawing_detail::clip_to_disc;

/// The parameter interval of `a + t(b - a)`, `t` in `0..=1`, inside the
/// ellipse rotated by `angle` (radians, counter-clockwise about +Z). `rx` and
/// `ry` must be positive and finite. A segment that only touches the boundary
/// contributes no interval unless it has positive length inside (the same
/// `hi - lo > 1e-9` rule as the circle clip and its callers).
pub(crate) fn clip_to_ellipse(
    a: (f64, f64),
    b: (f64, f64),
    center: (f64, f64),
    rx: f64,
    ry: f64,
    angle: f64,
) -> Option<(f64, f64)> {
    let (sin, cos) = angle.sin_cos();
    let to_unit = |p: (f64, f64)| {
        let dx = p.0 - center.0;
        let dy = p.1 - center.1;
        ((dx * cos + dy * sin) / rx, (-dx * sin + dy * cos) / ry)
    };
    clip_to_disc(to_unit(a), to_unit(b), (0.0, 0.0), 1.0)
}

/// The axis-aligned model bounding box of the rotated ellipse: the support
/// functions `half_x = sqrt((rx cos θ)^2 + (ry sin θ)^2)` and
/// `half_y = sqrt((rx sin θ)^2 + (ry cos θ)^2)` around the center.
pub(crate) fn ellipse_bounds(
    center: (f64, f64),
    rx: f64,
    ry: f64,
    angle: f64,
) -> ((f64, f64), (f64, f64)) {
    let (sin, cos) = angle.sin_cos();
    let half_x = (rx * cos).hypot(ry * sin);
    let half_y = (rx * sin).hypot(ry * cos);
    (
        (center.0 - half_x, center.1 - half_y),
        (center.0 + half_x, center.1 + half_y),
    )
}

/// The exact boundary entity: one full ELLIPSE in the model XY plane with its
/// major axis rotated by `angle` (`major_axis = (rx cos θ, rx sin θ, 0)`),
/// minor axis the rotated `(0, ry, 0)` (`ratio = ry / rx`), start angle 0 and
/// a full `2π` sweep.
pub(crate) fn ellipse(
    id: EntityId,
    layer: LayerId,
    center: (f64, f64),
    rx: f64,
    ry: f64,
    angle: f64,
) -> DbEntity {
    let (sin, cos) = angle.sin_cos();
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
                x: rx * cos,
                y: rx * sin,
                z: 0.0,
            },
            ratio: ry / rx,
            start: 0.0,
            sweep: std::f64::consts::TAU,
        },
        draw_order: 9000,
    }
}

/// The model point the parent-view `A` label sits outside: the parametric
/// `t = 45°` point `R(angle) · (rx / √2, ry / √2)` of the ellipse. At
/// `angle == 0` this is the historical `(cx + rx / √2, cy + ry / √2)`.
pub(crate) fn ellipse_marker_anchor(
    center: (f64, f64),
    rx: f64,
    ry: f64,
    angle: f64,
) -> (f64, f64) {
    let (sin, cos) = angle.sin_cos();
    let diagonal = std::f64::consts::FRAC_1_SQRT_2;
    let local_x = rx * diagonal;
    let local_y = ry * diagonal;
    (
        center.0 + local_x * cos - local_y * sin,
        center.1 + local_x * sin + local_y * cos,
    )
}

/// Whether a model-XY point lies inside or on the rotated ellipse: the same
/// inverse rotation and scaling as `clip_to_ellipse`, evaluated as the
/// unit-disc implicit `u² + v² <= 1 + 1e-9`.
pub(crate) fn ellipse_contains_point(
    point: (f64, f64),
    center: (f64, f64),
    rx: f64,
    ry: f64,
    angle: f64,
) -> bool {
    let (sin, cos) = angle.sin_cos();
    let dx = point.0 - center.0;
    let dy = point.1 - center.1;
    let u = (dx * cos + dy * sin) / rx;
    let v = (-dx * sin + dy * cos) / ry;
    u * u + v * v <= 1.0 + 1e-9
}
