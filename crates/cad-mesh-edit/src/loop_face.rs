//! A planar face created from a closed coplanar edge loop (SketchUp's "drawing
//! the last edge creates a face" behaviour).
//!
//! The product is one open `Mesh` row whose triangles all carry one stable
//! `Mesh.face_sources` key, so the face is selectable, addressable by `PAINT`
//! and visible in Entity Info. It is **not** a closed body: press/pull and face
//! move still require a closed 2-manifold and refuse this row.

use cad_domain::{CadResult, Mesh, Point3, Revision, SubElementId};

use crate::split::{ear_clip, plane_basis, signed_area};
use crate::topology::newell_normal;
use crate::{invalid, unsupported};

/// A face built from a closed edge loop.
#[derive(Debug, Clone, PartialEq)]
pub struct LoopFace {
    /// The single open face row.
    pub mesh: Mesh,
    /// The stable key every triangle carries.
    pub key: String,
    /// The outward normal chosen for the row (the horizontal case faces +Z).
    pub normal: Point3,
}

/// Build one planar face from the ordered edge-loop vertices.
///
/// The loop must be a simple, planar polygon with at least three distinct
/// vertices. Consecutive duplicates and a repeated closing vertex are dropped;
/// any other duplicate, a self-intersection, a non-planar loop or a zero-area
/// loop refuses by name. A horizontal loop is oriented so its normal points
/// `+Z` (the top-view front), a non-horizontal loop keeps the Newell order.
pub fn face_from_loop(points: &[Point3]) -> CadResult<LoopFace> {
    if points.len() < 3 {
        return Err(invalid(
            "mesh.loop_too_short",
            "a face loop needs at least three vertices",
        ));
    }
    if !points.iter().all(|p| finite(*p)) {
        return Err(invalid(
            "mesh.loop_non_finite",
            "a loop vertex is not finite",
        ));
    }
    let mut ring: Vec<Point3> = Vec::with_capacity(points.len());
    for point in points {
        if ring.last().is_some_and(|previous| same(*previous, *point)) {
            continue;
        }
        if ring.iter().any(|existing| same(*existing, *point)) {
            return Err(invalid(
                "mesh.loop_duplicate_vertex",
                "the loop repeats a non-consecutive vertex",
            ));
        }
        ring.push(*point);
    }
    if ring.len() >= 2 && same(ring[0], *ring.last().expect("non-empty")) {
        ring.pop();
    }
    if ring.len() < 3 {
        return Err(invalid(
            "mesh.loop_too_short",
            "the loop collapses to fewer than three vertices",
        ));
    }
    let scale = ring.iter().fold(1.0_f64, |max, p| {
        max.max(p.x.abs()).max(p.y.abs()).max(p.z.abs())
    });
    let tolerance = 1e-6 * scale;
    let mut normal = unit(newell_normal(&ring)).ok_or_else(|| {
        invalid(
            "mesh.loop_degenerate",
            "the loop has no area, so it has no face plane",
        )
    })?;
    let origin = ring[0];
    for point in &ring {
        if dot(sub(*point, origin), normal).abs() > tolerance {
            return Err(unsupported(
                "mesh.loop_not_planar",
                "the loop vertices are not on one plane",
            ));
        }
    }
    let (u, v) = plane_basis(normal);
    let mut flat: Vec<[f64; 2]> = ring
        .iter()
        .map(|point| {
            let d = sub(*point, origin);
            [dot(d, u), dot(d, v)]
        })
        .collect();
    // A horizontal face points up in the plan view (the side the user sees).
    if normal.z < 0.0 && normal.z.abs() >= normal.x.abs().max(normal.y.abs()) {
        ring.reverse();
        flat.reverse();
        normal = Point3 {
            x: -normal.x,
            y: -normal.y,
            z: -normal.z,
        };
    }
    if signed_area(&flat).abs() <= 1e-18 * scale * scale {
        return Err(invalid(
            "mesh.loop_degenerate",
            "the loop encloses zero area",
        ));
    }
    if !is_simple(&flat) {
        return Err(unsupported(
            "mesh.loop_self_intersecting",
            "the loop crosses itself, so it is not one face",
        ));
    }
    let triangles: Vec<[u32; 3]> = ear_clip(&flat)
        .ok_or_else(|| {
            unsupported(
                "mesh.loop_triangulation",
                "the loop is not a simple polygon that ear clipping can triangulate",
            )
        })?
        .into_iter()
        .map(|triangle| [triangle[0] as u32, triangle[1] as u32, triangle[2] as u32])
        .collect();
    let key = loop_key(&ring);
    let source = SubElementId {
        source_key: key.clone(),
        topology_revision: Revision(0),
    };
    let triangle_count = triangles.len();
    let mesh = Mesh {
        vertices: ring,
        triangles,
        normals: Vec::new(),
        face_sources: vec![Some(source); triangle_count],
        colors: Vec::new(),
        uvs: Vec::new(),
        texture: None,
        pbr: None,
    };
    Ok(LoopFace { mesh, key, normal })
}

/// The stable key for one loop: order-independent FNV-1a over the sorted vertex
/// bits. The same loop drawn clockwise or starting elsewhere gets the same key.
pub fn loop_key(points: &[Point3]) -> String {
    let mut bits: Vec<[u64; 3]> = points
        .iter()
        .map(|point| {
            [
                canonical_bits(point.x),
                canonical_bits(point.y),
                canonical_bits(point.z),
            ]
        })
        .collect();
    bits.sort();
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for point in bits {
        for value in point {
            for byte in value.to_le_bytes() {
                hash ^= u64::from(byte);
                hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
            }
        }
    }
    format!("loop:face:{hash:016x}")
}

fn canonical_bits(value: f64) -> u64 {
    if value == 0.0 {
        0.0f64.to_bits()
    } else {
        value.to_bits()
    }
}

fn is_simple(points: &[[f64; 2]]) -> bool {
    let count = points.len();
    for left in 0..count {
        let left_next = (left + 1) % count;
        for right in (left + 1)..count {
            let right_next = (right + 1) % count;
            if left == right || left_next == right || right_next == left {
                continue;
            }
            if segments_cross(
                points[left],
                points[left_next],
                points[right],
                points[right_next],
            ) {
                return false;
            }
        }
    }
    true
}

fn segments_cross(a: [f64; 2], b: [f64; 2], c: [f64; 2], d: [f64; 2]) -> bool {
    let o1 = orientation(a, b, c);
    let o2 = orientation(a, b, d);
    let o3 = orientation(c, d, a);
    let o4 = orientation(c, d, b);
    (o1 * o2 < 0.0) && (o3 * o4 < 0.0)
}

fn orientation(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

fn finite(point: Point3) -> bool {
    point.x.is_finite() && point.y.is_finite() && point.z.is_finite()
}

fn same(a: Point3, b: Point3) -> bool {
    (a.x - b.x).abs() <= 1e-9 && (a.y - b.y).abs() <= 1e-9 && (a.z - b.z).abs() <= 1e-9
}

fn sub(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x - b.x,
        y: a.y - b.y,
        z: a.z - b.z,
    }
}

fn dot(a: Point3, b: Point3) -> f64 {
    a.x * b.x + a.y * b.y + a.z * b.z
}

fn unit(a: Point3) -> Option<Point3> {
    let length = dot(a, a).sqrt();
    (length > 1e-12).then(|| Point3 {
        x: a.x / length,
        y: a.y / length,
        z: a.z / length,
    })
}
