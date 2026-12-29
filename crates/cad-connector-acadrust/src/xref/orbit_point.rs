
fn orbit_point(center: Point3, radius: f64, u: Vec3, v: Vec3, angle: f64) -> Point3 {
    let (sin, cos) = angle.sin_cos();
    Point3 {
        x: center.x + radius * (cos * u[0] + sin * v[0]),
        y: center.y + radius * (cos * u[1] + sin * v[1]),
        z: center.z + radius * (cos * u[2] + sin * v[2]),
    }
}

fn finite_point(point: Point3) -> bool {
    point.x.is_finite() && point.y.is_finite() && point.z.is_finite()
}

fn distance_squared(a: Point3, b: Point3) -> f64 {
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    let dz = b.z - a.z;
    dx * dx + dy * dy + dz * dz
}

fn round_preview(value: f64) -> f64 {
    let rounded = (value * XREF_PREVIEW_NUMBER_SCALE).round() / XREF_PREVIEW_NUMBER_SCALE;
    if rounded == 0.0 {
        0.0
    } else {
        rounded
    }
}
