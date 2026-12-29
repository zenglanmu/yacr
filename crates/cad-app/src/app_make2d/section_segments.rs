
/// Intersection segments between triangles and the cut plane.
pub(crate) fn section_segments(
    triangles: &[[Point3; 3]],
    axes: &ViewAxes,
    cut_depth: f64,
    tolerance: f64,
) -> Vec<Segment> {
    let mut segments = Vec::new();
    for triangle in triangles {
        let depths = [
            axes.depth(triangle[0]) - cut_depth,
            axes.depth(triangle[1]) - cut_depth,
            axes.depth(triangle[2]) - cut_depth,
        ];
        if depths.iter().all(|depth| depth.abs() <= tolerance) {
            continue;
        }
        if depths.iter().all(|depth| *depth > tolerance)
            || depths.iter().all(|depth| *depth < -tolerance)
        {
            continue;
        }
        let mut points: Vec<Point3> = Vec::with_capacity(3);
        for (index, next) in [(0, 1), (1, 2), (2, 0)] {
            let (a, b) = (triangle[index], triangle[next]);
            let (da, db) = (depths[index], depths[next]);
            let straddles = (da <= 0.0 && db >= 0.0) || (da >= 0.0 && db <= 0.0);
            if straddles && (db - da).abs() > f64::EPSILON {
                let t = (-da / (db - da)).clamp(0.0, 1.0);
                let point = lerp(a, b, t);
                if points
                    .iter()
                    .all(|existing| length(sub(*existing, point)) > tolerance)
                {
                    points.push(point);
                }
            }
        }
        if points.len() == 2 {
            segments.push((points[0], points[1]));
        }
    }
    segments
}
