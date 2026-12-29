
fn normalize(a: Point3) -> Option<Point3> {
    let length = dot(a, a).sqrt();
    (length > 1e-12).then(|| mul(a, 1.0 / length))
}

fn distance2(a: [f64; 2], b: [f64; 2]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    (dx * dx + dy * dy).sqrt()
}

fn lerp2(a: [f64; 2], b: [f64; 2], t: f64) -> [f64; 2] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

fn lerp3(a: Point3, b: Point3, t: f64) -> Point3 {
    add(a, mul(sub(b, a), t))
}

pub(crate) fn signed_area(points: &[[f64; 2]]) -> f64 {
    let mut area = 0.0;
    for index in 0..points.len() {
        let a = points[index];
        let b = points[(index + 1) % points.len()];
        area += a[0] * b[1] - b[0] * a[1];
    }
    area * 0.5
}

fn segment_intersection(
    a: [f64; 2],
    b: [f64; 2],
    p: [f64; 2],
    q: [f64; 2],
    tolerance: f64,
) -> Option<(f64, f64)> {
    let r = [b[0] - a[0], b[1] - a[1]];
    let s = [q[0] - p[0], q[1] - p[1]];
    let denominator = r[0] * s[1] - r[1] * s[0];
    let length = (r[0] * r[0] + r[1] * r[1]).sqrt() * (s[0] * s[0] + s[1] * s[1]).sqrt();
    if denominator.abs() <= 1e-12 * length.max(1.0) {
        return None;
    }
    let qp = [p[0] - a[0], p[1] - a[1]];
    let t = (qp[0] * s[1] - qp[1] * s[0]) / denominator;
    let u = (qp[0] * r[1] - qp[1] * r[0]) / denominator;
    let epsilon = tolerance.max(1e-9);
    let in_segment = t >= -epsilon && t <= 1.0 + epsilon;
    let in_edge = u >= -epsilon && u <= 1.0 + epsilon;
    (in_segment && in_edge).then_some((t.clamp(0.0, 1.0), u.clamp(0.0, 1.0)))
}

fn point_in_polygon(point: [f64; 2], polygon: &[[f64; 2]]) -> bool {
    let mut inside = false;
    let mut previous = polygon.len() - 1;
    for current in 0..polygon.len() {
        let (a, b) = (polygon[current], polygon[previous]);
        if (a[1] > point[1]) != (b[1] > point[1]) {
            let x = a[0] + (point[1] - a[1]) * (b[0] - a[0]) / (b[1] - a[1]);
            if point[0] < x {
                inside = !inside;
            }
        }
        previous = current;
    }
    inside
}

fn on_polygon_boundary(point: [f64; 2], polygon: &[[f64; 2]], tolerance: f64) -> bool {
    for index in 0..polygon.len() {
        let a = polygon[index];
        let b = polygon[(index + 1) % polygon.len()];
        let edge = [b[0] - a[0], b[1] - a[1]];
        let length = (edge[0] * edge[0] + edge[1] * edge[1]).sqrt();
        if length <= 1e-12 {
            continue;
        }
        let offset = [point[0] - a[0], point[1] - a[1]];
        let distance = (edge[0] * offset[1] - edge[1] * offset[0]).abs() / length;
        let projection = (edge[0] * offset[0] + edge[1] * offset[1]) / (length * length);
        if distance <= tolerance && (-1e-9..=1.0 + 1e-9).contains(&projection) {
            return true;
        }
    }
    false
}

/// Ear clipping for a simple 2D polygon, returning indices into `points`.
///
/// Mirrors the triangulator the Follow Me profile uses; it returns triangles in
/// the polygon's own winding (CCW here, because the face boundary is outward).
pub(crate) fn ear_clip(points: &[[f64; 2]]) -> Option<Vec<[usize; 3]>> {
    if points.len() < 3 {
        return None;
    }
    let mut order: Vec<usize> = (0..points.len()).collect();
    if signed_area(points) < 0.0 {
        order.reverse();
    }
    let mut triangles = Vec::with_capacity(points.len() - 2);
    let mut guard = 0;
    while order.len() > 3 {
        let count = order.len();
        let mut clipped = false;
        for position in 0..count {
            let previous = order[(position + count - 1) % count];
            let current = order[position];
            let next = order[(position + 1) % count];
            let (a, b, c) = (points[previous], points[current], points[next]);
            if cross2(sub2(b, a), sub2(c, b)) <= 1e-18 {
                continue;
            }
            let inside = order.iter().any(|candidate| {
                *candidate != previous
                    && *candidate != current
                    && *candidate != next
                    && point_in_triangle(points[*candidate], a, b, c)
            });
            if inside {
                continue;
            }
            triangles.push([previous, current, next]);
            order.remove(position);
            clipped = true;
            break;
        }
        if !clipped {
            return None;
        }
        guard += 1;
        if guard > points.len() * points.len() {
            return None;
        }
    }
    triangles.push([order[0], order[1], order[2]]);
    Some(triangles)
}

fn sub2(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] - b[0], a[1] - b[1]]
}

fn cross2(a: [f64; 2], b: [f64; 2]) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

fn point_in_triangle(p: [f64; 2], a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> bool {
    let d1 = cross2(sub2(b, a), sub2(p, a));
    let d2 = cross2(sub2(c, b), sub2(p, b));
    let d3 = cross2(sub2(a, c), sub2(p, c));
    let negative = d1 < -1e-18 || d2 < -1e-18 || d3 < -1e-18;
    let positive = d1 > 1e-18 || d2 > 1e-18 || d3 > 1e-18;
    !(negative && positive)
}

/// The result of splitting one mesh edge at an interior point.
#[derive(Debug, Clone, PartialEq)]
pub struct EdgeSplit {
    /// The mesh with the new vertex and the adjacent triangles re-fanned.
    pub mesh: Mesh,
    /// The welded vertex index of the inserted point in the product.
    pub vertex: u32,
    /// Triangles before the split.
    pub triangles_before: usize,
    /// Triangles after the split (one extra per adjacent triangle).
    pub triangles_after: usize,
}

/// Split one mesh edge at a point on it, keeping every adjacent triangle
/// conforming.
///
/// The point must lie on the geometry-derived edge (within tolerance) and not at
/// an endpoint. Each adjacent triangle is fanned into two, preserving its
/// winding and `face_sources` key, so a closed mesh stays closed and an open
/// boundary stays open. A non-manifold edge (more than two adjacent triangles)
/// refuses instead of guessing which fan is intended.
pub fn split_edge_at(mesh: &Mesh, key: &str, point: Point3) -> CadResult<EdgeSplit> {
    if key.trim().is_empty() {
        return Err(invalid(
            "mesh.edge_split_key_empty",
            "the edge key is empty",
        ));
    }
    if !finite(point) {
        return Err(invalid(
            "mesh.edge_split_non_finite",
            "the split point is not finite",
        ));
    }
    if !key.starts_with("mesh:edge:") {
        return Err(invalid(
            "mesh.edge_split_not_an_edge",
            format!("{key:?} is not a geometry-derived mesh edge key"),
        ));
    }
    let welded = weld(mesh)?;
    let (a, b) = edge_for_key(&welded, key).map_err(|_| {
        invalid(
            "mesh.edge_split_unknown",
            format!("no welded triangle edge carries the key {key:?}"),
        )
    })?;
    let pa = welded.vertices[a as usize];
    let pb = welded.vertices[b as usize];
    let direction = sub(pb, pa);
    let length_squared = dot(direction, direction);
    if length_squared <= 1e-24 {
        return Err(invalid(
            "mesh.edge_split_degenerate",
            "the edge has zero length",
        ));
    }
    let t = dot(sub(point, pa), direction) / length_squared;
    let scale = welded.vertices.iter().fold(1.0_f64, |max, p| {
        max.max(p.x.abs()).max(p.y.abs()).max(p.z.abs())
    });
    let tolerance = 1e-6 * scale;
    if !(0.0..=1.0).contains(&t) {
        return Err(invalid(
            "mesh.edge_split_off_edge",
            "the split point is not on the edge segment",
        ));
    }
    let projected = add(pa, mul(direction, t));
    if distance(projected, point) > tolerance {
        return Err(invalid(
            "mesh.edge_split_off_edge",
            "the split point is not on the edge segment",
        ));
    }
    let extent = length_squared.sqrt();
    if t * extent <= tolerance || (1.0 - t) * extent <= tolerance {
        return Err(invalid(
            "mesh.edge_split_at_endpoint",
            "the split point coincides with an edge endpoint",
        ));
    }
    let adjacent: Vec<usize> = welded
        .triangles
        .iter()
        .enumerate()
        .filter(|(_, triangle)| triangle.contains(&a) && triangle.contains(&b))
        .map(|(index, _)| index)
        .collect();
    if adjacent.is_empty() {
        return Err(invalid(
            "mesh.edge_split_unknown",
            "no triangle uses this edge",
        ));
    }
    if adjacent.len() > 2 {
        return Err(unsupported(
            "mesh.edge_split_non_manifold",
            format!(
                "{} triangles share this edge; a non-manifold edge has no single fan",
                adjacent.len()
            ),
        ));
    }
    let before_count = welded.triangles.len();
    let new_vertex = welded.vertices.len() as u32;
    let mut vertices = welded.vertices.clone();
    vertices.push(projected);
    let mut triangles = Vec::with_capacity(before_count + adjacent.len());
    let mut sources = Vec::with_capacity(before_count + adjacent.len());
    for (index, triangle) in welded.triangles.iter().enumerate() {
        if !adjacent.contains(&index) {
            triangles.push(*triangle);
            sources.push(welded.face_sources[index].clone());
            continue;
        }
        let opposite = *triangle
            .iter()
            .find(|corner| **corner != a && **corner != b)
            .expect("a triangle on this edge has a third corner");
        // Walk the edge in the order the triangle stores it, so both fans keep
        // the original winding.
        let start = triangle.iter().position(|corner| *corner == a).unwrap();
        let end = triangle.iter().position(|corner| *corner == b).unwrap();
        let (from, to) = if (start + 1) % 3 == end {
            (a, b)
        } else {
            (b, a)
        };
        triangles.push([from, new_vertex, opposite]);
        triangles.push([new_vertex, to, opposite]);
        let source = welded.face_sources[index].clone();
        sources.push(source.clone());
        sources.push(source);
    }
    let product = Mesh {
        vertices,
        triangles,
        normals: Vec::new(),
        face_sources: sources,
        colors: Vec::new(),
        uvs: Vec::new(),
        texture: None,
        pbr: None,
    };
    let product_welded = weld(&product)?;
    let before_class = classify(&welded).class;
    let after_class = classify(&product_welded).class;
    if before_class != after_class {
        return Err(invalid(
            "mesh.edge_split_non_conforming",
            format!(
                "the edge split changed the topology from {} to {}",
                before_class.as_str(),
                after_class.as_str()
            ),
        ));
    }
    Ok(EdgeSplit {
        triangles_before: before_count,
        triangles_after: product.triangles.len(),
        vertex: new_vertex,
        mesh: product,
    })
}

fn distance(a: Point3, b: Point3) -> f64 {
    let d = sub(a, b);
    dot(d, d).sqrt()
}
