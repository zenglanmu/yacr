#![allow(unused_imports, unused_macros)]
use super::*;

/// Build one planar face region from its source key.
///
/// The region must be a single disk: exactly one boundary loop and every
/// boundary vertex on one plane. A disjoint multi-region key, a hole, or a
/// non-planar region is refused by name instead of picking an arbitrary loop.
pub fn face_region(mesh: &WeldedMesh, key: &str) -> CadResult<FaceRegion> {
    let triangles = face_region_triangles(mesh, key)?;
    let loops = region_boundary_loops(mesh, &triangles)?;
    let boundary = match loops.as_slice() {
        [one] => one.clone(),
        _ => {
            return Err(unsupported(
                "mesh.region_not_disk",
                format!(
                    "source face {key:?} has {} boundary loops; a press/pull region must be a \
                     single disk",
                    loops.len()
                ),
            ))
        }
    };
    let points: Vec<Point3> = boundary
        .iter()
        .map(|index| mesh.vertices[*index as usize])
        .collect();
    let normal = newell_normal(&points);
    let length = (normal.x * normal.x + normal.y * normal.y + normal.z * normal.z).sqrt();
    if length <= 1e-12 {
        return Err(unsupported(
            "mesh.region_degenerate",
            format!("source face {key:?} has a zero-area boundary loop"),
        ));
    }
    let normal = Point3 {
        x: normal.x / length,
        y: normal.y / length,
        z: normal.z / length,
    };
    let area = length / 2.0;
    let deviation = plane_deviation(&points, normal);
    let diagonal = bbox_diagonal(&points);
    if deviation > 1e-6 * diagonal.max(1.0) {
        return Err(unsupported(
            "mesh.region_not_planar",
            format!(
                "source face {key:?} deviates {deviation} from its plane (tolerance {})",
                1e-6 * diagonal.max(1.0)
            ),
        ));
    }
    Ok(FaceRegion {
        key: key.to_string(),
        triangles,
        boundary,
        normal,
        area,
    })
}
/// Boundary loop direction and normal for a **union of source keys** (one disk).
pub fn face_region_union(mesh: &WeldedMesh, keys: &[&str]) -> CadResult<FaceRegion> {
    if keys.is_empty() {
        return Err(invalid("mesh.edit_no_faces", "no face key was selected"));
    }
    let mut triangles: Vec<usize> = Vec::new();
    for key in keys {
        let mut rows = face_region_triangles(mesh, key)?;
        rows.retain(|index| !triangles.contains(index));
        triangles.extend(rows);
    }
    if triangles.is_empty() {
        return Err(unsupported(
            "mesh.face_not_found",
            "the selected face keys address no triangles",
        ));
    }
    let loops = region_boundary_loops(mesh, &triangles)?;
    let boundary = match loops.as_slice() {
        [one] => one.clone(),
        _ => {
            return Err(unsupported(
                "mesh.region_not_disk",
                format!(
                    "the selected face union has {} boundary loops; a press/pull region must be \
                     a single disk",
                    loops.len()
                ),
            ))
        }
    };
    let points: Vec<Point3> = boundary
        .iter()
        .map(|index| mesh.vertices[*index as usize])
        .collect();
    let normal = newell_normal(&points);
    let length = (normal.x * normal.x + normal.y * normal.y + normal.z * normal.z).sqrt();
    if length <= 1e-12 {
        return Err(unsupported(
            "mesh.region_degenerate",
            "the selected face union has a zero-area boundary loop",
        ));
    }
    let normal = Point3 {
        x: normal.x / length,
        y: normal.y / length,
        z: normal.z / length,
    };
    let area = length / 2.0;
    let deviation = plane_deviation(&points, normal);
    let diagonal = bbox_diagonal(&points);
    if deviation > 1e-6 * diagonal.max(1.0) {
        return Err(unsupported(
            "mesh.region_not_planar",
            format!(
                "the selected face union deviates {deviation} from its plane (tolerance {})",
                1e-6 * diagonal.max(1.0)
            ),
        ));
    }
    Ok(FaceRegion {
        key: keys.join(","),
        triangles,
        boundary,
        normal,
        area,
    })
}
/// Newell normal (not normalised).
pub fn newell_normal(points: &[Point3]) -> Point3 {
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
    normal
}
pub(crate) fn plane_deviation(points: &[Point3], normal: Point3) -> f64 {
    let count = points.len() as f64;
    let centroid = points.iter().fold(
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        |sum, point| Point3 {
            x: sum.x + point.x,
            y: sum.y + point.y,
            z: sum.z + point.z,
        },
    );
    let centroid = Point3 {
        x: centroid.x / count,
        y: centroid.y / count,
        z: centroid.z / count,
    };
    points
        .iter()
        .map(|point| {
            ((point.x - centroid.x) * normal.x
                + (point.y - centroid.y) * normal.y
                + (point.z - centroid.z) * normal.z)
                .abs()
        })
        .fold(0.0, f64::max)
}
pub(crate) fn bbox_diagonal(points: &[Point3]) -> f64 {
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
    ((max.x - min.x).powi(2) + (max.y - min.y).powi(2) + (max.z - min.z).powi(2)).sqrt()
}
