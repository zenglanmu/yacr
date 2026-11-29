#![allow(unused_imports, unused_macros)]
use super::*;

/// The filled face of a DONUT: a triangle fan for a disk (`inner == 0`) or a
/// triangle strip between the outer and inner rings for an annulus.
///
/// Both rings wind counter-clockwise in XY, so every triangle's normal points
/// `+Z` (the same convention `solid_mesh` produces), and the vertex normals are
/// the shared computed ones.
pub(crate) fn donut_mesh(center: Point3, inner: f64, outer: f64) -> Mesh {
    let mut vertices = Vec::with_capacity(2 * DONUT_SEGMENTS + 1);
    let mut triangles = Vec::with_capacity(2 * DONUT_SEGMENTS);
    if inner == 0.0 {
        vertices.push(center);
        for index in 0..DONUT_SEGMENTS {
            let angle = std::f64::consts::TAU * index as f64 / DONUT_SEGMENTS as f64;
            vertices.push(Point3 {
                x: center.x + outer * angle.cos(),
                y: center.y + outer * angle.sin(),
                z: center.z,
            });
        }
        for index in 0..DONUT_SEGMENTS {
            let next = (index + 1) % DONUT_SEGMENTS;
            triangles.push([0, index as u32 + 1, next as u32 + 1]);
        }
    } else {
        for index in 0..DONUT_SEGMENTS {
            let angle = std::f64::consts::TAU * index as f64 / DONUT_SEGMENTS as f64;
            vertices.push(Point3 {
                x: center.x + outer * angle.cos(),
                y: center.y + outer * angle.sin(),
                z: center.z,
            });
        }
        for index in 0..DONUT_SEGMENTS {
            let angle = std::f64::consts::TAU * index as f64 / DONUT_SEGMENTS as f64;
            vertices.push(Point3 {
                x: center.x + inner * angle.cos(),
                y: center.y + inner * angle.sin(),
                z: center.z,
            });
        }
        let n = DONUT_SEGMENTS as u32;
        for index in 0..n {
            let next = (index + 1) % n;
            let outer_current = index;
            let outer_next = next;
            let inner_current = n + index;
            let inner_next = n + next;
            triangles.push([outer_current, outer_next, inner_next]);
            triangles.push([outer_current, inner_next, inner_current]);
        }
    }
    let mesh = Mesh {
        vertices,
        triangles,
        normals: Vec::new(),
        face_sources: Vec::new(),
        colors: Vec::new(),
        uvs: Vec::new(),
        texture: None,
        pbr: None,
    };
    let normals = cad_geometry::compute_vertex_normals(&mesh);
    Mesh { normals, ..mesh }
}
/// Whether the two diagonals of a quadrilateral cross (a bow-tie).
pub(crate) fn quad_crosses(points: &[Point3]) -> bool {
    segments_cross(points[0], points[1], points[2], points[3])
        || segments_cross(points[1], points[2], points[3], points[0])
}
pub(crate) fn segments_cross(a: Point3, b: Point3, c: Point3, d: Point3) -> bool {
    let orientation =
        |p: Point3, q: Point3, r: Point3| (q.x - p.x) * (r.y - p.y) - (q.y - p.y) * (r.x - p.x);
    let o1 = orientation(a, b, c);
    let o2 = orientation(a, b, d);
    let o3 = orientation(c, d, a);
    let o4 = orientation(c, d, b);
    (o1 * o2 < 0.0) && (o3 * o4 < 0.0)
}
/// Sample the flat spiral of a HELIX: radius grows linearly from 0 to `radius`.
pub(crate) fn helix_points(base: Point3, radius: f64, turns: f64) -> Vec<Point3> {
    let requested = (turns * HELIX_SEGMENTS_PER_TURN as f64).ceil();
    let segments = if requested.is_finite() {
        (requested as usize).clamp(2, MAX_HELIX_VERTICES - 1)
    } else {
        MAX_HELIX_VERTICES - 1
    };
    let mut points = Vec::with_capacity(segments + 1);
    for index in 0..=segments {
        let t = index as f64 / segments as f64;
        let angle = t * turns * std::f64::consts::TAU;
        let r = radius * t;
        points.push(Point3 {
            x: base.x + r * angle.cos(),
            y: base.y + r * angle.sin(),
            z: base.z,
        });
    }
    points
}
/// Build the element LINEs of a partial MLINE over an N-point baseline.
///
/// The stored form is **one LINE per element per segment** (this build has no
/// `AcDbMline` entity), so an `N`-point baseline is `2·(N-1)` LINEs. Interior
/// vertices are **mitered** — AutoCAD's default MLINE join — by offsetting each
/// vertex to the intersection of the two adjacent offset lines
/// (`n₀ + n₁) / (1 + n₀·n₁)`), so an element turns a corner without a notch and
/// without a doubled segment.
///
/// Refusals (nothing written):
///
/// * `mline.degenerate_baseline` — a segment has no length;
/// * `mline.join_degenerate` — an exact 180° reversal, whose miter point is at
///   infinity (there is no finite corner to join).
pub(crate) fn mline_geometries(
    points: &[Point3],
    spacing: f64,
    offset: f64,
) -> CadResult<Vec<SemanticGeometry>> {
    let mut normals: Vec<(f64, f64)> = Vec::with_capacity(points.len().saturating_sub(1));
    for pair in points.windows(2) {
        let (dx, dy) = (pair[1].x - pair[0].x, pair[1].y - pair[0].y);
        let length = dx.hypot(dy);
        if !length.is_finite() || length <= MIN_BATCH_SEPARATION {
            return Err(refusal(
                "mline.degenerate_baseline",
                "an MLINE baseline segment has no length",
            ));
        }
        // The left normal of the segment (the element offset direction).
        normals.push((-dy / length, dx / length));
    }
    // One offset direction per vertex: the segment normal at an end, the miter
    // direction at an interior corner.
    let mut miters: Vec<(f64, f64)> = Vec::with_capacity(points.len());
    miters.push(normals[0]);
    for index in 1..points.len() - 1 {
        let (n0, n1) = (normals[index - 1], normals[index]);
        let denominator = 1.0 + (n0.0 * n1.0 + n0.1 * n1.1);
        if denominator.abs() <= MLINE_JOIN_EPS {
            return Err(refusal(
                "mline.join_degenerate",
                format!(
                    "the baseline reverses direction by 180° at vertex {index}; its miter point \
                     is at infinity, so the two elements have no finite corner to join"
                ),
            ));
        }
        miters.push(((n0.0 + n1.0) / denominator, (n0.1 + n1.1) / denominator));
    }
    miters.push(normals[normals.len() - 1]);

    let half = spacing / 2.0;
    let mut geometries = Vec::with_capacity(2 * normals.len());
    for element in [half + offset, -half + offset] {
        let shifted: Vec<Point3> = points
            .iter()
            .zip(&miters)
            .map(|(point, (mx, my))| Point3 {
                x: point.x + mx * element,
                y: point.y + my * element,
                z: point.z,
            })
            .collect();
        for pair in shifted.windows(2) {
            geometries.push(SemanticGeometry::Line {
                start: pair[0],
                end: pair[1],
            });
        }
    }
    Ok(geometries)
}
