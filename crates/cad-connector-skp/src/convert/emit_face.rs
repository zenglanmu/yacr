#![allow(unused_imports, unused_macros)]
use super::*;

/// Triangulate one face and append it to `out`, in world metres.
///
/// `uv` is the face's §4v transform when the group is textured: it is evaluated
/// on each **world** vertex (metres), which is the frame `UvXform::apply` is
/// documented for and the same point the mesh stores.
pub(crate) fn emit_face(
    mesh: &skpwright::Mesh,
    face: &skpwright::MeshFace,
    world: &[f64; 16],
    uv: Option<&UvXform>,
    out: &mut GroupBuffers,
) -> Result<(), FaceSkip> {
    let normal = unit(face.normal).ok_or(FaceSkip::Malformed)?;
    // Right-handed in-plane basis: `u x v == normal`, so a counter-clockwise
    // 2-D ring is counter-clockwise around the face normal.
    let seed = if normal[0].abs() < 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let u = unit(cross(seed, normal)).ok_or(FaceSkip::Malformed)?;
    let v = cross(normal, u);

    let origin = point(mesh, *face.outer.first().ok_or(FaceSkip::Malformed)?)?;
    let project = |p: [f64; 3]| {
        let d = [p[0] - origin[0], p[1] - origin[1], p[2] - origin[2]];
        [dot(d, u), dot(d, v)]
    };

    let mut rings: Vec<Vec<[f64; 2]>> = Vec::with_capacity(1 + face.holes.len());
    let mut outer = Vec::with_capacity(face.outer.len());
    for index in &face.outer {
        outer.push(project(point(mesh, *index)?));
    }
    rings.push(outer);
    for hole in &face.holes {
        let mut ring = Vec::with_capacity(hole.len());
        for index in hole {
            ring.push(project(point(mesh, *index)?));
        }
        rings.push(ring);
    }

    // A hole-free face is an ordinary simple polygon, and ear clipping gives it
    // the minimal n-2 triangles. Only a face **with holes** needs the even-odd
    // filler, whose y-band decomposition is correct but emits many slivers:
    // using it for every face inflated a 13k-face model to ~130k triangles.
    //
    // Ear clipping is only accepted when its covered area matches the ring's
    // own signed area. A ring it cannot fill consistently — non-simple,
    // collinear-heavy, or over the point budget — falls back to the even-odd
    // filler, which validates its result against the ring nesting itself. If
    // both refuse, the face is reported and omitted; it is never approximated.
    let (positions, triangles) = if face.holes.is_empty() {
        match ear_fill(&rings[0]) {
            Some(triangles) => (rings.swap_remove(0), triangles),
            None => even_odd_fill(&rings)?,
        }
    } else {
        even_odd_fill(&rings)?
    };
    if triangles.is_empty() {
        return Err(FaceSkip::Untriangulable);
    }

    let base = out.vertices.len();
    for p in &positions {
        let local = [
            origin[0] + u[0] * p[0] + v[0] * p[1],
            origin[1] + u[1] * p[0] + v[1] * p[1],
            origin[2] + u[2] * p[0] + v[2] * p[1],
        ];
        let world_point = apply_point(world, local);
        if let Some(xform) = uv {
            out.uvs.push(xform.apply(world_point));
        }
        out.vertices.push(Point3 {
            x: world_point[0],
            y: world_point[1],
            z: world_point[2],
        });
    }

    let vertex_count = positions.len() as u32;
    let mut world_triangles = Vec::with_capacity(triangles.len());
    for triangle in &triangles {
        let [a, b, c] = *triangle;
        if a == b || b == c || a == c {
            continue;
        }
        if a >= vertex_count || b >= vertex_count || c >= vertex_count {
            return Err(FaceSkip::Malformed);
        }
        world_triangles.push([base as u32 + a, base as u32 + b, base as u32 + c]);
    }
    if world_triangles.is_empty() {
        return Err(FaceSkip::Untriangulable);
    }

    // Derive the normal from the transformed geometry itself instead of
    // transforming the stored normal: a mirroring instance (negative
    // determinant) reverses the winding, and the inverse-transpose rule then
    // signs the normal the other way. Reading it off the triangles keeps the
    // normal and the winding consistent by construction, whatever the instance
    // transform is.
    let world_normal = world_triangles
        .iter()
        .find_map(|triangle| {
            let a = out.vertices[triangle[0] as usize];
            let b = out.vertices[triangle[1] as usize];
            let c = out.vertices[triangle[2] as usize];
            unit(cross(
                [b.x - a.x, b.y - a.y, b.z - a.z],
                [c.x - a.x, c.y - a.y, c.z - a.z],
            ))
        })
        .or_else(|| unit(apply_direction(world, normal)))
        .unwrap_or(normal);

    for _ in 0..positions.len() {
        out.normals.push(Point3 {
            x: world_normal[0],
            y: world_normal[1],
            z: world_normal[2],
        });
    }
    out.triangles.extend(world_triangles);
    Ok(())
}
/// Ear-clip a hole-free ring and accept the result only if it covers exactly
/// the ring's area. Overlapping or missing triangles from a non-simple ring
/// change that sum, so a mismatch is a refusal rather than a wrong fill.
pub(crate) fn ear_fill(ring: &[[f64; 2]]) -> Option<Vec<[u32; 3]>> {
    let triangles = triangulate(ring);
    if triangles.is_empty() {
        return None;
    }
    let expected = shoelace(ring).abs();
    let covered: f64 = triangles
        .iter()
        .map(|t| {
            triangle_area_2d(
                ring[t[0] as usize],
                ring[t[1] as usize],
                ring[t[2] as usize],
            )
        })
        .sum();
    if (covered - expected).abs() > expected.max(1.0) * 1e-9 {
        return None;
    }
    Some(triangles)
}
/// A triangulated face in its own plane: 2-D positions plus triangle indices
/// into them.
pub(crate) type FaceFill = (Vec<[f64; 2]>, Vec<[u32; 3]>);
/// Even-odd fill for rings with holes (and for rings ear clipping refused).
pub(crate) fn even_odd_fill(rings: &[Vec<[f64; 2]>]) -> Result<FaceFill, FaceSkip> {
    let fill = fill_rings(rings).map_err(|_| FaceSkip::Untriangulable)?;
    if fill.triangles.is_empty() {
        return Err(FaceSkip::Untriangulable);
    }
    Ok((fill.vertices, fill.triangles))
}
pub(crate) fn shoelace(ring: &[[f64; 2]]) -> f64 {
    let mut sum = 0.0;
    for i in 0..ring.len() {
        let a = ring[i];
        let b = ring[(i + 1) % ring.len()];
        sum += a[0] * b[1] - b[0] * a[1];
    }
    sum * 0.5
}
pub(crate) fn triangle_area_2d(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> f64 {
    ((b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])).abs() * 0.5
}
pub(crate) fn point(mesh: &skpwright::Mesh, index: u32) -> Result<[f64; 3], FaceSkip> {
    mesh.vertices
        .get(index as usize)
        .copied()
        .ok_or(FaceSkip::Malformed)
}
pub(crate) fn unit(value: [f64; 3]) -> Option<[f64; 3]> {
    let length = (value[0] * value[0] + value[1] * value[1] + value[2] * value[2]).sqrt();
    if !length.is_finite() || length < 1e-12 {
        return None;
    }
    Some([value[0] / length, value[1] / length, value[2] / length])
}
pub(crate) fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
pub(crate) fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
/// Row-major 4x4 point transform (`p' = M · [p, 1]`).
pub(crate) fn apply_point(m: &[f64; 16], p: [f64; 3]) -> [f64; 3] {
    [
        m[0] * p[0] + m[1] * p[1] + m[2] * p[2] + m[3],
        m[4] * p[0] + m[5] * p[1] + m[6] * p[2] + m[7],
        m[8] * p[0] + m[9] * p[1] + m[10] * p[2] + m[11],
    ]
}
/// Row-major 4x4 direction transform (no translation).
pub(crate) fn apply_direction(m: &[f64; 16], v: [f64; 3]) -> [f64; 3] {
    [
        m[0] * v[0] + m[1] * v[1] + m[2] * v[2],
        m[4] * v[0] + m[5] * v[1] + m[6] * v[2],
        m[8] * v[0] + m[9] * v[1] + m[10] * v[2],
    ]
}
/// Determinant of the upper-left 3x3 block; negative means the transform
/// mirrors, which flips face orientation.
pub fn determinant3(m: &[f64; 16]) -> f64 {
    m[0] * (m[5] * m[10] - m[6] * m[9]) - m[1] * (m[4] * m[10] - m[6] * m[8])
        + m[2] * (m[4] * m[9] - m[5] * m[8])
}
