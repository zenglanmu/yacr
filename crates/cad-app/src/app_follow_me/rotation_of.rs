#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn rotation_of(orientations: &[[[f64; 3]; 3]], index: usize) -> [[f64; 3]; 3] {
    orientations[index.min(orientations.len() - 1)]
}
/// Place the profile's local `(u, v)` coordinates at `origin` under `rotation`.
pub(crate) fn place_ring(
    origin: Point3,
    rotation: &[[f64; 3]; 3],
    u: Point3,
    v: Point3,
    local: &[[f64; 2]],
) -> Vec<Point3> {
    let ru = apply3(rotation, u);
    let rv = apply3(rotation, v);
    local
        .iter()
        .map(|[s, t]| add(origin, add(mul(ru, *s), mul(rv, *t))))
        .collect()
}
/// Project `point` along `direction` onto the plane through `origin` with
/// `normal` (the mitre section of a bend).
pub(crate) fn project_along(
    point: Point3,
    origin: Point3,
    direction: Point3,
    normal: Point3,
) -> Point3 {
    let denominator = dot(direction, normal);
    if denominator.abs() <= 1e-12 {
        return point;
    }
    let distance = dot(sub(point, origin), normal) / denominator;
    sub(point, mul(direction, distance))
}
/// The unit profile normal (Newell's method) and a point on its plane.
pub(crate) fn profile_plane(profile: &[Point3]) -> CadResult<(Point3, Point3)> {
    if profile.len() < 3 {
        return Err(invalid(
            "followme.profile_degenerate",
            "a profile needs at least three vertices",
        ));
    }
    let mut normal = Point3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };
    let mut centroid = Point3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };
    for index in 0..profile.len() {
        let current = profile[index];
        let next = profile[(index + 1) % profile.len()];
        normal.x += (current.y - next.y) * (current.z + next.z);
        normal.y += (current.z - next.z) * (current.x + next.x);
        normal.z += (current.x - next.x) * (current.y + next.y);
        centroid = add(centroid, current);
    }
    let normal = normalize(normal).ok_or_else(|| {
        invalid(
            "followme.profile_degenerate",
            "the profile has zero area, so it has no plane",
        )
    })?;
    Ok((normal, mul(centroid, 1.0 / profile.len() as f64)))
}
/// Every profile point on the profile plane, within [`PLANAR_TOLERANCE`].
pub(crate) fn check_planar(profile: &[Point3], normal: Point3, origin: Point3) -> CadResult<()> {
    let extent = profile
        .iter()
        .map(|point| length(sub(*point, origin)))
        .fold(0.0_f64, f64::max)
        .max(1.0);
    let tolerance = PLANAR_TOLERANCE * extent;
    for (index, point) in profile.iter().enumerate() {
        if dot(sub(*point, origin), normal).abs() > tolerance {
            return Err(invalid(
                "followme.profile_not_planar",
                format!("profile vertex {index} leaves the profile plane"),
            ));
        }
    }
    Ok(())
}
/// No two non-adjacent profile edges cross, and no vertex repeats.
pub(crate) fn check_simple(profile: &[Point3]) -> CadResult<()> {
    let count = profile.len();
    for index in 0..count {
        for other in index + 1..count {
            if same_point(profile[index], profile[other]) {
                return Err(invalid(
                    "followme.profile_degenerate",
                    format!("profile vertices {index} and {other} coincide"),
                ));
            }
        }
    }
    for first in 0..count {
        let a = profile[first];
        let b = profile[(first + 1) % count];
        for second in first + 1..count {
            // Adjacent edges share a vertex by construction.
            if second == first + 1 || (first == 0 && second == count - 1) {
                continue;
            }
            let c = profile[second];
            let d = profile[(second + 1) % count];
            if segments_cross((a, b), (c, d), flat_axis(profile)) {
                return Err(invalid(
                    "followme.profile_self_intersecting",
                    format!("profile edges {first} and {second} cross"),
                ));
            }
        }
    }
    Ok(())
}
/// The path is open, has at least two distinct points, and no zero-length step.
pub(crate) fn check_path(path: &[Point3]) -> CadResult<()> {
    if path.len() < 2 {
        return Err(invalid(
            "followme.path_degenerate",
            "a path needs at least two vertices",
        ));
    }
    if same_point(path[0], path[path.len() - 1]) {
        return Err(invalid(
            "followme.path_closed",
            "this cut follows open paths only; a closed path would need a joined sweep",
        ));
    }
    for index in 0..path.len() - 1 {
        if same_point(path[index], path[index + 1]) {
            return Err(invalid(
                "followme.path_degenerate",
                format!("path vertices {index} and {} coincide", index + 1),
            ));
        }
    }
    Ok(())
}
/// The unit tangent of every path segment.
pub(crate) fn path_tangents(path: &[Point3]) -> CadResult<Vec<Point3>> {
    let mut tangents = Vec::with_capacity(path.len() - 1);
    for index in 0..path.len() - 1 {
        let tangent = normalize(sub(path[index + 1], path[index])).ok_or_else(|| {
            invalid(
                "followme.path_degenerate",
                format!("path segment {index} has zero length"),
            )
        })?;
        tangents.push(tangent);
    }
    Ok(tangents)
}
/// A right-handed orthonormal basis with `normal` as its third axis.
pub(crate) fn plane_basis(normal: Point3) -> (Point3, Point3) {
    let reference = if normal.z.abs() < 0.9 {
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        }
    } else {
        Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        }
    };
    let u = normalize(cross(reference, normal)).unwrap_or(Point3 {
        x: 1.0,
        y: 0.0,
        z: 0.0,
    });
    let v = cross(normal, u);
    (u, v)
}
/// The minimal rotation taking `from` to `to`; the antiparallel case turns a
/// half turn about a stable perpendicular.
pub(crate) fn align(from: Point3, to: Point3) -> [[f64; 3]; 3] {
    let axis = cross(from, to);
    let sine = length(axis);
    let cosine = dot(from, to).clamp(-1.0, 1.0);
    if sine <= 1e-12 {
        if cosine >= 0.0 {
            return identity3();
        }
        let (u, _) = plane_basis(from);
        return rodrigues(u, std::f64::consts::PI);
    }
    rodrigues(mul(axis, 1.0 / sine), sine.atan2(cosine))
}
/// Rodrigues' rotation matrix about a unit axis.
pub(crate) fn rodrigues(axis: Point3, angle: f64) -> [[f64; 3]; 3] {
    let (s, c) = angle.sin_cos();
    let skew = [
        [0.0, -axis.z, axis.y],
        [axis.z, 0.0, -axis.x],
        [-axis.y, axis.x, 0.0],
    ];
    let mut out = identity3();
    for (row, line) in out.iter_mut().enumerate() {
        for (column, cell) in line.iter_mut().enumerate() {
            let squared: f64 = (0..3)
                .map(|index| skew[row][index] * skew[index][column])
                .sum();
            *cell = *cell + s * skew[row][column] + (1.0 - c) * squared;
        }
    }
    out
}
pub(crate) fn identity3() -> [[f64; 3]; 3] {
    [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]
}
pub(crate) fn mul3(a: &[[f64; 3]; 3], b: &[[f64; 3]; 3]) -> [[f64; 3]; 3] {
    let mut out = [[0.0; 3]; 3];
    for (row, line) in out.iter_mut().enumerate() {
        for (column, cell) in line.iter_mut().enumerate() {
            *cell = (0..3).map(|k| a[row][k] * b[k][column]).sum();
        }
    }
    out
}
pub(crate) fn apply3(m: &[[f64; 3]; 3], v: Point3) -> Point3 {
    Point3 {
        x: m[0][0] * v.x + m[0][1] * v.y + m[0][2] * v.z,
        y: m[1][0] * v.x + m[1][1] * v.y + m[1][2] * v.z,
        z: m[2][0] * v.x + m[2][1] * v.y + m[2][2] * v.z,
    }
}
/// Accumulates one mesh, duplicating each face's vertices so flat normals are
/// exact and every wall quad carries one face identity.
#[derive(Default)]
pub(crate) struct MeshBuilder {
    vertices: Vec<Point3>,
    normals: Vec<Point3>,
    triangles: Vec<[u32; 3]>,
    sources: Vec<Option<SubElementId>>,
}
impl MeshBuilder {
    fn vertex(&mut self, point: Point3, normal: Point3) -> u32 {
        self.vertices.push(point);
        self.normals.push(normal);
        (self.vertices.len() - 1) as u32
    }

    /// One planar quad as two triangles, wound `a → b → c → d`.
    pub(crate) fn quad(&mut self, corners: [Point3; 4], source: &str) {
        let normal = face_normal(corners[0], corners[1], corners[2])
            .or_else(|| face_normal(corners[0], corners[2], corners[3]));
        let Some(normal) = normal else { return };
        let indices = [
            self.vertex(corners[0], normal),
            self.vertex(corners[1], normal),
            self.vertex(corners[2], normal),
            self.vertex(corners[3], normal),
        ];
        let sub = SubElementId {
            source_key: source.to_string(),
            topology_revision: Revision(0),
        };
        for triangle in [[0, 1, 2], [0, 2, 3]] {
            self.triangles.push([
                indices[triangle[0]],
                indices[triangle[1]],
                indices[triangle[2]],
            ]);
            self.sources.push(Some(sub.clone()));
        }
    }

    /// Triangulate one planar ring as a cap.
    pub(crate) fn cap(&mut self, ring: &[Point3], outward: Point3, source: &str) -> CadResult<()> {
        let (normal, origin) = profile_plane(ring)?;
        let (u, v) = plane_basis(normal);
        let flat: Vec<[f64; 2]> = ring
            .iter()
            .map(|point| {
                let d = sub(*point, origin);
                [dot(d, u), dot(d, v)]
            })
            .collect();
        let triangles = ear_clip(&flat).ok_or_else(|| {
            invalid(
                "followme.mesh_invalid",
                "a cap ring could not be triangulated",
            )
        })?;
        let sub = SubElementId {
            source_key: source.to_string(),
            topology_revision: Revision(0),
        };
        // The ear clip is counter-clockwise about the ring's Newell normal; flip
        // the winding when that normal faces into the tube.
        let reverse = dot(normal, outward) < 0.0;
        for [a, b, c] in triangles {
            let (a, b, c) = if reverse { (a, c, b) } else { (a, b, c) };
            let normal = face_normal(ring[a], ring[b], ring[c]).unwrap_or(normal);
            let indices = [
                self.vertex(ring[a], normal),
                self.vertex(ring[b], normal),
                self.vertex(ring[c], normal),
            ];
            self.triangles.push(indices);
            self.sources.push(Some(sub.clone()));
        }
        Ok(())
    }

    pub(crate) fn finish(self) -> Mesh {
        Mesh {
            vertices: self.vertices,
            triangles: self.triangles,
            normals: self.normals,
            face_sources: self.sources,
            colors: Vec::new(),
            uvs: Vec::new(),
            texture: None,
            pbr: None,
        }
    }
}
/// Ear-clipping triangulation of a simple polygon, preserving its winding.
pub(crate) fn ear_clip(points: &[[f64; 2]]) -> Option<Vec<[usize; 3]>> {
    if points.len() < 3 {
        return None;
    }
    let mut order: Vec<usize> = (0..points.len()).collect();
    if signed_area_2d(points) < 0.0 {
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
            if cross_2d(sub2(b, a), sub2(c, b)) <= 1e-18 {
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
pub(crate) fn signed_area_2d(points: &[[f64; 2]]) -> f64 {
    let mut area = 0.0;
    for index in 0..points.len() {
        let a = points[index];
        let b = points[(index + 1) % points.len()];
        area += a[0] * b[1] - b[0] * a[1];
    }
    area * 0.5
}
pub(crate) fn cross_2d(a: [f64; 2], b: [f64; 2]) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}
pub(crate) fn sub2(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] - b[0], a[1] - b[1]]
}
pub(crate) fn point_in_triangle(p: [f64; 2], a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> bool {
    let d1 = cross_2d(sub2(b, a), sub2(p, a));
    let d2 = cross_2d(sub2(c, b), sub2(p, b));
    let d3 = cross_2d(sub2(a, c), sub2(p, c));
    let negative = d1 < -1e-18 || d2 < -1e-18 || d3 < -1e-18;
    let positive = d1 > 1e-18 || d2 > 1e-18 || d3 > 1e-18;
    !(negative && positive)
}
