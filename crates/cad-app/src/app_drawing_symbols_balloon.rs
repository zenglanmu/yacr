//! `BALLOON` shape outlines and the exact outline/leader-rim intersection.
//!
//! Every shape is a static paper outline in the same half-extent `R` as the
//! default circle. Square vertices sit at 45° + k·90° (axis aligned), triangle
//! vertices at 90° + k·120° (apex up), hexagon vertices at k·60° (flat top)
//! diamond vertices at k·90°, pentagon vertices at 90° + k·72° (regular
//! pentagon, point up), and the right-pointing flag triangle has vertices
//! `(x−R, y−R) → (x+R, y) → (x−R, y+R)`. The swallowtail flag spans `±R` in
//! both axes with a concave notch at `(x + 0.55·R, y)`. Polygon outlines are
//! closed paper `LINE` cycles on layer 0 in the symbol band. A leader starts
//! where the ray from the centre to the target meets the outline: the regular
//! polygons use the ray direction `theta` and the nearest edge normal `phi`,
//! with reach `r = R·cos(π/n) / cos(theta - phi)` (the circle keeps `R`), and
//! the flag and flag triangle intersect the ray with each edge, keeping the
//! nearest positive hit. The circular split line is a circle with one
//! horizontal diameter `LINE` through the centre and keeps the same `R` rim.
//! The box is a rectangle centred at `(x, y)` with half-width `R` and
//! half-height `R/2` that also intersects every edge with the same ray test.
//! The square split line keeps the axis-aligned square (half-extent
//! `R/√2`) and adds one horizontal `LINE` across its centre; its rim is the
//! same regular-square rim as `Square`.
//! The square circle inspection keeps that axis-aligned square outline and
//! adds its inscribed circle (centre `(x, y)`, radius `R/√2`); its rows are
//! the four outline `LINE` rows, then the circle, then the item `TEXT`, and
//! its leader rim is that inscribed circle.
//! `R` is 5 mm without a `SIZE` tail, `SIZE <mm> / 2` for a fixed millimetre
//! diameter and `max(2.5, digits·3.0·0.7/2 + 1.0)` for `SIZE TIGHT` (the same
//! digit estimate as the borderless text box).
//! `None` draws only the centred item `TEXT`; `Underline` draws that text plus
//! one horizontal `LINE` along the bottom of the text box. Their leader rim
//! is the invisible text box around the digits: half-width
//! `max(1.0, digits·3.0·0.7/2 + 1.0)` and half-height `3.0/2 + 1.0`, solved by
//! the same edge-by-edge nearest-hit ray test.

use cad_db::DbEntity;
use cad_domain::{CadError, CadResult, LayoutId};

use crate::app_drawing_symbols::{centered_text, circle, line, SYMBOL_ORDER, SYMBOL_TEXT_HEIGHT};
use crate::app_drawing_symbols_leader::{paper_line_at, SYMBOL_LEADER_MIN_DISTANCE};
use crate::{BalloonShape, BalloonSize};

/// The legacy balloon circumradius (paper millimetres): the circle radius and
/// the polygon circumradius, used when no `SIZE` tail is given.
pub(crate) const BALLOON_RADIUS: f64 = 5.0;
/// The minimum radius of a `SIZE TIGHT` balloon (paper millimetres).
const BALLOON_TIGHT_MIN_RADIUS: f64 = 2.5;

/// The padding around the item digits of the borderless `None` and
/// `Underline` text box (paper millimetres).
const TEXT_BOX_PADDING: f64 = 1.0;
/// The item digit width factor at the 3 mm paper text height.
const TEXT_DIGIT_WIDTH_FACTOR: f64 = 0.7;
/// The minimum half-width of the invisible item text box (paper millimetres).
const TEXT_BOX_MIN_HALF_WIDTH: f64 = 1.0;

/// The outline radius in paper millimetres for one `BALLOON` placement.
///
/// No `SIZE` keeps the legacy 5 mm radius; `SIZE <mm>` uses half the
/// millimetre diameter; `SIZE TIGHT` fits the item digit count with the same
/// width estimate as the borderless text box, floored at 2.5 mm.
pub(crate) fn balloon_radius(size: Option<BalloonSize>, item: u32) -> f64 {
    match size {
        None => BALLOON_RADIUS,
        Some(BalloonSize::Fixed(diameter)) => diameter / 2.0,
        Some(BalloonSize::Tight) => {
            let digits = item.to_string().len() as f64;
            (digits * SYMBOL_TEXT_HEIGHT * TEXT_DIGIT_WIDTH_FACTOR / 2.0 + TEXT_BOX_PADDING)
                .max(BALLOON_TIGHT_MIN_RADIUS)
        }
    }
}

/// Closed outline vertices of `shape`, counter-clockwise from the first
/// vertex; a circle has none because it is written as an `AcDbCircle` and
/// `None`/`Underline` have no outline at all.
pub(crate) fn outline_vertices(
    shape: BalloonShape,
    x: f64,
    y: f64,
    radius: f64,
) -> Vec<(f64, f64)> {
    match shape {
        BalloonShape::Circle
        | BalloonShape::CircularSplitLine
        | BalloonShape::SquareSplitLine
        | BalloonShape::None
        | BalloonShape::Underline => Vec::new(),
        BalloonShape::Square | BalloonShape::SquareCircleInspection => {
            let half = radius / std::f64::consts::SQRT_2;
            vec![
                (x - half, y - half),
                (x + half, y - half),
                (x + half, y + half),
                (x - half, y + half),
            ]
        }
        BalloonShape::Triangle => {
            let half = radius / 2.0;
            let dx = half * 3.0_f64.sqrt();
            vec![(x, y + radius), (x - dx, y - half), (x + dx, y - half)]
        }
        BalloonShape::Hexagon => {
            let half = radius / 2.0;
            let dy = half * 3.0_f64.sqrt();
            vec![
                (x + radius, y),
                (x + half, y + dy),
                (x - half, y + dy),
                (x - radius, y),
                (x - half, y - dy),
                (x + half, y - dy),
            ]
        }
        BalloonShape::Diamond => vec![
            (x + radius, y),
            (x, y + radius),
            (x - radius, y),
            (x, y - radius),
        ],
        BalloonShape::Flag => {
            let notch = x + 0.55 * radius;
            vec![
                (x - radius, y - radius),
                (x + radius, y - radius),
                (notch, y),
                (x + radius, y + radius),
                (x - radius, y + radius),
            ]
        }
        BalloonShape::Pentagon => {
            let first = std::f64::consts::FRAC_PI_2;
            let step = std::f64::consts::TAU / 5.0;
            (0..5)
                .map(|index| {
                    let angle = first + index as f64 * step;
                    (x + radius * angle.cos(), y + radius * angle.sin())
                })
                .collect()
        }
        BalloonShape::FlagTriangle => vec![
            (x - radius, y - radius),
            (x + radius, y),
            (x - radius, y + radius),
        ],
        BalloonShape::Box => {
            let half_height = radius / 2.0;
            vec![
                (x - radius, y - half_height),
                (x + radius, y - half_height),
                (x + radius, y + half_height),
                (x - radius, y + half_height),
            ]
        }
    }
}

/// The half-width and half-height of the invisible item text box that is the
/// leader rim of the borderless `None` and `Underline` shapes: the digits are
/// 3.0 mm high with a 0.7 width factor plus 1.0 mm padding on each side.
pub(crate) fn text_box_half_extents(item: u32) -> (f64, f64) {
    let digits = item.to_string().len() as f64;
    let half_w = (digits * SYMBOL_TEXT_HEIGHT * TEXT_DIGIT_WIDTH_FACTOR / 2.0 + TEXT_BOX_PADDING)
        .max(TEXT_BOX_MIN_HALF_WIDTH);
    let half_h = SYMBOL_TEXT_HEIGHT / 2.0 + TEXT_BOX_PADDING;
    (half_w, half_h)
}

/// The four counter-clockwise corners of the invisible item text box, used as
/// the `None`/`Underline` leader rim.
fn text_box_vertices(x: f64, y: f64, item: u32) -> Vec<(f64, f64)> {
    let (half_w, half_h) = text_box_half_extents(item);
    vec![
        (x - half_w, y - half_h),
        (x + half_w, y - half_h),
        (x + half_w, y + half_h),
        (x - half_w, y + half_h),
    ]
}

/// Write the `SquareSplitLine` outline: the four closed axis-aligned square
/// edges (the same half-extent `R/√2` and vertex order as `Square`) followed
/// by one horizontal split `LINE` through the centre from
/// `(x−R/√2, y)` to `(x+R/√2, y)`. All five rows sit on layer 0 in the
/// symbol band.
pub(crate) fn push_square_split_line(
    candidate: &mut cad_db::DrawingDatabase,
    layout: LayoutId,
    entities: &mut Vec<DbEntity>,
    x: f64,
    y: f64,
    radius: f64,
    order: i64,
) {
    let half = radius / std::f64::consts::SQRT_2;
    let vertices = [
        (x - half, y - half),
        (x + half, y - half),
        (x + half, y + half),
        (x - half, y + half),
    ];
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
    entities.push(paper_line_at(
        candidate.allocate_entity_id(),
        layout,
        (x - half, y),
        (x + half, y),
        order,
    ));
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
    radius: f64,
    order: i64,
) {
    let vertices = outline_vertices(shape, x, y, radius);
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

/// Write all shape rows for one `BALLOON` placement. For every shape the shape
/// rows come first and the centred item `TEXT` last, keeping the entity-id
/// allocation order of the original `draw_balloon` branches. `None` writes
/// only the text; `Underline` writes one horizontal `LINE` along the bottom of
/// the text box followed by the text.
pub(crate) fn write_balloon_shape(
    candidate: &mut cad_db::DrawingDatabase,
    layout: LayoutId,
    entities: &mut Vec<DbEntity>,
    shape: BalloonShape,
    item: u32,
    x: f64,
    y: f64,
    radius: f64,
) {
    let label = item.to_string();
    match shape {
        BalloonShape::Circle => {
            let circle_id = candidate.allocate_entity_id();
            let text_id = candidate.allocate_entity_id();
            entities.push(circle(circle_id, layout, x, y, radius));
            entities.push(centered_text(text_id, layout, x, y, label));
        }
        BalloonShape::CircularSplitLine => {
            let circle_id = candidate.allocate_entity_id();
            let line_id = candidate.allocate_entity_id();
            let text_id = candidate.allocate_entity_id();
            entities.push(circle(circle_id, layout, x, y, radius));
            entities.push(line(line_id, layout, (x - radius, y), (x + radius, y)));
            entities.push(centered_text(text_id, layout, x, y, label));
        }
        BalloonShape::SquareSplitLine => {
            push_square_split_line(candidate, layout, entities, x, y, radius, SYMBOL_ORDER);
            let text_id = candidate.allocate_entity_id();
            entities.push(centered_text(text_id, layout, x, y, label));
        }
        BalloonShape::None => {
            let text_id = candidate.allocate_entity_id();
            entities.push(centered_text(text_id, layout, x, y, label));
        }
        BalloonShape::Underline => {
            let line_id = candidate.allocate_entity_id();
            let text_id = candidate.allocate_entity_id();
            let (half_w, half_h) = text_box_half_extents(item);
            entities.push(line(
                line_id,
                layout,
                (x - half_w, y - half_h),
                (x + half_w, y - half_h),
            ));
            entities.push(centered_text(text_id, layout, x, y, label));
        }
        BalloonShape::SquareCircleInspection => {
            push_balloon_polygon(
                candidate,
                layout,
                entities,
                shape,
                x,
                y,
                radius,
                SYMBOL_ORDER,
            );
            let circle_id = candidate.allocate_entity_id();
            let text_id = candidate.allocate_entity_id();
            let half = radius / std::f64::consts::SQRT_2;
            entities.push(circle(circle_id, layout, x, y, half));
            entities.push(centered_text(text_id, layout, x, y, label));
        }
        shape => {
            push_balloon_polygon(
                candidate,
                layout,
                entities,
                shape,
                x,
                y,
                radius,
                SYMBOL_ORDER,
            );
            let text_id = candidate.allocate_entity_id();
            entities.push(centered_text(text_id, layout, x, y, label));
        }
    }
}

/// The exact point where the ray from `(x, y)` in the unit direction
/// `(ux, uy)` leaves the outline of `shape`.
pub(crate) fn balloon_rim(
    shape: BalloonShape,
    x: f64,
    y: f64,
    item: u32,
    ux: f64,
    uy: f64,
    radius: f64,
) -> (f64, f64) {
    if matches!(
        shape,
        BalloonShape::Flag | BalloonShape::FlagTriangle | BalloonShape::Box
    ) {
        return polygon_ray_rim(&outline_vertices(shape, x, y, radius), x, y, ux, uy);
    }
    if matches!(shape, BalloonShape::None | BalloonShape::Underline) {
        return polygon_ray_rim(&text_box_vertices(x, y, item), x, y, ux, uy);
    }
    let reach = match shape {
        BalloonShape::Circle | BalloonShape::CircularSplitLine => radius,
        BalloonShape::SquareCircleInspection => radius / std::f64::consts::SQRT_2,
        BalloonShape::Flag
        | BalloonShape::FlagTriangle
        | BalloonShape::Box
        | BalloonShape::None
        | BalloonShape::Underline => unreachable!(),
        _ => {
            let sides = match shape {
                BalloonShape::Square | BalloonShape::SquareSplitLine => 4.0,
                BalloonShape::Triangle => 3.0,
                BalloonShape::Hexagon => 6.0,
                BalloonShape::Diamond => 4.0,
                BalloonShape::Pentagon => 5.0,
                BalloonShape::Circle
                | BalloonShape::Flag
                | BalloonShape::FlagTriangle
                | BalloonShape::CircularSplitLine
                | BalloonShape::Box
                | BalloonShape::None
                | BalloonShape::Underline
                | BalloonShape::SquareCircleInspection => unreachable!(),
            };
            let vertex_offset = match shape {
                BalloonShape::Square | BalloonShape::SquareSplitLine => std::f64::consts::FRAC_PI_4,
                BalloonShape::Triangle => std::f64::consts::FRAC_PI_2,
                BalloonShape::Pentagon => std::f64::consts::FRAC_PI_2,
                BalloonShape::Hexagon
                | BalloonShape::Diamond
                | BalloonShape::Circle
                | BalloonShape::Flag
                | BalloonShape::FlagTriangle
                | BalloonShape::CircularSplitLine
                | BalloonShape::Box
                | BalloonShape::None
                | BalloonShape::Underline
                | BalloonShape::SquareCircleInspection => 0.0,
            };
            let step = std::f64::consts::TAU / sides;
            let theta = uy.atan2(ux);
            // Edge normals sit at `vertex_offset + (2k + 1)·π/n`, i.e.
            // `vertex_offset + step/2 + k·step`; pick the nearest one.
            let nearest = ((theta - vertex_offset - step / 2.0) / step).round();
            let normal = vertex_offset + step / 2.0 + nearest * step;
            let delta = wrap_angle(theta - normal);
            radius * (std::f64::consts::PI / sides).cos() / delta.cos()
        }
    };
    (x + reach * ux, y + reach * uy)
}

/// The nearest positive intersection of the ray `(x, y) + t·(ux, uy)` with
/// the closed outline through `vertices` (in order, wrapping from the last
/// vertex to the first). The ray is tested against every edge; the smallest
/// positive `t` wins, so a ray through a concave notch still stops at the
/// outline.
fn polygon_ray_rim(vertices: &[(f64, f64)], x: f64, y: f64, ux: f64, uy: f64) -> (f64, f64) {
    const EPSILON: f64 = 1e-12;
    let mut best: Option<f64> = None;
    for (index, &(ax, ay)) in vertices.iter().enumerate() {
        let (bx, by) = vertices[(index + 1) % vertices.len()];
        let ex = bx - ax;
        let ey = by - ay;
        let denom = ux * ey - uy * ex;
        if denom.abs() < EPSILON {
            continue;
        }
        let dx = ax - x;
        let dy = ay - y;
        let t = (dx * ey - dy * ex) / denom;
        let s = (dx * uy - dy * ux) / denom;
        if t > EPSILON
            && (-EPSILON..=1.0 + EPSILON).contains(&s)
            && best.is_none_or(|current| t < current)
        {
            best = Some(t);
        }
    }
    let t = best.expect("the ray from the centre meets the closed balloon outline");
    (x + t * ux, y + t * uy)
}

/// Validate the leader target and return the outline rim for its direction.
pub(crate) fn balloon_leader_rim(
    shape: BalloonShape,
    x: f64,
    y: f64,
    item: u32,
    tx: f64,
    ty: f64,
    radius: f64,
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
    let rim = balloon_rim(shape, x, y, item, ux, uy, radius);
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
    radius: f64,
) -> String {
    let radius = display_radius(radius);
    let height = SYMBOL_TEXT_HEIGHT;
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
        (BalloonShape::None, Some([tx, ty])) => format!(
            "BALLOON: wrote item {item} as a {height} mm paper none text at ({x} , {y}) \
             with a leader line and V arrow to ({tx} , {ty}); associative BOM links and \
             a symbol library are NOT IMPLEMENTED"
        ),
        (BalloonShape::None, None) => format!(
            "BALLOON: wrote item {item} as a {height} mm paper none text at ({x} , {y}); \
             leaders, associative BOM links and a symbol library are NOT IMPLEMENTED"
        ),
        (BalloonShape::Underline, Some([tx, ty])) => format!(
            "BALLOON: wrote item {item} as a {height} mm paper underline text and its \
             underline at ({x} , {y}) with a leader line and V arrow to ({tx} , {ty}); \
             associative BOM links and a symbol library are NOT IMPLEMENTED"
        ),
        (BalloonShape::Underline, None) => format!(
            "BALLOON: wrote item {item} as a {height} mm paper underline text and its \
             underline at ({x} , {y}); leaders, associative BOM links and a symbol \
             library are NOT IMPLEMENTED"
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

/// Format the outline radius for the diagnostic text, dropping binary
/// floating-point noise (`SIZE TIGHT` gives 3.0999… → `3.1`; 5.0 stays `5`).
fn display_radius(radius: f64) -> String {
    ((radius * 1e9).round() / 1e9).to_string()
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
