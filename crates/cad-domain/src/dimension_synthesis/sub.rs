#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn sub(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x - b.x,
        y: a.y - b.y,
        z: a.z - b.z,
    }
}
pub(crate) fn add(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x + b.x,
        y: a.y + b.y,
        z: a.z + b.z,
    }
}
pub(crate) fn scale(a: Point3, s: f64) -> Point3 {
    Point3 {
        x: a.x * s,
        y: a.y * s,
        z: a.z * s,
    }
}
pub(crate) fn dot(a: Point3, b: Point3) -> f64 {
    a.x * b.x + a.y * b.y + a.z * b.z
}
pub(crate) fn length(a: Point3) -> f64 {
    a.x.hypot(a.y).hypot(a.z)
}
pub(crate) fn distance(a: Point3, b: Point3) -> f64 {
    length(sub(a, b))
}
pub(crate) fn normalize(a: Point3) -> Point3 {
    let len = length(a);
    if len < 1e-12 {
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        }
    } else {
        scale(a, 1.0 / len)
    }
}
pub(crate) fn is_finite_point(p: Point3) -> bool {
    p.x.is_finite() && p.y.is_finite() && p.z.is_finite()
}

// ---------------------------------------------------------------------------
// Synthesis (moved verbatim from cad-connector-acadrust::dimension).
// ---------------------------------------------------------------------------
/// Geometry derived from one dimension, before the text primitive is attached.
///
/// Named `SynthesizedDimension` to keep it distinct from the entity type
/// [`DimensionGeometry`] (ADR 0017 A.7).
#[derive(Debug)]
pub struct SynthesizedDimension {
    pub children: Vec<SemanticGeometry>,
    pub measurement: f64,
    /// Default text anchor when the entity has no explicit middle point.
    pub text_position: Point3,
    /// Default text rotation when the entity has no explicit rotation.
    pub text_rotation: f64,
}
pub fn perpendicular(v: Point3) -> Point3 {
    Point3 {
        x: -v.y,
        y: v.x,
        z: 0.0,
    }
}
pub fn project_onto_line(origin: Point3, direction: Point3, point: Point3) -> Point3 {
    let t = dot(sub(point, origin), direction);
    add(origin, scale(direction, t))
}
/// A non-degenerate segment as a `Line`, or `None` when the endpoints coincide.
pub fn line_between(start: Point3, end: Point3) -> Option<SemanticGeometry> {
    (distance(start, end) > 1e-9).then_some(SemanticGeometry::Line { start, end })
}
/// A solid arrowhead: `tip` is the point, `outward` the direction it points.
pub fn arrowhead(tip: Point3, outward: Point3, size: f64) -> SemanticGeometry {
    let outward = normalize(outward);
    let base_center = sub(tip, scale(outward, size));
    let side = scale(perpendicular(outward), size / 6.0);
    let corner_a = add(base_center, side);
    let corner_b = sub(base_center, side);
    SemanticGeometry::Mesh(Mesh {
        vertices: vec![tip, corner_a, corner_b],
        triangles: vec![[0, 1, 2]],
        normals: Vec::new(),
        face_sources: Vec::new(),
        colors: Vec::new(),
        // A synthesized arrowhead is an untextured display primitive.
        uvs: Vec::new(),
        texture: None,
        pbr: None,
    })
}
/// Rotate a text angle into the readable range `(-90°, 90°]`.
pub fn readable_angle(mut angle: f64) -> f64 {
    use std::f64::consts::PI;
    while angle > PI / 2.0 {
        angle -= PI;
    }
    while angle <= -PI / 2.0 {
        angle += PI;
    }
    angle
}
/// Build the linear/aligned dimension geometry (no text).
pub fn linear_synthesis(
    first: Point3,
    second: Point3,
    definition: Point3,
    direction: Point3,
    style: &DimensionStyleValues,
) -> Option<SynthesizedDimension> {
    if !is_finite_point(first)
        || !is_finite_point(second)
        || !is_finite_point(definition)
        || !is_finite_point(direction)
        || length(direction) < 1e-9
    {
        return None;
    }
    let direction = normalize(direction);
    let normal = perpendicular(direction);
    let q1 = project_onto_line(definition, direction, first);
    let q2 = project_onto_line(definition, direction, second);
    let mut children = Vec::new();
    // DIMSE1/DIMSE2 suppress the first/second extension line. The first line is
    // the one from `first` (the first defining point); "suppress" removes the
    // whole extension line, not just part of it.
    for (index, (point, foot)) in [(first, q1), (second, q2)].into_iter().enumerate() {
        let suppressed = match index {
            0 => style.suppress_ext1,
            _ => style.suppress_ext2,
        };
        if suppressed {
            continue;
        }
        let v = sub(foot, point);
        let len = length(v);
        if len > 1e-9 {
            let u = scale(v, 1.0 / len);
            let start = add(point, scale(u, style.ext_offset));
            let end = add(foot, scale(u, style.ext_beyond));
            if let Some(line) = line_between(start, end) {
                children.push(line);
            }
        }
    }
    let mid = scale(add(q1, q2), 0.5);
    // DIMSD1/DIMSD2 suppress the first/second dimension-line segment and its
    // arrow. With neither suppressed the line is one segment (unchanged from
    // P5a); with one suppressed only the other half is drawn, split at the text
    // midpoint (an approximation of AutoCAD's text-gap break, declared).
    match (style.suppress_dim1, style.suppress_dim2) {
        (false, false) => {
            if let Some(line) = line_between(q1, q2) {
                children.push(line);
            }
        }
        (true, false) => {
            if let Some(line) = line_between(mid, q2) {
                children.push(line);
            }
        }
        (false, true) => {
            if let Some(line) = line_between(q1, mid) {
                children.push(line);
            }
        }
        (true, true) => {}
    }
    if style.arrow_size > 1e-9 {
        if !style.suppress_dim1 {
            children.push(arrowhead(q1, scale(direction, -1.0), style.arrow_size));
        }
        if !style.suppress_dim2 {
            children.push(arrowhead(q2, direction, style.arrow_size));
        }
    }
    // Text sits on the side the dimension line is offset toward. DIMTAD picks
    // the vertical placement and DIMTVP the signed offset used when it is 0.
    let measured_mid = scale(add(first, second), 0.5);
    let mut side = dot(sub(measured_mid, mid), normal);
    if side.abs() < 1e-9 {
        side = 1.0;
    } else {
        side = side.signum();
    }
    let text_position = add(mid, scale(normal, text_offset(style, side)));
    let text_rotation = readable_angle(direction.y.atan2(direction.x));
    let measurement = dot(sub(second, first), direction).abs();
    Some(SynthesizedDimension {
        children,
        measurement,
        text_position,
        text_rotation,
    })
}
/// The signed offset of the measurement text from the dimension line, along the
/// dimension line's normal (`+` is the text's "up"), for `DIMTAD`/`DIMTVP`.
///
/// `side` is `+1` when the measured geometry is on the `+normal` side of the
/// dimension line and `-1` otherwise; it is what `DIMTAD = 2` (far side) flips.
///
/// - `0` centred: `DIMTVP * text_height` (signed by `DIMTVP`; `0` sits on the
///   line);
/// - `1` above: `DIMGAP + text_height/2` above the line;
/// - `2` outside (far side): the same distance but on the side away from the
///   measured points;
/// - `3` JIS: the vertical placement equals `1`; the JIS-specific horizontal
///   placement and text-fit rules are **not** modelled (declared);
/// - `4` below: the same distance below the line;
/// - any other code: treated as `1` (declared).
pub(crate) fn text_offset(style: &DimensionStyleValues, side: f64) -> f64 {
    let above = style.text_gap + style.text_height * 0.5;
    match style.text_vertical {
        0 => style.text_vertical_position * style.text_height,
        2 => -side * above,
        // 3 (JIS): the vertical placement equals "above"; the JIS-specific
        // horizontal placement and text-fit rules are not modelled (declared).
        3 => above,
        4 => -above,
        // 1 (above) and any unknown code.
        _ => above,
    }
}
/// Build a radius/diameter leader with arrow(s) (no text).
///
/// `from` is the DXF group-10 slot — the circle centre for a radius dimension,
/// the **opposite chord point** for a diameter dimension (ADR 0017 A.3) — and
/// `to` is group 15, a point on the circle. `center` is the true circle centre:
/// the `DIMCEN` mark is drawn there and the centre-line reach is measured from
/// it. For a radius dimension `center == from`; for a diameter dimension it is
/// the midpoint of `from..to`.
pub fn radial_synthesis(
    from: Point3,
    to: Point3,
    center: Point3,
    two_arrows: bool,
    style: &DimensionStyleValues,
) -> Option<SynthesizedDimension> {
    if !is_finite_point(from) || !is_finite_point(to) || !is_finite_point(center) {
        return None;
    }
    let v = sub(to, from);
    let len = length(v);
    if len < 1e-9 {
        return None;
    }
    let u = scale(v, 1.0 / len);
    let mut children = Vec::new();
    if let Some(line) = line_between(from, to) {
        children.push(line);
    }
    // DIMCEN: a centre mark (> 0) or centre line (< 0) at the circle centre,
    // aligned with the dimension's own axes. The cross arms are `|DIMCEN|` long;
    // a centre line extends to `radius + |DIMCEN|` so it reaches past the circle.
    // The reach is relative to the **radius**, not the leader length, so a
    // diameter dimension (whose leader is the full diameter) uses half of it.
    if style.center_mark.is_finite() && style.center_mark != 0.0 {
        let arm = style.center_mark.abs();
        let radius = distance(center, to);
        let reach = if style.center_mark > 0.0 {
            arm
        } else {
            radius + arm
        };
        let cross = perpendicular(u);
        for axis in [u, cross] {
            if let Some(line) = line_between(
                sub(center, scale(axis, reach)),
                add(center, scale(axis, reach)),
            ) {
                children.push(line);
            }
        }
    }
    if style.arrow_size > 1e-9 {
        children.push(arrowhead(to, u, style.arrow_size));
        if two_arrows {
            children.push(arrowhead(from, scale(u, -1.0), style.arrow_size));
        }
    }
    Some(SynthesizedDimension {
        children,
        measurement: len,
        text_position: scale(add(from, to), 0.5),
        text_rotation: readable_angle(u.y.atan2(u.x)),
    })
}
/// Angular dimension (three-point form): an arc between the two rays
/// `vertex -> point1` and `vertex -> point2`, with extension lines, tangential
/// arrows and the angle text.
///
/// The **arc location** (`arc_point`, DXF group 10 for a three-point angular
/// dimension) selects which of the two angles the two rays bound is dimensioned
/// (ADR 0017 U-1: Autodesk does not document the exact rule, so this is our
/// declared reading): the sector that contains `arc_point` is measured, so a
/// point on the reflex side yields the reflex angle. A selector exactly on one
/// of the rays is treated as belonging to the counter-clockwise sector from that
/// ray (the same boundary convention as [`angular_lines_synthesis`]).
pub fn angular_synthesis(
    vertex: Point3,
    point1: Point3,
    point2: Point3,
    arc_point: Point3,
    normal: Point3,
    style: &DimensionStyleValues,
) -> Option<SynthesizedDimension> {
    angular_synthesis_rays(
        vertex,
        sub(point1, vertex),
        sub(point2, vertex),
        point1,
        point2,
        arc_point,
        normal,
        style,
    )
}
