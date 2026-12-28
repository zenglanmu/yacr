//! Entity constructors and segment clipping helpers for `DETAILVIEW`: the
//! LINE/CIRCLE/TEXT rows the detail view writes and the disc/rectangle
//! parameter intervals it clips model segments against.

use cad_db::{DbEntity, DbObject};
use cad_domain::{
    EntityId, LayerId, LayoutId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId, StyleId,
    TextAlignH, TextAlignV, TextLineSpacing, DEFAULT_TEXT_WIDTH_FACTOR,
};

pub(crate) fn line(
    id: EntityId,
    layer: LayerId,
    a: (f64, f64),
    b: (f64, f64),
    order: i64,
) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id.0),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id,
        layer,
        space: SpaceId::Model,
        geometry: SemanticGeometry::Line {
            start: Point3 {
                x: a.0,
                y: a.1,
                z: 0.0,
            },
            end: Point3 {
                x: b.0,
                y: b.1,
                z: 0.0,
            },
        },
        draw_order: order,
    }
}

pub(crate) fn circle(id: EntityId, layer: LayerId, center: (f64, f64), radius: f64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id.0),
            type_key: "AcDbCircle".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id,
        layer,
        space: SpaceId::Model,
        geometry: SemanticGeometry::Circle {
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
            radius,
        },
        draw_order: 9000,
    }
}

pub(crate) fn label(id: EntityId, layout: LayoutId, position: (f64, f64), value: &str) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id.0),
            type_key: "AcDbText".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id,
        layer: LayerId(0),
        space: SpaceId::Paper(layout),
        geometry: SemanticGeometry::Text {
            text: value.to_string(),
            position: Point3 {
                x: position.0,
                y: position.1,
                z: 0.0,
            },
            style: StyleId(0),
            height: 4.0,
            rotation: 0.0,
            font: None,
            h_align: TextAlignH::Left,
            v_align: TextAlignV::Bottom,
            wrap_width: None,
            width_factor: DEFAULT_TEXT_WIDTH_FACTOR,
            line_spacing: TextLineSpacing::default(),
            mirrored: false,
        },
        draw_order: 9500,
    }
}

/// The parameter interval of `a + t(b - a)` inside the disc, `0..=1` clipped.
pub(crate) fn clip_to_disc(
    a: (f64, f64),
    b: (f64, f64),
    center: (f64, f64),
    radius: f64,
) -> Option<(f64, f64)> {
    let dx = b.0 - a.0;
    let dy = b.1 - a.1;
    let fx = a.0 - center.0;
    let fy = a.1 - center.1;
    let aa = dx * dx + dy * dy;
    if aa <= 1e-18 {
        return ((fx * fx + fy * fy) <= radius * radius).then_some((0.0, 1.0));
    }
    let bb = 2.0 * (fx * dx + fy * dy);
    let cc = fx * fx + fy * fy - radius * radius;
    let disc = bb * bb - 4.0 * aa * cc;
    if disc < 0.0 {
        return None;
    }
    let root = disc.sqrt();
    let t0 = (-bb - root) / (2.0 * aa);
    let t1 = (-bb + root) / (2.0 * aa);
    let lo = t0.max(0.0);
    let hi = t1.min(1.0);
    (hi - lo > 1e-9).then_some((lo, hi))
}

pub(crate) fn point_at(a: (f64, f64), b: (f64, f64), t: f64) -> (f64, f64) {
    (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
}

/// The parameter interval of `a + t(b - a)` inside the axis-aligned rectangle,
/// `0..=1` clipped (Liang–Barsky). A degenerate segment resolves to `(0, 1)`
/// when its point is inside the rectangle and `None` when it is outside.
pub(crate) fn clip_to_rect(
    a: (f64, f64),
    b: (f64, f64),
    min: (f64, f64),
    max: (f64, f64),
) -> Option<(f64, f64)> {
    let dx = b.0 - a.0;
    let dy = b.1 - a.1;
    let mut t0 = 0.0_f64;
    let mut t1 = 1.0_f64;
    for (p, q) in [
        (-dx, a.0 - min.0),
        (dx, max.0 - a.0),
        (-dy, a.1 - min.1),
        (dy, max.1 - a.1),
    ] {
        if p.abs() <= 1e-18 {
            if q < 0.0 {
                return None;
            }
            continue;
        }
        let r = q / p;
        if p < 0.0 && r > t1 {
            return None;
        }
        if p > 0.0 && r < t0 {
            return None;
        }
        if p < 0.0 {
            t0 = t0.max(r);
        } else if p > 0.0 {
            t1 = t1.min(r);
        }
    }
    (t1 - t0 > 1e-9).then_some((t0, t1))
}
