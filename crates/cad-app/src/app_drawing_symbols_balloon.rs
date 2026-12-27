//! `BALLOON` shape outlines and the exact outline/leader-rim intersection.
//!
//! Every shape is a static paper outline inscribed in the same 5 mm
//! circumcircle as the default circle. Square vertices sit at 45° + k·90°
//! (axis aligned), triangle vertices at 90° + k·120° (apex up) and hexagon
//! vertices at k·60° (flat top). Polygon outlines are closed paper `LINE`
//! cycles on layer 0 in the symbol band. A leader starts where the ray from
//! the centre to the target meets the outline: the ray direction `theta` uses
//! the nearest edge normal `phi`, with reach `r = R·cos(π/n) / cos(theta - phi)`
//! (the circle keeps `R`).

use cad_db::DbEntity;
use cad_domain::{CadError, CadResult, LayoutId};

use crate::app_drawing_symbols_leader::{paper_line_at, SYMBOL_LEADER_MIN_DISTANCE};
use crate::BalloonShape;

/// The balloon circumradius (paper millimetres): the circle radius and the
/// polygon circumradius.
pub(crate) const BALLOON_RADIUS: f64 = 5.0;

/// Closed outline vertices of `shape`, counter-clockwise from the first
/// vertex; a circle has none because it is written as an `AcDbCircle`.
pub(crate) fn outline_vertices(shape: BalloonShape, x: f64, y: f64) -> Vec<(f64, f64)> {
    match shape {
        BalloonShape::Circle => Vec::new(),
        BalloonShape::Square => {
            let half = BALLOON_RADIUS / std::f64::consts::SQRT_2;
            vec![
                (x - half, y - half),
                (x + half, y - half),
                (x + half, y + half),
                (x - half, y + half),
            ]
        }
        BalloonShape::Triangle => {
            let half = BALLOON_RADIUS / 2.0;
            let dx = half * 3.0_f64.sqrt();
            vec![
                (x, y + BALLOON_RADIUS),
                (x - dx, y - half),
                (x + dx, y - half),
            ]
        }
        BalloonShape::Hexagon => {
            let half = BALLOON_RADIUS / 2.0;
            let dy = half * 3.0_f64.sqrt();
            vec![
                (x + BALLOON_RADIUS, y),
                (x + half, y + dy),
                (x - half, y + dy),
                (x - BALLOON_RADIUS, y),
                (x - half, y - dy),
                (x + half, y - dy),
            ]
        }
    }
}

/// Push the closed outline of one polygon onto layer 0 in the symbol band,
/// consuming fresh entity ids in vertex order. A circle writes no outline row
/// here (the caller writes its `AcDbCircle`).
pub(crate) fn push_balloon_polygon(
    candidate: &mut cad_db::DrawingDatabase,
    layout: LayoutId,
    entities: &mut Vec<DbEntity>,
    shape: BalloonShape,
    x: f64,
    y: f64,
    order: i64,
) {
    let vertices = outline_vertices(shape, x, y);
    for (index, start) in vertices.iter().enumerate() {
        let end = vertices[(index + 1) % vertices.len()];
        entities.push(paper_line_at(
            candidate.allocate_entity_id(),
            layout,
            *start,
            end,
            order,
        ));
    }
}

/// The exact point where the ray from `(x, y)` in the unit direction
/// `(ux, uy)` leaves the outline of `shape`.
pub(crate) fn balloon_rim(
    shape: BalloonShape,
    x: f64,
    y: f64,
    ux: f64,
    uy: f64,
) -> (f64, f64) {
    let reach = match shape {
        BalloonShape::Circle => BALLOON_RADIUS,
        _ => {
            let sides = match shape {
                BalloonShape::Square => 4.0,
                BalloonShape::Triangle => 3.0,
                BalloonShape::Hexagon => 6.0,
                BalloonShape::Circle => unreachable!(),
            };
            let vertex_offset = match shape {
                BalloonShape::Square => std::f64::consts::FRAC_PI_4,
                BalloonShape::Triangle => std::f64::consts::FRAC_PI_2,
                BalloonShape::Hexagon | BalloonShape::Circle => 0.0,
            };
            let step = std::f64::consts::TAU / sides;
            let theta = uy.atan2(ux);
            // Edge normals sit at `vertex_offset + (2k + 1)·π/n`, i.e.
            // `vertex_offset + step/2 + k·step`; pick the nearest one.
            let nearest = ((theta - vertex_offset - step / 2.0) / step).round();
            let normal = vertex_offset + step / 2.0 + nearest * step;
            let delta = wrap_angle(theta - normal);
            BALLOON_RADIUS * (std::f64::consts::PI / sides).cos() / delta.cos()
        }
    };
    (x + reach * ux, y + reach * uy)
}

/// Validate the leader target and return the outline rim for its direction.
pub(crate) fn balloon_leader_rim(
    shape: BalloonShape,
    x: f64,
    y: f64,
    tx: f64,
    ty: f64,
) -> CadResult<(f64, f64)> {
    if !(tx.is_finite() && ty.is_finite()) {
        return Err(invalid(
            "drawing.symbol_position",
            "BALLOON leader coordinates must be finite",
        ));
    }
    let distance = (tx - x).hypot(ty - y);
    if distance <= SYMBOL_LEADER_MIN_DISTANCE {
        return Err(invalid(
            "drawing.symbol_position",
            "BALLOON leader target must differ from the balloon centre",
        ));
    }
    let ux = (tx - x) / distance;
    let uy = (ty - y) / distance;
    let rim = balloon_rim(shape, x, y, ux, uy);
    let arm = (rim.0 - tx).hypot(rim.1 - ty);
    if arm <= SYMBOL_LEADER_MIN_DISTANCE {
        return Err(invalid(
            "drawing.symbol_position",
            "BALLOON leader target must differ from the balloon rim",
        ));
    }
    Ok(rim)
}

/// The one `drawing.balloon_created` message for a placement. The default
/// circle keeps the original wording; polygon shapes name their outline token.
pub(crate) fn balloon_message(
    shape: BalloonShape,
    item: u32,
    x: f64,
    y: f64,
    leader: Option<[f64; 2]>,
) -> String {
    let radius = BALLOON_RADIUS;
    match (shape, leader) {
        (BalloonShape::Circle, Some([tx, ty])) => format!(
            "BALLOON: wrote item {item} as a {radius} mm paper circle at ({x} , {y}) \
             with a leader line and V arrow to ({tx} , {ty}); associative BOM links and \
             a symbol library are NOT IMPLEMENTED"
        ),
        (BalloonShape::Circle, None) => format!(
            "BALLOON: wrote item {item} as a {radius} mm paper circle at ({x} , {y}); \
             leaders, associative BOM links and a symbol library are NOT IMPLEMENTED"
        ),
        (shape, Some([tx, ty])) => format!(
            "BALLOON: wrote item {item} as a {radius} mm paper {} outline at ({x} , {y}) \
             with a leader line and V arrow to ({tx} , {ty}); associative BOM links and \
             a symbol library are NOT IMPLEMENTED",
            shape.as_token()
        ),
        (shape, None) => format!(
            "BALLOON: wrote item {item} as a {radius} mm paper {} outline at ({x} , {y}); \
             leaders, associative BOM links and a symbol library are NOT IMPLEMENTED",
            shape.as_token()
        ),
    }
}

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

/// Wrap an angle into `(-π, π]`.
fn wrap_angle(mut angle: f64) -> f64 {
    while angle > std::f64::consts::PI {
        angle -= std::f64::consts::TAU;
    }
    while angle <= -std::f64::consts::PI {
        angle += std::f64::consts::TAU;
    }
    angle
}
