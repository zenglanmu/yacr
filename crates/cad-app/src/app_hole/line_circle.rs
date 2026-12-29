
/// Intersection points of the closed segment `start..end` with a full circle
/// or arc (the analytic branch of [`line_circle_intersects`]).
fn line_circle_points(start: [f64; 2], end: [f64; 2], edge: &Edge2d) -> Vec<[f64; 2]> {
    let mut points = Vec::new();
    let Some((center, radius)) = circular_parts(edge) else {
        return points;
    };
    let direction = [end[0] - start[0], end[1] - start[1]];
    let length_squared = direction[0] * direction[0] + direction[1] * direction[1];
    if length_squared <= INTERSECT_EPSILON * INTERSECT_EPSILON {
        if point_on_circle_edge(start, edge) {
            points.push(start);
        }
        return points;
    }
    let length = length_squared.sqrt();
    let offset = [center[0] - start[0], center[1] - start[1]];
    let foot = (offset[0] * direction[0] + offset[1] * direction[1]) / length_squared;
    let distance = (offset[0] * direction[1] - offset[1] * direction[0]).abs() / length;
    if distance > radius + INTERSECT_EPSILON {
        return points;
    }
    let half = (radius * radius - distance * distance).max(0.0).sqrt();
    let parameter_tolerance = INTERSECT_EPSILON / length;
    for sign in [-1.0, 1.0] {
        let t = foot + sign * half / length;
        if !(-parameter_tolerance..=1.0 + parameter_tolerance).contains(&t) {
            continue;
        }
        let point = [start[0] + t * direction[0], start[1] + t * direction[1]];
        if point_on_circle_edge(point, edge) {
            push_unique(&mut points, point);
        }
    }
    points
}

/// Intersection points of two full circles or arcs (the analytic branch of
/// [`circle_circle_intersects`]). Coincident circles are handled by
/// [`coincident_circles_overlap_beyond`].
fn circle_circle_points(first: &Edge2d, second: &Edge2d) -> Vec<[f64; 2]> {
    let mut points = Vec::new();
    let (Some((center_a, radius_a)), Some((center_b, radius_b))) =
        (circular_parts(first), circular_parts(second))
    else {
        return points;
    };
    let delta = [center_b[0] - center_a[0], center_b[1] - center_a[1]];
    let distance = (delta[0] * delta[0] + delta[1] * delta[1]).sqrt();
    if distance > radius_a + radius_b + INTERSECT_EPSILON {
        return points;
    }
    if distance < (radius_a - radius_b).abs() - INTERSECT_EPSILON {
        return points;
    }
    if distance <= INTERSECT_EPSILON {
        return points;
    }
    let along =
        (radius_a * radius_a - radius_b * radius_b + distance * distance) / (2.0 * distance);
    let height_squared = radius_a * radius_a - along * along;
    let unit = [delta[0] / distance, delta[1] / distance];
    let base = [center_a[0] + along * unit[0], center_a[1] + along * unit[1]];
    if height_squared <= 0.0 {
        // Within `INTERSECT_EPSILON` of a tangency: the tangency point counts
        // when it lies in both angular spans (always true for a full circle).
        if point_in_arc_span(base, first) && point_in_arc_span(base, second) {
            points.push(base);
        }
        return points;
    }
    let height = height_squared.sqrt();
    let offset = [-unit[1] * height, unit[0] * height];
    for point in [
        [base[0] + offset[0], base[1] + offset[1]],
        [base[0] - offset[0], base[1] - offset[1]],
    ] {
        if point_on_circle_edge(point, first) && point_on_circle_edge(point, second) {
            push_unique(&mut points, point);
        }
    }
    points
}

/// Whether the angle `theta` lies strictly inside the arc's open span (not
/// within the angular tolerance of either endpoint).
fn angle_strictly_in_arc_span(
    start_angle: f64,
    direction: f64,
    sweep: f64,
    radius: f64,
    theta: f64,
) -> bool {
    let angle_eps = INTERSECT_EPSILON / radius.max(INTERSECT_EPSILON);
    let travel = if direction >= 0.0 {
        (theta - start_angle).rem_euclid(std::f64::consts::TAU)
    } else {
        (start_angle - theta).rem_euclid(std::f64::consts::TAU)
    };
    travel.is_finite() && travel > angle_eps && travel < sweep - angle_eps
}

/// Whether two coincident circles/arcs overlap along a positive-length arc (an
/// intersection beyond isolated points): a full circle overlaps anything on
/// its circle; two arcs overlap when an endpoint of one lies strictly inside
/// the other's span, or (identical spans) the midpoint of one lies inside the
/// other. Returns `false` when the two circles are not coincident.
fn coincident_circles_overlap_beyond(first: &Edge2d, second: &Edge2d) -> bool {
    let (Some((center_a, radius_a)), Some((center_b, radius_b))) =
        (circular_parts(first), circular_parts(second))
    else {
        return false;
    };
    if point_distance(center_a, center_b) > INTERSECT_EPSILON
        || (radius_a - radius_b).abs() > INTERSECT_EPSILON
    {
        return false;
    }
    if matches!(first, Edge2d::FullCircle { .. }) || matches!(second, Edge2d::FullCircle { .. }) {
        return true;
    }
    let (
        Edge2d::Arc {
            center: first_center,
            radius: first_radius,
            start_angle: first_start,
            direction: first_direction,
            sweep: first_sweep,
            start: first_start_point,
            end: first_end_point,
        },
        Edge2d::Arc {
            start_angle: second_start,
            direction: second_direction,
            sweep: second_sweep,
            start: second_start_point,
            end: second_end_point,
            ..
        },
    ) = (first, second)
    else {
        return false;
    };
    let first_center = *first_center;
    let first_radius = *first_radius;
    let first_start = *first_start;
    let first_direction = *first_direction;
    let first_sweep = *first_sweep;
    let first_start_point = *first_start_point;
    let first_end_point = *first_end_point;
    let second_start = *second_start;
    let second_direction = *second_direction;
    let second_sweep = *second_sweep;
    let second_start_point = *second_start_point;
    let second_end_point = *second_end_point;
    let theta_about =
        |point: [f64; 2]| (point[1] - first_center[1]).atan2(point[0] - first_center[0]);
    let endpoint_strictly_inside = |point: [f64; 2], start: f64, direction: f64, sweep: f64| {
        angle_strictly_in_arc_span(start, direction, sweep, first_radius, theta_about(point))
    };
    if endpoint_strictly_inside(
        first_start_point,
        second_start,
        second_direction,
        second_sweep,
    ) || endpoint_strictly_inside(
        first_end_point,
        second_start,
        second_direction,
        second_sweep,
    ) || endpoint_strictly_inside(
        second_start_point,
        first_start,
        first_direction,
        first_sweep,
    ) || endpoint_strictly_inside(second_end_point, first_start, first_direction, first_sweep)
    {
        return true;
    }
    let first_midpoint = first_start + first_direction * first_sweep / 2.0;
    let second_midpoint = second_start + second_direction * second_sweep / 2.0;
    angle_strictly_in_arc_span(
        second_start,
        second_direction,
        second_sweep,
        first_radius,
        first_midpoint,
    ) || angle_strictly_in_arc_span(
        first_start,
        first_direction,
        first_sweep,
        first_radius,
        second_midpoint,
    )
}

/// Analytic intersection points of one pair of edges (without the endpoint
/// cover).
fn analytic_intersection_points(first: &Edge2d, second: &Edge2d) -> Vec<[f64; 2]> {
    match (first, second) {
        (
            Edge2d::Line {
                start: first_start,
                end: first_end,
            },
            Edge2d::Line {
                start: second_start,
                end: second_end,
            },
        ) => segment_segment_points(*first_start, *first_end, *second_start, *second_end),
        (Edge2d::Line { start, end }, second) => line_circle_points(*start, *end, second),
        (first, Edge2d::Line { start, end }) => line_circle_points(*start, *end, first),
        (first, second) => circle_circle_points(first, second),
    }
}

/// The endpoints of both edges that coincide within `INTERSECT_EPSILON`: the
/// legal meeting points of two adjacent edges. A full circle has none.
fn common_endpoints(first: &Edge2d, second: &Edge2d) -> Vec<[f64; 2]> {
    let mut allowed = Vec::new();
    let (Some((first_start, first_end)), Some((second_start, second_end))) =
        (edge_endpoints(first), edge_endpoints(second))
    else {
        return allowed;
    };
    for a in [first_start, first_end] {
        for b in [second_start, second_end] {
            if point_distance(a, b) <= INTERSECT_EPSILON {
                push_unique(&mut allowed, a);
            }
        }
    }
    allowed
}

/// Whether two adjacent edges intersect anywhere other than their common
/// endpoints `allowed`: a second line–arc or arc–arc crossing, an endpoint of
/// one curve lying on the other's interior, a collinear overlap/fold-back, or
/// positive-length overlap of arcs on one circle.
fn edges_intersect_away_from(first: &Edge2d, second: &Edge2d, allowed: &[[f64; 2]]) -> bool {
    let outside = |point: [f64; 2]| {
        allowed
            .iter()
            .all(|allowed| point_distance(point, *allowed) > INTERSECT_EPSILON)
    };
    if let Some((first_start, first_end)) = edge_endpoints(first) {
        for endpoint in [first_start, first_end] {
            if point_on_edge(endpoint, second) && outside(endpoint) {
                return true;
            }
        }
    }
    if let Some((second_start, second_end)) = edge_endpoints(second) {
        for endpoint in [second_start, second_end] {
            if point_on_edge(endpoint, first) && outside(endpoint) {
                return true;
            }
        }
    }
    analytic_intersection_points(first, second)
        .into_iter()
        .any(outside)
        || coincident_circles_overlap_beyond(first, second)
}

/// Whether one loop's true curves self-intersect in the face frame.
///
/// `Some(true)` when two non-adjacent edges intersect (the same closed-curve
/// predicate as [`exact_rings_intersect`]: crossing, endpoint touch,
/// T-junction, collinear overlap, tangency, coincident circle arcs) or two
/// adjacent edges intersect anywhere beyond their common endpoint(s).
/// `Some(false)` when every pair is disjoint or only meets legally and the
/// loop has at least two edges, and for a single-edge loop (a full circle, a
/// proper arc or a line). `None` when the loop is empty or any edge has no
/// exact 2D line/circle/arc description (the caller then falls back to the
/// sampled `ring_is_simple`).
pub(crate) fn exact_ring_self_intersects(loop_: &BrepLoop, frame: &FaceFrame) -> Option<bool> {
    if loop_.edges.is_empty() {
        return None;
    }
    let mut shapes = Vec::with_capacity(loop_.edges.len());
    for curve in &loop_.edges {
        shapes.push(edge_to_2d(curve, *frame)?);
    }
    let count = shapes.len();
    if count == 1 {
        // A full circle and every proper arc (`arc_angles` keeps the sweep in
        // `(0, 2π)`, and rejects a full turn as `NotProper`) are simple.
        return Some(matches!(
            &shapes[0],
            Edge2d::Arc { sweep, .. } if *sweep > std::f64::consts::TAU + INTERSECT_EPSILON
        ));
    }
    for first in 0..count {
        for second in (first + 1)..count {
            let adjacent = second == first + 1 || (first == 0 && second == count - 1);
            if adjacent {
                let allowed = common_endpoints(&shapes[first], &shapes[second]);
                let intersects = if allowed.is_empty() {
                    edges_intersect(&shapes[first], &shapes[second])
                } else {
                    edges_intersect_away_from(&shapes[first], &shapes[second], &allowed)
                };
                if intersects {
                    return Some(true);
                }
            } else if edges_intersect(&shapes[first], &shapes[second]) {
                return Some(true);
            }
        }
    }
    Some(false)
}
