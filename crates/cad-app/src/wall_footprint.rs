
/// The four footprint corners of a straight wall, in traversal order.
pub(crate) fn wall_footprint(start: Point3, end: Point3, thickness: f64) -> Vec<BrepCurve> {
    let dx = end.x - start.x;
    let dy = end.y - start.y;
    let length = (dx * dx + dy * dy).sqrt();
    let (nx, ny) = if length > 0.0 {
        (
            -dy / length * thickness * 0.5,
            dx / length * thickness * 0.5,
        )
    } else {
        (0.0, 0.0)
    };
    let corner = |base: Point3, sx: f64, sy: f64| Point3 {
        x: base.x + sx,
        y: base.y + sy,
        z: base.z,
    };
    let a = corner(start, nx, ny);
    let b = corner(end, nx, ny);
    let c = corner(end, -nx, -ny);
    let d = corner(start, -nx, -ny);
    vec![
        BrepCurve::Line { start: a, end: b },
        BrepCurve::Line { start: b, end: c },
        BrepCurve::Line { start: c, end: d },
        BrepCurve::Line { start: d, end: a },
    ]
}

fn curve_name(curve: &BrepCurve) -> &'static str {
    match curve {
        BrepCurve::Line { .. } => "a line",
        BrepCurve::Circle { .. } => "a circle",
        BrepCurve::Arc { .. } => "an arc",
        BrepCurve::Unsupported { .. } => "an unsupported curve",
    }
}
