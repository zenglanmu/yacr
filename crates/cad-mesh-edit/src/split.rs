//! Split one planar source face along a segment drawn on it (SketchUp's
//! "drawing a line on a face splits it" behaviour).
//!
//! The operation is content-in/content-out on [`cad_domain::Mesh`]. The face is
//! addressed by its persisted `Mesh.face_sources` key, exactly like move/
//! press-pull/erase: triangle indices are never treated as face identity.
//!
//! # What it does
//!
//! * projects the segment onto the face plane and requires it to cross the face
//!   boundary exactly twice (an endpoint on the boundary counts);
//! * inserts a new mesh vertex where the segment crosses a boundary edge, and
//!   splits the adjacent triangle on the other side of that edge so the mesh
//!   stays conforming (no T-junction);
//! * triangulates the two boundary chains, keeps the original key on one side
//!   and gives the other side a deterministic derived key;
//! * leaves every other triangle, vertex and face untouched.
//!
//! # What it deliberately does not do
//!
//! * a dangling edge (an endpoint strictly inside the face) does not split it;
//! * a segment that crosses a non-convex boundary more than twice is refused
//!   rather than guessed;
//! * the drawn `LINE` entity is not merged into the mesh: the mesh gets the new
//!   boundary edge, the source line row stays as drawn (there is no edge-identity
//!   merge in this layer).

use std::collections::{BTreeMap, BTreeSet};

use cad_domain::{CadResult, Mesh, Point3, SubElementId};

use crate::topology::{classify, edge_for_key, face_region, weld, MeshClass};
use crate::{invalid, unsupported};

/// The result of splitting one source face.
#[derive(Debug, Clone, PartialEq)]
pub struct FaceSplit {
    /// The mesh with the face split into two regions.
    pub mesh: Mesh,
    /// The source key the second region was given.
    pub created_key: String,
    /// Triangles before the split (whole mesh).
    pub triangles_before: usize,
    /// Triangles after the split (whole mesh).
    pub triangles_after: usize,
}

/// Split a face using a segment that is **parallel** to the face plane, after
/// projecting it onto that plane.
///
/// This is the screen-space drawing case: a plan-view line is at the work
/// plane's z while the face it visually crosses may sit at another z. The
/// segment direction must already be parallel to the face (within tolerance);
/// a segment that pierces the plane is refused rather than sheared onto it.
pub fn split_face_projected(mesh: &Mesh, key: &str, a: Point3, b: Point3) -> CadResult<FaceSplit> {
    let welded = weld(mesh)?;
    let region = face_region(&welded, key)?;
    let origin = region
        .boundary
        .first()
        .map(|index| welded.vertices[*index as usize])
        .ok_or_else(|| invalid("mesh.split_empty_face", "the face has no boundary"))?;
    let direction = sub(b, a);
    let length = dot(direction, direction).sqrt();
    if length <= 1e-12 {
        return Err(invalid(
            "mesh.split_degenerate",
            "the split segment has zero length",
        ));
    }
    let scale = welded.vertices.iter().fold(1.0_f64, |max, p| {
        max.max(p.x.abs()).max(p.y.abs()).max(p.z.abs())
    });
    if dot(direction, region.normal).abs() > 1e-6 * length * scale {
        return Err(unsupported(
            "mesh.split_not_parallel",
            "the drawn segment pierces the face plane instead of running along it",
        ));
    }
    let project = |point: Point3| {
        sub(
            point,
            mul(region.normal, dot(sub(point, origin), region.normal)),
        )
    };
    split_face(mesh, key, project(a), project(b))
}

/// Split `key`'s planar region along the segment `a`–`b`.
///
/// The segment must lie in the face plane and cross the face boundary at exactly
/// two points. New boundary vertices are added and the neighbouring triangle is
/// split so the product stays conforming. The mesh must be a closed 2-manifold
/// (the same "solid" gate as the other mesh edits); open shells refuse rather
/// than produce a half-conforming split.
pub fn split_face(mesh: &Mesh, key: &str, a: Point3, b: Point3) -> CadResult<FaceSplit> {
    if !finite(a) || !finite(b) {
        return Err(invalid(
            "mesh.split_non_finite",
            "a split endpoint is not finite",
        ));
    }
    let welded = weld(mesh)?;
    let report = classify(&welded);
    if report.class != MeshClass::ClosedManifold {
        return Err(unsupported(
            "mesh.split_requires_closed",
            format!(
                "a face split needs a closed 2-manifold; this mesh is {} ({} boundary, {} \
                 non-manifold edge(s))",
                report.class.as_str(),
                report.boundary_edges,
                report.non_manifold_edges
            ),
        ));
    }
    let region = face_region(&welded, key)?;
    let origin = region
        .boundary
        .first()
        .map(|index| welded.vertices[*index as usize])
        .ok_or_else(|| invalid("mesh.split_empty_face", "the face has no boundary"))?;
    let (u, v) = plane_basis(region.normal);
    let to_2d = |point: Point3| {
        let d = sub(point, origin);
        [dot(d, u), dot(d, v)]
    };
    let scale = welded.vertices.iter().fold(1.0_f64, |max, p| {
        max.max(p.x.abs()).max(p.y.abs()).max(p.z.abs())
    });
    let tolerance = 1e-6 * scale;
    if (dot(sub(a, origin), region.normal)).abs() > tolerance
        || (dot(sub(b, origin), region.normal)).abs() > tolerance
    {
        return Err(unsupported(
            "mesh.split_not_coplanar",
            "the split segment does not lie in the face plane",
        ));
    }
    let a2 = to_2d(a);
    let b2 = to_2d(b);
    if distance2(a2, b2) <= tolerance {
        return Err(invalid(
            "mesh.split_degenerate",
            "the split segment has zero length",
        ));
    }

    let boundary: Vec<u32> = region.boundary.clone();
    let polygon: Vec<[f64; 2]> = boundary
        .iter()
        .map(|index| to_2d(welded.vertices[*index as usize]))
        .collect();
    if signed_area(&polygon) < 0.0 {
        return Err(unsupported(
            "mesh.split_region_orientation",
            "the face boundary is not outward-wound; the split would invert the product",
        ));
    }
    // A dangling endpoint cannot split the face: SketchUp keeps one face when
    // the edge ends inside it.
    if point_in_polygon(a2, &polygon) && !on_polygon_boundary(a2, &polygon, tolerance) {
        return Err(unsupported(
            "mesh.split_dangling",
            "the segment starts inside the face; a dangling edge does not split it",
        ));
    }
    if point_in_polygon(b2, &polygon) && !on_polygon_boundary(b2, &polygon, tolerance) {
        return Err(unsupported(
            "mesh.split_dangling",
            "the segment ends inside the face; a dangling edge does not split it",
        ));
    }

    let mut crossings: Vec<Crossing> = Vec::new();
    for index in 0..boundary.len() {
        let next = (index + 1) % boundary.len();
        let p = polygon[index];
        let q = polygon[next];
        let Some((t, u_param)) = segment_intersection(a2, b2, p, q, tolerance) else {
            continue;
        };
        let point2 = lerp2(a2, b2, t);
        // A crossing at a shared vertex is reported by both adjacent edges; keep
        // one, snapped to the existing vertex.
        if crossings
            .iter()
            .any(|existing| distance2(existing.point2, point2) <= tolerance)
        {
            continue;
        }
        let (node, is_new, position) = if u_param <= 1e-9 {
            (
                boundary[index],
                false,
                welded.vertices[boundary[index] as usize],
            )
        } else if u_param >= 1.0 - 1e-9 {
            (
                boundary[next],
                false,
                welded.vertices[boundary[next] as usize],
            )
        } else {
            let edge_start = welded.vertices[boundary[index] as usize];
            let edge_end = welded.vertices[boundary[next] as usize];
            let position = lerp3(edge_start, edge_end, u_param);
            (u32::MAX, true, position)
        };
        crossings.push(Crossing {
            edge: index,
            u: u_param.clamp(0.0, 1.0),
            point2,
            position,
            node,
            is_new,
        });
    }
    if crossings.len() != 2 {
        return Err(unsupported(
            "mesh.split_crossings",
            format!(
                "the segment crosses the face boundary {} time(s); a split needs exactly two",
                crossings.len()
            ),
        ));
    }

    // New boundary vertices: append to the product and remember the adjacent
    // triangle that must be split to keep the mesh conforming.
    let mut product_vertices: Vec<Point3> = welded.vertices.clone();
    let product_triangles: Vec<[u32; 3]> = welded.triangles.clone();
    let product_sources: Vec<Option<SubElementId>> = welded.face_sources.clone();
    let base = product_vertices.len() as u32;
    let mut new_by_crossing: BTreeMap<usize, u32> = BTreeMap::new();
    for (position, crossing) in crossings.iter_mut().enumerate() {
        if crossing.is_new {
            let node = base + new_by_crossing.len() as u32;
            new_by_crossing.insert(position, node);
            crossing.node = node;
            product_vertices.push(crossing.position);
        }
    }

    let region_triangles: BTreeSet<usize> = region.triangles.iter().copied().collect();
    let mut removed: BTreeSet<usize> = region_triangles.clone();
    let mut added_triangles: Vec<([u32; 3], Option<SubElementId>)> = Vec::new();
    for crossing in crossings.iter().filter(|crossing| crossing.is_new) {
        let start = boundary[crossing.edge];
        let end = boundary[(crossing.edge + 1) % boundary.len()];
        let adjacent: Vec<usize> = product_triangles
            .iter()
            .enumerate()
            .filter(|(index, triangle)| {
                !region_triangles.contains(index)
                    && triangle.contains(&start)
                    && triangle.contains(&end)
            })
            .map(|(index, _)| index)
            .collect();
        match adjacent.as_slice() {
            [] => {
                return Err(unsupported(
                    "mesh.split_open_edge",
                    "a split vertex lands on a mesh boundary edge with no adjacent face",
                ))
            }
            [index] => {
                removed.insert(*index);
                let triangle = product_triangles[*index];
                let opposite = *triangle
                    .iter()
                    .find(|corner| **corner != start && **corner != end)
                    .expect("a triangle on this edge has a third corner");
                let source = product_sources[*index].clone();
                // Keep the triangle's winding: walk the edge in the order it
                // appears in the triangle and fan the new vertex into it.
                let (from, to) = if triangle
                    .iter()
                    .position(|corner| *corner == start)
                    .zip(triangle.iter().position(|corner| *corner == end))
                    .is_some_and(|(left, right)| (left + 1) % 3 == right)
                {
                    (start, end)
                } else {
                    (end, start)
                };
                added_triangles.push(([from, crossing.node, opposite], source.clone()));
                added_triangles.push(([crossing.node, to, opposite], source));
            }
            _ => {
                return Err(unsupported(
                    "mesh.split_non_manifold",
                    "a split vertex lands on an edge shared by more than two triangles",
                ))
            }
        }
    }

    // Augment the boundary loop with the new vertices in edge order, and remember
    // where each crossing sits in that loop.
    let mut augmented: Vec<u32> = Vec::with_capacity(boundary.len() + 2);
    let mut crossing_loop_index: Vec<Option<usize>> = vec![None; crossings.len()];
    for (index, vertex) in boundary.iter().enumerate() {
        augmented.push(*vertex);
        for (slot, crossing) in crossings.iter().enumerate() {
            if crossing.edge != index {
                continue;
            }
            if crossing.is_new || crossing.u <= 1e-9 {
                if crossing.is_new {
                    augmented.push(crossing.node);
                    crossing_loop_index[slot] = Some(augmented.len() - 1);
                } else {
                    // An existing vertex: record its loop position now.
                    crossing_loop_index[slot] = Some(augmented.len() - 1);
                }
            }
        }
    }
    // A crossing snapped to an edge's end vertex is the next edge's start; fill
    // any unfilled slot by looking it up directly.
    for (slot, entry) in crossing_loop_index.iter_mut().enumerate() {
        if entry.is_none() {
            let node = crossings[slot].node;
            *entry = augmented.iter().position(|candidate| *candidate == node);
        }
    }
    let (left, right) = match (crossing_loop_index[0], crossing_loop_index[1]) {
        (Some(left), Some(right)) if left != right => (left.min(right), left.max(right)),
        _ => {
            return Err(invalid(
                "mesh.split_duplicate_crossing",
                "both crossings resolve to the same boundary position",
            ))
        }
    };

    // Polygon A: loop from the first crossing to the second; polygon B: the rest.
    let loop_a: Vec<u32> = augmented[left..=right].to_vec();
    let loop_b: Vec<u32> = augmented[right..]
        .iter()
        .chain(augmented[..=left].iter())
        .copied()
        .collect();
    if loop_a.len() < 3 || loop_b.len() < 3 {
        return Err(invalid(
            "mesh.split_degenerate",
            "one side of the split has fewer than three boundary vertices",
        ));
    }
    let original_source = product_sources
        .iter()
        .find_map(|source| source.as_ref().filter(|id| id.source_key == key).cloned())
        .ok_or_else(|| {
            invalid(
                "mesh.split_unknown_face",
                format!("no triangle carries source face {key:?}"),
            )
        })?;
    let created_key = derived_key(&product_sources, key);
    let created_source = SubElementId {
        source_key: created_key.clone(),
        topology_revision: original_source.topology_revision,
    };

    let mut positions: BTreeMap<u32, [f64; 2]> = BTreeMap::new();
    for (index, point) in product_vertices.iter().enumerate() {
        positions.insert(index as u32, to_2d(*point));
    }
    let triangles_a = triangulate(&loop_a, &positions)?;
    let triangles_b = triangulate(&loop_b, &positions)?;
    if triangles_a.is_empty() || triangles_b.is_empty() {
        return Err(invalid(
            "mesh.split_degenerate",
            "one side of the split has zero area",
        ));
    }

    let mut result_triangles: Vec<[u32; 3]> = Vec::new();
    let mut result_sources: Vec<Option<SubElementId>> = Vec::new();
    for (index, triangle) in product_triangles.iter().enumerate() {
        if removed.contains(&index) {
            continue;
        }
        result_triangles.push(*triangle);
        result_sources.push(product_sources[index].clone());
    }
    for (triangle, source) in added_triangles {
        result_triangles.push(triangle);
        result_sources.push(source);
    }
    for triangle in triangles_a {
        result_triangles.push(triangle);
        result_sources.push(Some(original_source.clone()));
    }
    for triangle in triangles_b {
        result_triangles.push(triangle);
        result_sources.push(Some(created_source.clone()));
    }
    let product = Mesh {
        vertices: product_vertices,
        triangles: result_triangles.clone(),
        normals: Vec::new(),
        face_sources: result_sources,
        colors: Vec::new(),
        uvs: Vec::new(),
        texture: None,
        pbr: None,
    };
    let product_welded = weld(&product)?;
    if classify(&product_welded).class != MeshClass::ClosedManifold {
        return Err(invalid(
            "mesh.split_non_conforming",
            "the split product is not a closed 2-manifold",
        ));
    }
    Ok(FaceSplit {
        mesh: product,
        created_key,
        triangles_before: welded.triangles.len(),
        triangles_after: result_triangles.len(),
    })
}

struct Crossing {
    edge: usize,
    u: f64,
    point2: [f64; 2],
    position: Point3,
    node: u32,
    is_new: bool,
}

fn derived_key(sources: &[Option<SubElementId>], key: &str) -> String {
    let prefix = format!("{key}:split:");
    let next = sources
        .iter()
        .filter_map(|source| source.as_ref())
        .filter_map(|id| id.source_key.strip_prefix(&prefix))
        .filter_map(|suffix| suffix.parse::<u32>().ok())
        .max()
        .unwrap_or(0)
        + 1;
    format!("{prefix}{next}")
}

fn triangulate(
    loop_nodes: &[u32],
    positions: &BTreeMap<u32, [f64; 2]>,
) -> CadResult<Vec<[u32; 3]>> {
    let points: Vec<[f64; 2]> = loop_nodes.iter().map(|node| positions[node]).collect();
    let triangles = ear_clip(&points).ok_or_else(|| {
        unsupported(
            "mesh.split_triangulation",
            "one side of the split is not a simple polygon",
        )
    })?;
    Ok(triangles
        .into_iter()
        .map(|triangle| {
            [
                loop_nodes[triangle[0]],
                loop_nodes[triangle[1]],
                loop_nodes[triangle[2]],
            ]
        })
        .collect())
}

pub(crate) fn plane_basis(normal: Point3) -> (Point3, Point3) {
    let helper = if normal.x.abs() < 0.9 {
        Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        }
    } else {
        Point3 {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        }
    };
    let u = normalize(cross(helper, normal)).unwrap_or(Point3 {
        x: 1.0,
        y: 0.0,
        z: 0.0,
    });
    let v = cross(normal, u);
    (u, v)
}

fn finite(point: Point3) -> bool {
    point.x.is_finite() && point.y.is_finite() && point.z.is_finite()
}

fn add(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x + b.x,
        y: a.y + b.y,
        z: a.z + b.z,
    }
}

fn sub(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x - b.x,
        y: a.y - b.y,
        z: a.z - b.z,
    }
}

fn mul(a: Point3, factor: f64) -> Point3 {
    Point3 {
        x: a.x * factor,
        y: a.y * factor,
        z: a.z * factor,
    }
}

fn dot(a: Point3, b: Point3) -> f64 {
    a.x * b.x + a.y * b.y + a.z * b.z
}

fn cross(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.y * b.z - a.z * b.y,
        y: a.z * b.x - a.x * b.z,
        z: a.x * b.y - a.y * b.x,
    }
}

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
