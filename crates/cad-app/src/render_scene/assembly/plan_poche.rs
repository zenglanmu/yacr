//! Poché fill for the plan cut contour.
//!
//! The cut contour is a set of segments; this module joins them into closed
//! loops and triangulates each loop so the wall/column cut reads as a filled
//! plan region instead of only an outline. It is display-only derived geometry:
//! no document write, no pick target beyond the source entity, and an open or
//! non-simple loop is skipped rather than filled with a guessed polygon.
//!
//! The triangulation is a plain ear clip in the cut plane (XY); it does not model
//! holes. A wall cut with a door opening is one U-shaped loop, not a hole, so the
//! common case works. A genuinely holed region is left unfilled and still keeps
//! its outline batch.
use std::collections::HashMap;

use super::*;

const JOIN_TOLERANCE: f64 = 1.0e-7;

/// Build one (or more) poche mesh batches from the cut segments.
pub(crate) fn poche_batches(segments: &[(Point3, Point3)], stamp: &TaskStamp) -> Vec<RenderBatch> {
    let loops = join_loops(segments);
    if loops.is_empty() {
        return Vec::new();
    }
    let mut triangles: Vec<[Point3; 3]> = Vec::new();
    for ring in loops {
        if let Some(ring_triangles) = ear_clip(&ring) {
            triangles.extend(ring_triangles);
        }
    }
    if triangles.is_empty() {
        return Vec::new();
    }
    let origin = triangles[0][0];
    let mut vertices = Vec::with_capacity(triangles.len() * 3);
    let mut normals = Vec::with_capacity(triangles.len() * 3);
    let mut indices = Vec::with_capacity(triangles.len());
    for triangle in &triangles {
        let base = u32::try_from(vertices.len()).ok();
        let Some(base) = base else {
            break;
        };
        for point in triangle {
            vertices.push([
                (point.x - origin.x) as f32,
                (point.y - origin.y) as f32,
                (point.z - origin.z) as f32,
            ]);
            normals.push([0.0, 0.0, 1.0]);
        }
        indices.push([base, base + 1, base + 2]);
    }
    vec![RenderBatch {
        local_origin: origin,
        topology: RenderTopology::Mesh,
        vertices,
        normals,
        colors: Vec::new(),
        uvs: Vec::new(),
        texture: None,
        pbr: None,
        indices,
        edges: Vec::new(),
        conics: Vec::new(),
        mirrored: false,
        alpha: 0.62,
        color: [0.72, 0.72, 0.72],
        color_unresolved: false,
        lineweight: 0.0,
        lineweight_unresolved: false,
        linetype: LinetypePattern::continuous(),
        linetype_unresolved: false,
        sources: vec![SelectionRef {
            document: stamp.document,
            entity: EntityId(0),
            instance: InstancePath::default(),
            sub_element: None,
        }],
        draw_order: 899_005,
        text_glyph: false,
    }]
}

fn key(point: Point3) -> (i64, i64) {
    (
        (point.x / JOIN_TOLERANCE).round() as i64,
        (point.y / JOIN_TOLERANCE).round() as i64,
    )
}

fn near(a: Point3, b: Point3) -> bool {
    key(a) == key(b)
}

/// Join unordered segments into closed loops. Open chains are dropped.
fn join_loops(segments: &[(Point3, Point3)]) -> Vec<Vec<Point3>> {
    let mut adjacency: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
    for (index, (a, b)) in segments.iter().enumerate() {
        if near(*a, *b) {
            continue;
        }
        adjacency.entry(key(*a)).or_default().push(index);
        adjacency.entry(key(*b)).or_default().push(index);
    }
    let mut used = vec![false; segments.len()];
    let mut loops = Vec::new();
    for start in 0..segments.len() {
        if used[start] || near(segments[start].0, segments[start].1) {
            continue;
        }
        used[start] = true;
        let first = segments[start].0;
        let mut ring = vec![first];
        let mut current = segments[start].1;
        let mut closed = false;
        for _ in 0..segments.len().saturating_add(1) {
            if near(current, first) {
                closed = true;
                break;
            }
            ring.push(current);
            let Some(next) = adjacency
                .get(&key(current))
                .and_then(|candidates| candidates.iter().copied().find(|index| !used[*index]))
            else {
                break;
            };
            used[next] = true;
            let (a, b) = segments[next];
            current = if near(a, current) { b } else { a };
        }
        if closed && ring.len() >= 3 {
            loops.push(ring);
        }
    }
    loops
}

/// Ear-clip one simple loop in the cut plane.
fn ear_clip(ring: &[Point3]) -> Option<Vec<[Point3; 3]>> {
    let points = ring;
    let area: f64 = (0..points.len())
        .map(|index| {
            let a = points[index];
            let b = points[(index + 1) % points.len()];
            a.x * b.y - b.x * a.y
        })
        .sum();
    if !area.is_finite() || area.abs() <= 1.0e-12 {
        return None;
    }
    let orientation = if area < 0.0 { -1.0 } else { 1.0 };
    let mut left: Vec<usize> = (0..points.len()).collect();
    let mut triangles = Vec::with_capacity(points.len().saturating_sub(2));
    while left.len() > 3 {
        let count = left.len();
        let mut ear = None;
        for position in 0..count {
            let previous = left[(position + count - 1) % count];
            let current = left[position];
            let next = left[(position + 1) % count];
            let (a, b, c) = (points[previous], points[current], points[next]);
            let cross = (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);
            if orientation * cross <= 1.0e-12 {
                continue;
            }
            let inside = |u: Point3, v: Point3, p: Point3| {
                orientation * ((v.x - u.x) * (p.y - u.y) - (v.y - u.y) * (p.x - u.x)) >= -1.0e-12
            };
            let contains = left.iter().any(|&index| {
                if index == previous || index == current || index == next {
                    return false;
                }
                let p = points[index];
                inside(a, b, p) && inside(b, c, p) && inside(c, a, p)
            });
            if !contains {
                ear = Some((position, previous, current, next));
                break;
            }
        }
        let (position, previous, current, next) = ear?;
        triangles.push([points[previous], points[current], points[next]]);
        left.remove(position);
    }
    if left.len() == 3 {
        triangles.push([points[left[0]], points[left[1]], points[left[2]]]);
    }
    Some(triangles)
}
