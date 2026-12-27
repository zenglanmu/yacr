//! Shared paper-space leader geometry for the drawing symbols
//! (`BALLOON`, `DATUMFEATURE`, `GEOMTOL`, `SURFACEFINISH`, `HOLECALLOUT`).
//!
//! One leader run is a paper LINE from the symbol rim/anchor to the target
//! plus two V arrowhead legs at the target. Every row is an ordinary paper
//! `SemanticGeometry::Line` on layer 0 with the caller's draw order.

use cad_db::DbEntity;
use cad_domain::{
    EntityId, LayoutId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId,
};

use crate::LayerId;

/// Length of each leader arrowhead leg on paper (millimetres).
pub(crate) const SYMBOL_ARROW_LENGTH: f64 = 3.0;
/// Half of the V arrowhead opening (15°, so the two legs span 30°).
pub(crate) const SYMBOL_ARROW_HALF_ANGLE: f64 = std::f64::consts::PI / 12.0;
/// Smallest centre-to-target distance (paper millimetres) that counts as
/// distinct; a nearer target is refused instead of dividing by zero.
pub(crate) const SYMBOL_LEADER_MIN_DISTANCE: f64 = 1e-9;

/// One paper-space LINE on layer 0 (z = 0) with its own draw order.
pub(crate) fn paper_line_at(
    id: EntityId,
    layout: LayoutId,
    start: (f64, f64),
    end: (f64, f64),
    order: i64,
) -> DbEntity {
    DbEntity {
        object: cad_db::DbObject {
            id: ObjectId(id.0),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id,
        layer: LayerId(0),
        space: SpaceId::Paper(layout),
        geometry: SemanticGeometry::Line {
            start: Point3 {
                x: start.0,
                y: start.1,
                z: 0.0,
            },
            end: Point3 {
                x: end.0,
                y: end.1,
                z: 0.0,
            },
        },
        draw_order: order,
    }
}

/// Append one paper leader LINE from `rim` to `target` and its two V arrowhead
/// legs, consuming fresh entity ids from `candidate`. `anchor` points from the
/// target back toward the rim where the leader starts. Both legs leave the
/// target at ±15° around it, so the V tip sits on the target and opens toward
/// the symbol (the same arrowhead rule as DRAWNOTE). Callers guarantee finite,
/// distinct points so the arm length is non-zero.
pub(crate) fn push_leader(
    candidate: &mut cad_db::DrawingDatabase,
    layout: LayoutId,
    entities: &mut Vec<DbEntity>,
    rim: (f64, f64),
    target: (f64, f64),
    leader_order: i64,
    arrow_order: i64,
) {
    entities.push(paper_line_at(
        candidate.allocate_entity_id(),
        layout,
        rim,
        target,
        leader_order,
    ));
    let arm = (rim.0 - target.0).hypot(rim.1 - target.1);
    let anchor = ((rim.0 - target.0) / arm, (rim.1 - target.1) / arm);
    let (sin, cos) = SYMBOL_ARROW_HALF_ANGLE.sin_cos();
    for (index, sign) in [1.0_f64, -1.0_f64].into_iter().enumerate() {
        let s = sign * sin;
        let vx = anchor.0 * cos - anchor.1 * s;
        let vy = anchor.0 * s + anchor.1 * cos;
        entities.push(paper_line_at(
            candidate.allocate_entity_id(),
            layout,
            target,
            (
                target.0 + SYMBOL_ARROW_LENGTH * vx,
                target.1 + SYMBOL_ARROW_LENGTH * vy,
            ),
            arrow_order + index as i64,
        ));
    }
}
