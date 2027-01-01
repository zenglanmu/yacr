/// Stitch the `LINE`/`ARC` edges into closed loops, preserving selection order.
///
/// `gap_tolerance` is the session `HPGAPTOL` value mirrored by the app layer:
/// when `> 0`, free endpoints (degree-one nodes) within it are paired by the
/// same greedy nearest-gap rule the HATCH creation path uses (`gap_bridge.rs`
/// in `cad-app`); each accepted pair becomes one extra straight edge (index
/// `source_edges + k`, bulge `0`, no source shape). A bridge index is therefore
/// `>= edge_shape.len()` in `loop_from_path`. `0.0` adds no bridge, keeping the
/// old no-bridge behaviour.
fn stitch_edges(edges: &[StitchEdge], gap_tolerance: f64) -> Option<Vec<StitchedLoop>> {
    if edges.is_empty() {
        return None;
    }
    let mut nodes: Vec<Point3> = Vec::new();
    let mut ends: Vec<(usize, usize)> = Vec::with_capacity(edges.len());
    for edge in edges {
        let start = node_index(&mut nodes, edge.start);
        let end = node_index(&mut nodes, edge.end);
        ends.push((start, end));
    }
    let mut degree = vec![0usize; nodes.len()];
    for (start, end) in &ends {
        degree[*start] += 1;
        degree[*end] += 1;
    }
    if degree.iter().any(|count| *count > 2) {
        return None;
    }
    let bridges = bridge_free_endpoints(&nodes, &ends, gap_tolerance);
    for (from, to) in bridges {
        ends.push((from, to));
    }
    let mut incident: Vec<Vec<(usize, bool)>> = vec![Vec::new(); nodes.len()];
    for (index, (start, end)) in ends.iter().enumerate() {
        incident[*start].push((index, true));
        incident[*end].push((index, false));
    }
    let mut used = vec![false; ends.len()];
    let mut loops = Vec::new();
    for seed in 0..edges.len() {
        if used[seed] {
            continue;
        }
        let (segments, closed) = walk_component(seed, &ends, &incident, &mut used);
        if !closed {
            return None;
        }
        let points = segments
            .iter()
            .map(|segment| {
                let (start, end) = ends[segment.edge];
                nodes[if segment.reversed { end } else { start }]
            })
            .collect();
        loops.push(StitchedLoop { points, segments });
    }
    Some(loops)
}

/// Pair free endpoints (degree-one nodes) into bridges under `gap_tolerance`.
///
/// Mirrors `cad-app`'s creation-path `gap_bridge::bridge_free_endpoints` rule
/// exactly: candidates are every unordered pair of free nodes with a gap
/// `> STITCH_TOLERANCE` and `<= gap_tolerance`, processed greedily from the
/// smallest gap up (ties by lower node index pair, ascending); a pair is
/// accepted when both endpoints are still free. `gap_tolerance <= 0.0` (or
/// non-finite) matches nothing.
fn bridge_free_endpoints(
    nodes: &[Point3],
    ends: &[(usize, usize)],
    gap_tolerance: f64,
) -> Vec<(usize, usize)> {
    if !gap_tolerance.is_finite() || gap_tolerance <= 0.0 {
        return Vec::new();
    }
    let mut degree = vec![0usize; nodes.len()];
    for (start, end) in ends {
        degree[*start] += 1;
        degree[*end] += 1;
    }
    let free: Vec<usize> = (0..nodes.len()).filter(|node| degree[*node] == 1).collect();
    let mut candidates: Vec<(f64, usize, usize)> = Vec::new();
    for (index, from) in free.iter().copied().enumerate() {
        for to in free.iter().copied().skip(index + 1) {
            let gap = length(sub(nodes[from], nodes[to]));
            if gap > STITCH_TOLERANCE && gap <= gap_tolerance {
                candidates.push((gap, from, to));
            }
        }
    }
    candidates.sort_by(|left, right| {
        left.0
            .total_cmp(&right.0)
            .then(left.1.cmp(&right.1))
            .then(left.2.cmp(&right.2))
    });
    let mut used = vec![false; nodes.len()];
    let mut bridges = Vec::new();
    for (_, from, to) in candidates {
        if used[from] || used[to] {
            continue;
        }
        used[from] = true;
        used[to] = true;
        bridges.push((from, to));
    }
    bridges
}

fn node_index(nodes: &mut Vec<Point3>, point: Point3) -> usize {
    for (index, existing) in nodes.iter().enumerate() {
        if length(sub(*existing, point)) <= STITCH_TOLERANCE {
            return index;
        }
    }
    nodes.push(point);
    nodes.len() - 1
}

fn walk_component(
    seed: usize,
    ends: &[(usize, usize)],
    incident: &[Vec<(usize, bool)>],
    used: &mut [bool],
) -> (Vec<StitchSegment>, bool) {
    used[seed] = true;
    let start_node = ends[seed].0;
    let mut segments = vec![StitchSegment {
        edge: seed,
        reversed: false,
    }];
    let mut node = ends[seed].1;
    let mut closed = false;
    loop {
        if node == start_node {
            closed = true;
            break;
        }
        let Some(&(edge, at_start)) = incident[node].iter().find(|(edge, _)| !used[*edge]) else {
            break;
        };
        used[edge] = true;
        segments.push(StitchSegment {
            edge,
            reversed: !at_start,
        });
        node = if at_start { ends[edge].1 } else { ends[edge].0 };
    }
    if !closed {
        let mut head = Vec::new();
        let mut node = start_node;
        while let Some(&(edge, at_start)) = incident[node].iter().find(|(edge, _)| !used[*edge]) {
            used[edge] = true;
            head.push(StitchSegment {
                edge,
                reversed: at_start,
            });
            node = if at_start { ends[edge].1 } else { ends[edge].0 };
        }
        head.reverse();
        head.extend(segments);
        segments = head;
    }
    (segments, closed)
}

/// Resolve the single hatch plane from the classified shapes and stitched
/// loops (same rule as the HATCH creation path).
fn resolve_plane(shapes: &[Shape], stitched: &[StitchedLoop]) -> Option<HatchPlane> {
    let first = shapes.first()?;

    let mut normal: Option<Point3> = None;
    for shape in shapes {
        let Some(declared) = shape.declared_normal() else {
            continue;
        };
        let unit = unit_vec(declared)?;
        match normal {
            None => normal = Some(unit),
            Some(existing) => {
                if dot(existing, unit) < 1.0 - 1e-9 {
                    return None;
                }
            }
        }
    }
    let normal = match normal {
        Some(normal) => normal,
        None => {
            let mut found = None;
            for shape in shapes {
                if let Shape::Polyline { points, .. } = shape {
                    found = Some(newell_normal(points)?);
                    break;
                }
            }
            if found.is_none() {
                if let Some(loop_) = stitched.first() {
                    found = Some(newell_normal(&loop_.points)?);
                }
            }
            found?
        }
    };
    let elevation = dot(first.reference_point(), normal);
    if !elevation.is_finite() {
        return None;
    }
    let plane = HatchPlane::new(normal, elevation);
    if !boundaries_on_plane(&plane, shapes, stitched) {
        return None;
    }
    Some(plane)
}

/// Whether every shape plane point and every stitched-loop vertex lies on
/// `plane` within the creation path's relative tolerance.
fn boundaries_on_plane(plane: &HatchPlane, shapes: &[Shape], stitched: &[StitchedLoop]) -> bool {
    let Some(normal) = unit_vec(plane.normal) else {
        return false;
    };
    if !plane.elevation.is_finite() {
        return false;
    }
    let magnitude = plane_magnitude(shapes, stitched);
    let tolerance = PLANE_TOLERANCE * (1.0 + magnitude);
    let on_plane = |point: Point3| (dot(point, normal) - plane.elevation).abs() <= tolerance;
    for shape in shapes {
        if !shape.plane_points().into_iter().all(on_plane) {
            return false;
        }
    }
    for loop_ in stitched {
        if !loop_.points.iter().all(|point| on_plane(*point)) {
            return false;
        }
    }
    true
}

fn plane_magnitude(shapes: &[Shape], stitched: &[StitchedLoop]) -> f64 {
    let mut magnitude = 0.0f64;
    for point in shapes.iter().flat_map(Shape::plane_points).chain(
        stitched
            .iter()
            .flat_map(|loop_| loop_.points.iter().copied()),
    ) {
        magnitude = magnitude
            .max(point.x.abs())
            .max(point.y.abs())
            .max(point.z.abs());
    }
    magnitude
}

fn newell_normal(points: &[Point3]) -> Option<Point3> {
    if points.len() < 3 {
        return None;
    }
    let mut normal = Point3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };
    for index in 0..points.len() {
        let a = points[index];
        let b = points[(index + 1) % points.len()];
        normal.x += (a.y - b.y) * (a.z + b.z);
        normal.y += (a.z - b.z) * (a.x + b.x);
        normal.z += (a.x - b.x) * (a.y + b.y);
    }
    let mut min = points[0];
    let mut max = points[0];
    for point in points {
        min.x = min.x.min(point.x);
        min.y = min.y.min(point.y);
        min.z = min.z.min(point.z);
        max.x = max.x.max(point.x);
        max.y = max.y.max(point.y);
        max.z = max.z.max(point.z);
    }
    let span = (max.x - min.x).hypot(max.y - min.y).hypot(max.z - min.z);
    let length = normal.x.hypot(normal.y).hypot(normal.z);
    if !length.is_finite() || !span.is_finite() || length <= 1e-12 * (span * span).max(1e-24) {
        return None;
    }
    if is_xy_parallel(points) {
        return Some(Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        });
    }
    unit_vec(normal)
}

fn is_xy_parallel(points: &[Point3]) -> bool {
    let Some(first) = points.first() else {
        return true;
    };
    let magnitude = points.iter().fold(1.0f64, |m, p| {
        m.max(p.x.abs()).max(p.y.abs()).max(p.z.abs())
    });
    points
        .iter()
        .all(|p| (p.z - first.z).abs() <= 1e-9 * magnitude)
}

/// Build the OCS-2D loop of one association path on `plane`.
fn loop_from_path(path: &PreparedPath, plane: &HatchPlane) -> Option<HatchLoop> {
    let to_2d = plane_projection(plane);
    let flags = HatchLoopFlags(HatchLoopFlags::POLYLINE);
    if path.is_stitch {
        let loop_ = path.stitched.first()?;
        // A two-edge loop (an arc plus its chord, or two arcs) has only two
        // vertices; the creation path splits one arc exactly in half so the
        // validator sees three. Mirror that rule here: the same circle, two
        // exact sub-arc bulges, never a sampled chord.
        let split_short = loop_.segments.len() < 3;
        let mut split_done = false;
        let mut points = Vec::with_capacity(loop_.segments.len() + 1);
        let mut bulges = Vec::with_capacity(loop_.segments.len() + 1);
        for (index, segment) in loop_.segments.iter().enumerate() {
            let start = loop_.points[index];
            points.push(to_2d(start));
            // An `HPGAPTOL` gap bridge (`segment.edge >= edge_shape.len()`) is a
            // straight segment between two formerly free endpoints: bulge `0`,
            // no source shape, so it is never a source entity.
            let Some(shape_index) = path.edge_shape.get(segment.edge) else {
                bulges.push(0.0);
                continue;
            };
            let shape = &path.shapes[*shape_index];
            let bulge = segment_bulge(shape, segment.reversed, plane)?;
            if split_short && !split_done {
                if let Shape::Arc {
                    center,
                    normal,
                    sweep,
                    start_point,
                    ..
                } = shape
                {
                    let traversed = if segment.reversed { -*sweep } else { *sweep };
                    let middle = arc_midpoint(*center, *normal, *sweep, *start_point)?;
                    let sub_bulge = (traversed / 8.0).tan();
                    bulges.push(sub_bulge);
                    points.push(to_2d(middle));
                    bulges.push(sub_bulge);
                    split_done = true;
                    continue;
                }
            }
            bulges.push(bulge);
        }
        return Some(HatchLoop::new(points, bulges, flags));
    }
    let shape = path.shapes.first()?;
    match shape {
        Shape::Circle { center, radius, .. } => {
            let center = to_2d(*center);
            let bulge = std::f64::consts::FRAC_PI_8.tan();
            let points = (0..4)
                .map(|index| {
                    let angle = index as f64 * std::f64::consts::FRAC_PI_2;
                    let (sin, cos) = angle.sin_cos();
                    [center[0] + radius * cos, center[1] + radius * sin]
                })
                .collect();
            Some(HatchLoop::new(points, vec![bulge; 4], flags))
        }
        Shape::Ellipse {
            center,
            normal,
            major_axis,
            ratio,
            start,
            sweep,
        } => {
            let major_unit = unit_vec(*major_axis)?;
            let normal_unit = unit_vec(*normal)?;
            let major_length = length(*major_axis);
            if !major_length.is_finite() || major_length <= 0.0 {
                return None;
            }
            let minor = scale(cross(normal_unit, major_unit), major_length * ratio.abs());
            let points = (0..ELLIPSE_SEGMENTS)
                .map(|index| {
                    let t = start + sweep * index as f64 / ELLIPSE_SEGMENTS as f64;
                    let (sin, cos) = t.sin_cos();
                    to_2d(add(
                        *center,
                        add(scale(*major_axis, cos), scale(minor, sin)),
                    ))
                })
                .collect();
            Some(HatchLoop::new(points, vec![0.0; ELLIPSE_SEGMENTS], flags))
        }
        Shape::Polyline { points, bulges } => {
            let points = points.iter().map(|point| to_2d(*point)).collect::<Vec<_>>();
            let bulges = if bulges.is_empty() {
                vec![0.0; points.len()]
            } else {
                bulges.clone()
            };
            Some(HatchLoop::new(points, bulges, flags))
        }
        Shape::Line { .. } | Shape::Arc { .. } => None,
    }
}

/// The midpoint of one stored arc piece: half its stored sweep from
/// `start_point`, in the arc's own circle frame.
fn arc_midpoint(center: Point3, normal: Point3, sweep: f64, start_point: Point3) -> Option<Point3> {
    let normal_unit = unit_vec(normal)?;
    let radius_vec = sub(start_point, center);
    let radius = length(radius_vec);
    if !radius.is_finite() || radius <= 1e-12 {
        return None;
    }
    let axis_x = scale(radius_vec, 1.0 / radius);
    let axis_y = cross(normal_unit, axis_x);
    let half = sweep / 2.0;
    let (sin, cos) = half.sin_cos();
    Some(add(
        center,
        add(scale(axis_x, radius * cos), scale(axis_y, radius * sin)),
    ))
}

fn segment_bulge(shape: &Shape, reversed: bool, plane: &HatchPlane) -> Option<f64> {
    match shape {
        Shape::Line { .. } => Some(0.0),
        Shape::Arc { normal, sweep, .. } => {
            let normal = unit_vec(*normal)?;
            if dot(normal, plane.normal) <= 0.0 {
                return None;
            }
            let sweep = if reversed { -*sweep } else { *sweep };
            Some((sweep / 4.0).tan())
        }
        _ => None,
    }
}

fn plane_projection(plane: &HatchPlane) -> impl Fn(Point3) -> [f64; 2] {
    let origin = plane.to_world([0.0, 0.0]);
    let axis_x = sub(plane.to_world([1.0, 0.0]), origin);
    let axis_y = sub(plane.to_world([0.0, 1.0]), origin);
    move |point: Point3| {
        let relative = sub(point, origin);
        [dot(relative, axis_x), dot(relative, axis_y)]
    }
}

fn finite_point(point: Point3) -> bool {
    point.x.is_finite() && point.y.is_finite() && point.z.is_finite()
}

fn unit_vec(v: Point3) -> Option<Point3> {
    let len = length(v);
    if !len.is_finite() || len <= 1e-12 {
        None
    } else {
        Some(scale(v, 1.0 / len))
    }
}
