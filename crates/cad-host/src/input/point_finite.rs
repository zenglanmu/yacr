
/// Whether a world point is finite (no `NaN`, no infinity).
fn is_point_finite(point: Point3) -> bool {
    point.x.is_finite() && point.y.is_finite() && point.z.is_finite()
}
