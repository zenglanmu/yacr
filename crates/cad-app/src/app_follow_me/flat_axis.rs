#![allow(unused_imports, unused_macros)]
use super::*;

/// The two axes a loop is projected on (the widest extent pair).
pub(crate) fn flat_axis(profile: &[Point3]) -> (usize, usize) {
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    for point in profile {
        let coords = [point.x, point.y, point.z];
        for axis in 0..3 {
            min[axis] = min[axis].min(coords[axis]);
            max[axis] = max[axis].max(coords[axis]);
        }
    }
    let extent = [max[0] - min[0], max[1] - min[1], max[2] - min[2]];
    let drop = if extent[0] <= extent[1] && extent[0] <= extent[2] {
        0
    } else if extent[1] <= extent[2] {
        1
    } else {
        2
    };
    let keep: Vec<usize> = (0..3).filter(|axis| *axis != drop).collect();
    (keep[0], keep[1])
}
/// Proper intersection of two profile segments, projected on the two axes that
/// span the loop most (a planar loop projects injectively there).
pub(crate) fn segments_cross(
    (a, b): (Point3, Point3),
    (c, d): (Point3, Point3),
    (first, second): (usize, usize),
) -> bool {
    let flat = |p: Point3| {
        let coords = [p.x, p.y, p.z];
        [coords[first], coords[second]]
    };
    let (a2, b2, c2, d2) = (flat(a), flat(b), flat(c), flat(d));
    let d1 = cross_2d(sub2(b2, a2), sub2(c2, a2));
    let d2v = cross_2d(sub2(b2, a2), sub2(d2, a2));
    let d3 = cross_2d(sub2(d2, c2), sub2(a2, c2));
    let d4 = cross_2d(sub2(d2, c2), sub2(b2, c2));
    ((d1 > 0.0) != (d2v > 0.0)) && ((d3 > 0.0) != (d4 > 0.0))
}
/// The signed volume of a closed triangle mesh (divergence theorem).
pub(crate) fn signed_volume(mesh: &Mesh) -> f64 {
    mesh.triangles
        .iter()
        .map(|triangle| {
            let a = mesh.vertices[triangle[0] as usize];
            let b = mesh.vertices[triangle[1] as usize];
            let c = mesh.vertices[triangle[2] as usize];
            dot(a, cross(b, c)) / 6.0
        })
        .sum()
}
/// Reverse every triangle, keeping vertices/normals/sources consistent.
pub(crate) fn flipped(mut mesh: Mesh) -> Mesh {
    for triangle in &mut mesh.triangles {
        triangle.swap(1, 2);
    }
    for normal in &mut mesh.normals {
        *normal = mul(*normal, -1.0);
    }
    mesh
}
/// What a diagnostic states about the result.
pub(crate) struct MeshSummary {
    pub(crate) triangles: usize,
}
impl MeshSummary {
    pub(crate) fn of(mesh: &Mesh) -> Self {
        MeshSummary {
            triangles: mesh.triangles.len(),
        }
    }
}
pub(crate) fn face_normal(a: Point3, b: Point3, c: Point3) -> Option<Point3> {
    normalize(cross(sub(b, a), sub(c, a)))
}
pub(crate) fn same_point(a: Point3, b: Point3) -> bool {
    let scale = 1.0_f64.max(length(a)).max(length(b));
    length(sub(a, b)) <= 1e-9 * scale
}
pub(crate) fn dot(a: Point3, b: Point3) -> f64 {
    a.x * b.x + a.y * b.y + a.z * b.z
}
pub(crate) fn cross(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.y * b.z - a.z * b.y,
        y: a.z * b.x - a.x * b.z,
        z: a.x * b.y - a.y * b.x,
    }
}
pub(crate) fn sub(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x - b.x,
        y: a.y - b.y,
        z: a.z - b.z,
    }
}
pub(crate) fn add(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x + b.x,
        y: a.y + b.y,
        z: a.z + b.z,
    }
}
pub(crate) fn mul(v: Point3, scale: f64) -> Point3 {
    Point3 {
        x: v.x * scale,
        y: v.y * scale,
        z: v.z * scale,
    }
}
pub(crate) fn length(v: Point3) -> f64 {
    v.x.hypot(v.y).hypot(v.z)
}
pub(crate) fn normalize(v: Point3) -> Option<Point3> {
    let length = length(v);
    (length.is_finite() && length > 1e-12).then(|| mul(v, 1.0 / length))
}
