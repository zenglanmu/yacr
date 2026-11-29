#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn multiply(left: [[f64; 4]; 4], right: &[[f64; 4]; 4]) -> [[f64; 4]; 4] {
    let mut out = [[0.0f64; 4]; 4];
    for (row, output) in out.iter_mut().enumerate() {
        for (column, value) in output.iter_mut().enumerate() {
            *value = (0..4).map(|k| left[row][k] * right[k][column]).sum();
        }
    }
    out
}
pub(crate) fn apply(matrix: &[[f64; 4]; 4], point: Point3) -> Point3 {
    Point3 {
        x: matrix[0][0] * point.x + matrix[0][1] * point.y + matrix[0][2] * point.z + matrix[0][3],
        y: matrix[1][0] * point.x + matrix[1][1] * point.y + matrix[1][2] * point.z + matrix[1][3],
        z: matrix[2][0] * point.x + matrix[2][1] * point.y + matrix[2][2] * point.z + matrix[2][3],
    }
}
/// glTF (+Y up, right-handed) -> CAD (+Z up, right-handed).
pub(crate) fn to_cad_frame(point: Point3) -> Point3 {
    Point3 {
        x: point.x,
        y: -point.z,
        z: point.y,
    }
}
/// The inverse-transpose of the affine's linear part, or `None` when singular.
pub(crate) fn normal_matrix(matrix: &[[f64; 4]; 4]) -> Option<[[f64; 3]; 3]> {
    let a = [
        [matrix[0][0], matrix[0][1], matrix[0][2]],
        [matrix[1][0], matrix[1][1], matrix[1][2]],
        [matrix[2][0], matrix[2][1], matrix[2][2]],
    ];
    let det = a[0][0] * (a[1][1] * a[2][2] - a[1][2] * a[2][1])
        - a[0][1] * (a[1][0] * a[2][2] - a[1][2] * a[2][0])
        + a[0][2] * (a[1][0] * a[2][1] - a[1][1] * a[2][0]);
    if !det.is_finite() || det.abs() <= f64::EPSILON {
        return None;
    }
    let inv = 1.0 / det;
    let cofactor = [
        [
            (a[1][1] * a[2][2] - a[1][2] * a[2][1]) * inv,
            (a[1][2] * a[2][0] - a[1][0] * a[2][2]) * inv,
            (a[1][0] * a[2][1] - a[1][1] * a[2][0]) * inv,
        ],
        [
            (a[0][2] * a[2][1] - a[0][1] * a[2][2]) * inv,
            (a[0][0] * a[2][2] - a[0][2] * a[2][0]) * inv,
            (a[0][1] * a[2][0] - a[0][0] * a[2][1]) * inv,
        ],
        [
            (a[0][1] * a[1][2] - a[0][2] * a[1][1]) * inv,
            (a[0][2] * a[1][0] - a[0][0] * a[1][2]) * inv,
            (a[0][0] * a[1][1] - a[0][1] * a[1][0]) * inv,
        ],
    ];
    cofactor
        .iter()
        .flatten()
        .all(|value| value.is_finite())
        .then_some(cofactor)
}
pub(crate) fn transform_normals(normals: &[Point3], matrix: &[[f64; 3]; 3]) -> Vec<Point3> {
    normals
        .iter()
        .map(|normal| {
            let transformed = Point3 {
                x: matrix[0][0] * normal.x + matrix[0][1] * normal.y + matrix[0][2] * normal.z,
                y: matrix[1][0] * normal.x + matrix[1][1] * normal.y + matrix[1][2] * normal.z,
                z: matrix[2][0] * normal.x + matrix[2][1] * normal.y + matrix[2][2] * normal.z,
            };
            let cad = to_cad_frame(transformed);
            let length = (cad.x * cad.x + cad.y * cad.y + cad.z * cad.z).sqrt();
            if length.is_finite() && length > 0.0 {
                Point3 {
                    x: cad.x / length,
                    y: cad.y / length,
                    z: cad.z / length,
                }
            } else {
                Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                }
            }
        })
        .collect()
}
pub(crate) fn index_to_u32(base: usize, index: u32) -> CadResult<u32> {
    u32::try_from(base + index as usize)
        .map_err(|_| CadError::InvalidInput("glTF mesh exceeds the u32 index range".into()))
}
pub(crate) fn is_zero_area(triangle: [u32; 3], vertices: &[Point3]) -> bool {
    let p0 = vertices[triangle[0] as usize];
    let p1 = vertices[triangle[1] as usize];
    let p2 = vertices[triangle[2] as usize];
    let ux = p1.x - p0.x;
    let uy = p1.y - p0.y;
    let uz = p1.z - p0.z;
    let vx = p2.x - p0.x;
    let vy = p2.y - p0.y;
    let vz = p2.z - p0.z;
    let cx = uy * vz - uz * vy;
    let cy = uz * vx - ux * vz;
    let cz = ux * vy - uy * vx;
    cx == 0.0 && cy == 0.0 && cz == 0.0
}
