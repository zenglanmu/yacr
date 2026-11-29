#![allow(unused_imports, unused_macros)]
use super::*;

/// Precise closest-hit query over many items.
///
/// Returns the hit with the smallest ray distance, never the first found, plus
/// the list of items that could not be tested. Degenerate rays and tolerances
/// are errors.
pub fn pick_closest(
    ray: &Ray3,
    items: &[PickItem],
    options: &PickOptions,
) -> CadResult<PickReport> {
    pick_closest_borrowed(
        ray,
        items
            .iter()
            .map(|item| (&item.source, &item.geometry, &item.transform)),
        options,
    )
}
/// Identical precise picking over borrowed geometry; callers need not deep-copy
/// large compounds just to perform a read-only query. Iterator order defines
/// the same stable tie handling as [`pick_closest`].
pub fn pick_closest_borrowed<'a>(
    ray: &Ray3,
    items: impl IntoIterator<Item = (&'a SelectionRef, &'a SemanticGeometry, &'a Transform3)>,
    options: &PickOptions,
) -> CadResult<PickReport> {
    validate_ray(ray)?;
    options.validate()?;
    let mut report = PickReport::default();
    let mut best: Option<PickHit> = None;
    let params = TessellationParams {
        tolerance: options.tolerance,
        max_segments: MAX_PICK_SEGMENTS,
        ..TessellationParams::default()
    };
    let mut profile = pick_profile_enabled().then(PickProfile::default);
    let mut bounds_cache = PickBoundsCache::new();
    for (item_source, geometry, transform) in items {
        match hit_validated(
            ray,
            geometry,
            transform,
            options,
            params,
            profile.as_mut(),
            &mut bounds_cache,
        )? {
            PickOutcome::Hit(hit) => {
                // Identity is `entity + instance + sub-element`. The item names
                // the entity/instance; the geometry resolves the sub-element. A
                // caller that already narrowed the item to a sub-element keeps
                // its exact identity (the geometry cannot silently re-target it).
                let mut source = item_source.clone();
                let mut sub_element_reason = hit.sub_element_reason;
                if source.sub_element.is_none() {
                    source.sub_element = hit.sub_element;
                }
                if source.sub_element.is_some() {
                    // A resolved identity has no unresolved-sub-element reason.
                    sub_element_reason = None;
                }
                let candidate = PickHit {
                    source,
                    point: hit.point,
                    distance: hit.distance,
                    offset: hit.offset,
                    precision: hit.precision,
                    geometry_source: hit.geometry_source,
                    sub_element_reason,
                };
                // Closest depth wins; at equal depth the smaller perpendicular
                // offset wins, so two candidates on the same plane are ordered
                // by how near the ray actually passes them.
                let better = best
                    .as_ref()
                    .map(|b| (candidate.distance, candidate.offset) < (b.distance, b.offset))
                    .unwrap_or(true);
                if better {
                    best = Some(candidate);
                }
            }
            PickOutcome::Miss => {}
            PickOutcome::Unsupported(reason) => report.skipped.push(SkippedGeometry {
                source: item_source.clone(),
                reason,
            }),
        }
    }
    report.hit = best;
    if let Some(profile) = profile {
        profile.log();
    }
    Ok(report)
}
pub(crate) fn hit(
    distance: f64,
    offset: f64,
    point: Point3,
    precision: Precision,
    geometry_source: GeometrySource,
) -> PickOutcome {
    PickOutcome::Hit(GeometryHit {
        point,
        distance,
        offset,
        precision,
        geometry_source,
        // Sub-elements belong to meshes; every other primitive is whole-object.
        sub_element: None,
        sub_element_reason: None,
    })
}
/// Map a hit triangle to its stable sub-element.
///
/// A hit close to one of the triangle's edges resolves the geometry-derived
/// edge key (P-MESH-2), so the same click target can be moved as an edge. A hit
/// nearer the interior falls back to [`Mesh::face_sources`], indexed by
/// triangle. It never invents a face id: a missing/short/`None` source yields
/// `None` plus a machine reason.
pub(crate) fn mesh_sub_element(
    mesh: &Mesh,
    triangle: usize,
    transform: &Transform3,
    point: Point3,
    tolerance: f64,
) -> (Option<SubElementId>, Option<&'static str>) {
    if let Some((key, distance)) = nearest_triangle_edge(mesh, triangle, transform, point) {
        if distance <= tolerance {
            return (
                Some(SubElementId {
                    source_key: key,
                    topology_revision: Revision(0),
                }),
                None,
            );
        }
    }
    if mesh.face_sources.is_empty() {
        return (None, Some(REASON_FACE_SOURCES_ABSENT));
    }
    match mesh.face_sources.get(triangle) {
        Some(Some(id)) => (Some(id.clone()), None),
        Some(None) => (None, Some(REASON_FACE_SOURCE_MISSING)),
        None => (None, Some(REASON_FACE_SOURCE_OUT_OF_RANGE)),
    }
}
/// The nearest triangle edge to `point`, with its geometry-derived key.
pub(crate) fn nearest_triangle_edge(
    mesh: &Mesh,
    triangle: usize,
    transform: &Transform3,
    point: Point3,
) -> Option<(String, f64)> {
    let tri = *mesh.triangles.get(triangle)?;
    let mut best: Option<(String, f64)> = None;
    for (a, b) in [(tri[0], tri[1]), (tri[1], tri[2]), (tri[2], tri[0])] {
        let (Some(pa), Some(pb)) = (mesh.vertices.get(a as usize), mesh.vertices.get(b as usize))
        else {
            continue;
        };
        let wa = transform.apply_point(*pa);
        let wb = transform.apply_point(*pb);
        let distance = point_segment_distance(point, wa, wb);
        if best.as_ref().is_none_or(|(_, current)| distance < *current) {
            best = Some((cad_domain::mesh_edge_key(*pa, *pb), distance));
        }
    }
    best
}
/// The key of the polyline segment closest to a stored-edge hit.
pub(crate) fn stored_edge_sub_element(
    edge: &[Point3],
    mesh: &Mesh,
    transform: &Transform3,
    point: Point3,
    tolerance: f64,
) -> Option<SubElementId> {
    let mut best: Option<(String, f64)> = None;
    for window in edge.windows(2) {
        let wa = transform.apply_point(window[0]);
        let wb = transform.apply_point(window[1]);
        let distance = point_segment_distance(point, wa, wb);
        if best.as_ref().is_none_or(|(_, current)| distance < *current) {
            best = Some((cad_domain::mesh_edge_key(window[0], window[1]), distance));
        }
    }
    best.filter(|(key, distance)| *distance <= tolerance && mesh_has_edge_key(mesh, key))
        .map(|(key, _)| SubElementId {
            source_key: key,
            topology_revision: Revision(0),
        })
}
/// Whether `key` names one of the mesh's welded triangle edges.
///
/// A wire-only body has no triangles, so its display polylines stay whole-body
/// targets (there is no mesh edge to move).
pub(crate) fn mesh_has_edge_key(mesh: &Mesh, key: &str) -> bool {
    mesh.triangles.iter().any(|triangle| {
        [
            (triangle[0], triangle[1]),
            (triangle[1], triangle[2]),
            (triangle[2], triangle[0]),
        ]
        .into_iter()
        .any(|(a, b)| {
            let (Some(pa), Some(pb)) =
                (mesh.vertices.get(a as usize), mesh.vertices.get(b as usize))
            else {
                return false;
            };
            cad_domain::mesh_edge_key(*pa, *pb) == key
        })
    })
}
/// Distance from a point to a finite segment.
pub(crate) fn point_segment_distance(point: Point3, a: Point3, b: Point3) -> f64 {
    let ab = Point3 {
        x: b.x - a.x,
        y: b.y - a.y,
        z: b.z - a.z,
    };
    let ap = Point3 {
        x: point.x - a.x,
        y: point.y - a.y,
        z: point.z - a.z,
    };
    let length2 = ab.x * ab.x + ab.y * ab.y + ab.z * ab.z;
    let t = if length2 <= f64::EPSILON {
        0.0
    } else {
        ((ap.x * ab.x + ap.y * ab.y + ap.z * ab.z) / length2).clamp(0.0, 1.0)
    };
    let closest = Point3 {
        x: a.x + ab.x * t,
        y: a.y + ab.y * t,
        z: a.z + ab.z * t,
    };
    let dx = point.x - closest.x;
    let dy = point.y - closest.y;
    let dz = point.z - closest.z;
    (dx * dx + dy * dy + dz * dz).sqrt()
}
pub(crate) fn tessellation_precision(options: &PickOptions) -> Precision {
    Precision::Approximate {
        error_bound: Some(options.tolerance),
    }
}
pub(crate) fn transform_polyline(points: Vec<Point3>, transform: &Transform3) -> Vec<Point3> {
    points
        .into_iter()
        .map(|p| transform.apply_point(p))
        .collect()
}
/// Hit test a polyline (already in world coordinates) and return the closest
/// `(t, perpendicular offset, point)`; an empty or single-point list is `None`.
pub(crate) fn polyline_hit(
    ray: &Ray3,
    points: &[Point3],
    tolerance: f64,
) -> Option<(f64, f64, Point3)> {
    let mut best: Option<(f64, f64, Point3)> = None;
    for window in points.windows(2) {
        if let Some((t, point, dist)) = ray_segment_closest(ray, window[0], window[1]) {
            if t < 0.0 {
                continue;
            }
            if dist <= tolerance {
                let better = best.as_ref().map(|(bt, _, _)| t < *bt).unwrap_or(true);
                if better {
                    best = Some((t, dist, point));
                }
            }
        }
    }
    best
}
/// Hit test a single segment and return `(t, perpendicular offset, point)`,
/// requiring `t >= 0` and the distance within tolerance.
pub(crate) fn segment_hit(
    ray: &Ray3,
    a: Point3,
    b: Point3,
    tolerance: f64,
) -> Option<(f64, f64, Point3)> {
    let (t, point, dist) = ray_segment_closest(ray, a, b)?;
    if t < 0.0 || dist > tolerance {
        return None;
    }
    Some((t, dist, point))
}
/// Hit test a mesh and return the closest `(t, world point, triangle index)`.
///
/// The triangle index is the index into [`Mesh::triangles`] (and therefore into
/// [`Mesh::face_sources`]), so the caller can map it to a stable sub-element.
pub(crate) fn mesh_hit(
    ray: &Ray3,
    mesh: &Mesh,
    transform: &Transform3,
    options: &PickOptions,
) -> Option<(f64, Point3, usize)> {
    let mut best: Option<(f64, Point3, usize)> = None;
    let vertices: Vec<Point3> = mesh
        .vertices
        .iter()
        .map(|v| transform.apply_point(*v))
        .collect();
    for (triangle, tri) in mesh.triangles.iter().enumerate() {
        let (ia, ib, ic) = (tri[0] as usize, tri[1] as usize, tri[2] as usize);
        if ia >= vertices.len() || ib >= vertices.len() || ic >= vertices.len() {
            // A malformed index is skipped, never treated as a hit.
            continue;
        }
        if let Some(t) = ray_triangle(
            ray,
            vertices[ia],
            vertices[ib],
            vertices[ic],
            options.back_faces,
        ) {
            let better = best.as_ref().map(|(bt, _, _)| t < *bt).unwrap_or(true);
            if better {
                best = Some((t, add(ray.origin, scale3(ray.direction, t)), triangle));
            }
        }
    }
    best
}
