#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn hit_validated(
    ray: &Ray3,
    geometry: &SemanticGeometry,
    transform: &Transform3,
    options: &PickOptions,
    params: TessellationParams,
    mut profile: Option<&mut PickProfile>,
    bounds_cache: &mut PickBoundsCache,
) -> CadResult<PickOutcome> {
    let (family, sample) = if let Some(profile) = profile.as_deref_mut() {
        let family = geometry_family(geometry);
        (Some(family), profile.visit(family))
    } else {
        (None, false)
    };
    let bounds_started = sample.then(std::time::Instant::now);
    // Cheap conservative rejection before curve tessellation or mesh vertex
    // transformation. Unknown/invalid bounds deliberately fall through.
    if bounds_culling_enabled() {
        if let Some((min, max)) =
            conservative_world_bounds(cached_local_pick_bounds(geometry, bounds_cache), transform)
        {
            if !ray_intersects_expanded_bounds(ray, min, max, options.tolerance) {
                if let Some(started) = bounds_started {
                    if let Some(profile) = profile.as_deref_mut() {
                        profile.bounds_sample(started.elapsed());
                    }
                }
                if let (Some(profile), Some(family)) = (profile.as_deref_mut(), family) {
                    profile.culls[family] += 1;
                }
                #[cfg(test)]
                super::super::CULLED_BY_PICK_BOUNDS.with(|count| count.set(count.get() + 1));
                return Ok(PickOutcome::Miss);
            }
        }
    }
    if let Some(started) = bounds_started {
        if let Some(profile) = profile.as_deref_mut() {
            profile.bounds_sample(started.elapsed());
        }
    }
    if let (Some(profile), Some(family)) = (profile.as_deref_mut(), family) {
        profile.narrow[family] += 1;
    }
    #[cfg(test)]
    super::super::PICK_NARROW_CALLS.with(|count| count.set(count.get() + 1));
    let narrow_started = (sample && family != Some(FAMILY_COMPOUND)).then(std::time::Instant::now);
    let outcome = match geometry {
        SemanticGeometry::Line { start, end } => match segment_hit(
            ray,
            transform.apply_point(*start),
            transform.apply_point(*end),
            options.tolerance,
        ) {
            Some((t, offset, point)) => hit(
                t,
                offset,
                point,
                Precision::Analytic,
                GeometrySource::Analytic,
            ),
            None => PickOutcome::Miss,
        },
        SemanticGeometry::Shape { position, .. } => {
            // The glyph outline needs the font; pick the anchor point.
            let world = transform.apply_point(*position);
            match segment_hit(ray, world, world, options.tolerance) {
                Some((t, offset, point)) => hit(
                    t,
                    offset,
                    point,
                    Precision::Analytic,
                    GeometrySource::Analytic,
                ),
                None => PickOutcome::Miss,
            }
        }
        SemanticGeometry::Point(p) => {
            let world = transform.apply_point(*p);
            match segment_hit(ray, world, world, options.tolerance) {
                Some((t, offset, point)) => hit(
                    t,
                    offset,
                    point,
                    Precision::Analytic,
                    GeometrySource::Analytic,
                ),
                None => PickOutcome::Miss,
            }
        }
        SemanticGeometry::Polyline { .. } => {
            let points = transform_polyline(tessellate_geometry(geometry, params), transform);
            match polyline_hit(ray, &points, options.tolerance) {
                Some((t, offset, point)) => hit(
                    t,
                    offset,
                    point,
                    tessellation_precision(options),
                    GeometrySource::Analytic,
                ),
                None => PickOutcome::Miss,
            }
        }
        SemanticGeometry::Circle { .. }
        | SemanticGeometry::Arc { .. }
        | SemanticGeometry::Ellipse { .. }
        | SemanticGeometry::Spline { .. }
        | SemanticGeometry::Text { .. }
        // ADR-0055: an `ATTDEF` tessellates to the text placeholder box, so it
        // picks like text.
        | SemanticGeometry::AttributeDefinition(_)
        // A mask tessellates to its closed boundary polygon, so it picks like a
        // polyline. A raster image has no analytic pick outline in this build
        // (the representation layer draws it), so it tessellates to no points
        // and honestly misses here rather than fabricating a hit.
        | SemanticGeometry::Mask { .. }
        | SemanticGeometry::Image { .. } => {
            let points = transform_polyline(tessellate_geometry(geometry, params), transform);
            match polyline_hit(ray, &points, options.tolerance) {
                Some((t, offset, point)) => hit(
                    t,
                    offset,
                    point,
                    tessellation_precision(options),
                    GeometrySource::Analytic,
                ),
                None => PickOutcome::Miss,
            }
        }
        SemanticGeometry::Mesh(mesh) => match mesh_hit(ray, mesh, transform, options) {
            Some((t, point, triangle)) => {
                let (sub_element, sub_element_reason) =
                    mesh_sub_element(mesh, triangle, transform, point, options.tolerance);
                PickOutcome::Hit(GeometryHit {
                    point,
                    distance: t,
                    offset: 0.0,
                    precision: Precision::Analytic,
                    geometry_source: GeometrySource::DirectMesh,
                    sub_element,
                    sub_element_reason,
                })
            }
            None => PickOutcome::Miss,
        },
        // A body's display cache is exactly what the user sees, so it is what
        // the pick ray tests: the cached tessellation like a `Mesh`, plus its
        // edge polylines like a `Polyline`, keeping the nearest hit. A body with
        // no display geometry honestly misses; no analytic surface is invented
        // from the display. A display triangle resolves its face identity only
        // through the cached `face_sources` (populated from the B-rep face map
        // by the tessellator); a cache without that mapping reports the helper's
        // `mesh-face-source*` reason instead of inventing a face.
        SemanticGeometry::Body3d(body) => {
            // The display cache's own verdicts, never upgraded: a kernel-derived
            // cache is a `KernelMesh`, a display-only one a `DirectMesh`, and the
            // stored precision (approximate when tessellated) is carried through
            // unchanged — exactly what the representation lane reports.
            let geometry_source = if body.is_exact() {
                GeometrySource::KernelMesh
            } else {
                GeometrySource::DirectMesh
            };
            let mut best: Option<GeometryHit> = None;
            let display = &body.display;
            if let Some((t, point, triangle)) = mesh_hit(ray, &display.mesh, transform, options) {
                let (sub_element, sub_element_reason) = mesh_sub_element(
                    &display.mesh,
                    triangle,
                    transform,
                    point,
                    options.tolerance,
                );
                best = Some(GeometryHit {
                    point,
                    distance: t,
                    offset: 0.0,
                    precision: display.precision.clone(),
                    geometry_source: geometry_source.clone(),
                    sub_element,
                    sub_element_reason,
                });
            }
            for edge in &display.edges {
                let points = transform_polyline(edge.clone(), transform);
                if let Some((t, offset, point)) = polyline_hit(ray, &points, options.tolerance) {
                    let better = best
                        .as_ref()
                        .map(|b| (t, offset) < (b.distance, b.offset))
                        .unwrap_or(true);
                    if better {
                        best = Some(GeometryHit {
                            point,
                            distance: t,
                            offset,
                            precision: display.precision.clone(),
                            geometry_source: geometry_source.clone(),
                            sub_element: stored_edge_sub_element(
                                edge,
                                &display.mesh,
                                transform,
                                point,
                                options.tolerance,
                            ),
                            sub_element_reason: None,
                        });
                    }
                }
            }
            match best {
                Some(hit) => PickOutcome::Hit(hit),
                None => PickOutcome::Miss,
            }
        }
        SemanticGeometry::Compound(children) => {
            let mut best: Option<GeometryHit> = None;
            let mut unsupported: Option<&'static str> = None;
            for child in children {
                match hit_validated(
                    ray,
                    child,
                    transform,
                    options,
                    params,
                    profile.as_deref_mut(),
                    bounds_cache,
                )? {
                    PickOutcome::Hit(hit) => {
                        let better = best
                            .as_ref()
                            .map(|b| (hit.distance, hit.offset) < (b.distance, b.offset))
                            .unwrap_or(true);
                        if better {
                            best = Some(hit);
                        }
                    }
                    PickOutcome::Miss => {}
                    PickOutcome::Unsupported(reason) => unsupported = Some(reason),
                }
            }
            match best {
                // A compound keeps the winning child's sub-element/reason so a
                // mesh face inside a HATCH/compound selection stays addressable.
                Some(hit) => PickOutcome::Hit(GeometryHit {
                    geometry_source: GeometrySource::Analytic,
                    ..hit
                }),
                None if unsupported.is_some() => PickOutcome::Unsupported("compound-unsupported"),
                None => PickOutcome::Miss,
            }
        }
        // A dimension picks through its display children, exactly like a
        // compound (ADR 0017 A.8).
        SemanticGeometry::Dimension(dimension) => {
            let mut best: Option<GeometryHit> = None;
            let mut unsupported: Option<&'static str> = None;
            for child in dimension.display() {
                match hit_validated(
                    ray,
                    child,
                    transform,
                    options,
                    params,
                    profile.as_deref_mut(),
                    bounds_cache,
                )? {
                    PickOutcome::Hit(hit) => {
                        let better = best
                            .as_ref()
                            .map(|b| (hit.distance, hit.offset) < (b.distance, b.offset))
                            .unwrap_or(true);
                        if better {
                            best = Some(hit);
                        }
                    }
                    PickOutcome::Miss => {}
                    PickOutcome::Unsupported(reason) => unsupported = Some(reason),
                }
            }
            match best {
                Some(hit) => PickOutcome::Hit(GeometryHit {
                    geometry_source: GeometrySource::Analytic,
                    ..hit
                }),
                None if unsupported.is_some() => PickOutcome::Unsupported("dimension-unsupported"),
                None => PickOutcome::Miss,
            }
        }
        // A hatch picks through its display children exactly like a compound,
        // so the fill mesh (and therefore the interior) stays selectable
        // (ADR 0018 E).
        SemanticGeometry::Hatch(hatch) => {
            let mut best: Option<GeometryHit> = None;
            let mut unsupported: Option<&'static str> = None;
            for child in hatch.display() {
                match hit_validated(
                    ray,
                    child,
                    transform,
                    options,
                    params,
                    profile.as_deref_mut(),
                    bounds_cache,
                )? {
                    PickOutcome::Hit(hit) => {
                        let better = best
                            .as_ref()
                            .map(|b| (hit.distance, hit.offset) < (b.distance, b.offset))
                            .unwrap_or(true);
                        if better {
                            best = Some(hit);
                        }
                    }
                    PickOutcome::Miss => {}
                    PickOutcome::Unsupported(reason) => unsupported = Some(reason),
                }
            }
            match best {
                Some(hit) => PickOutcome::Hit(GeometryHit {
                    geometry_source: GeometrySource::Analytic,
                    ..hit
                }),
                None if unsupported.is_some() => PickOutcome::Unsupported("hatch-unsupported"),
                None => PickOutcome::Miss,
            }
        }
        // A multileader picks through its display children exactly like the
        // compound it used to be, so any leader path/arrowhead/dogleg/text hit
        // selects the whole entity (ADR 0019 decision G).
        SemanticGeometry::MultiLeader(multileader) => {
            let mut best: Option<GeometryHit> = None;
            let mut unsupported: Option<&'static str> = None;
            for child in multileader.display() {
                match hit_validated(
                    ray,
                    child,
                    transform,
                    options,
                    params,
                    profile.as_deref_mut(),
                    bounds_cache,
                )? {
                    PickOutcome::Hit(hit) => {
                        let better = best
                            .as_ref()
                            .map(|b| (hit.distance, hit.offset) < (b.distance, b.offset))
                            .unwrap_or(true);
                        if better {
                            best = Some(hit);
                        }
                    }
                    PickOutcome::Miss => {}
                    PickOutcome::Unsupported(reason) => unsupported = Some(reason),
                }
            }
            match best {
                Some(hit) => PickOutcome::Hit(GeometryHit {
                    geometry_source: GeometrySource::Analytic,
                    ..hit
                }),
                None if unsupported.is_some() => {
                    PickOutcome::Unsupported("multileader-unsupported")
                }
                None => PickOutcome::Miss,
            }
        }
        SemanticGeometry::Insert { .. } => PickOutcome::Unsupported("insert-not-expanded"),
        // A table picks through its display children exactly like the compound
        // it used to be: any grid line or cell text hit selects the entity.
        SemanticGeometry::Table(table) => {
            let mut best: Option<GeometryHit> = None;
            let mut unsupported: Option<&'static str> = None;
            for child in table.display() {
                match hit_validated(
                    ray,
                    child,
                    transform,
                    options,
                    params,
                    profile.as_deref_mut(),
                    bounds_cache,
                )? {
                    PickOutcome::Hit(hit) => {
                        let better = best
                            .as_ref()
                            .map(|b| (hit.distance, hit.offset) < (b.distance, b.offset))
                            .unwrap_or(true);
                        if better {
                            best = Some(hit);
                        }
                    }
                    PickOutcome::Miss => {}
                    PickOutcome::Unsupported(reason) => unsupported = Some(reason),
                }
            }
            match best {
                Some(hit) => PickOutcome::Hit(GeometryHit {
                    geometry_source: GeometrySource::Analytic,
                    ..hit
                }),
                None if unsupported.is_some() => PickOutcome::Unsupported("table-unsupported"),
                None => PickOutcome::Miss,
            }
        }
        // Point clouds are display-only in this build: pick their transformed
        // AABB conservatively so an attached cloud can be selected/moved/scaled
        // without pretending individual points were tested.
        SemanticGeometry::PointCloud {
            visible,
            transform: cloud_transform,
            bounds_min,
            bounds_max,
            ..
        } => {
            if !*visible {
                PickOutcome::Miss
            } else {
                let combined = transform.matrix_mul(cloud_transform);
                match crate::pick::bounds::transformed_box_corners(&combined, *bounds_min, *bounds_max)
                {
                    Some((min, max)) => {
                        match ray_box_entry(ray, min, max, options.tolerance) {
                            Some((t, point)) => hit(
                                t,
                                0.0,
                                point,
                                Precision::Approximate { error_bound: None },
                                GeometrySource::UserPoints,
                            ),
                            None => PickOutcome::Miss,
                        }
                    }
                    None => PickOutcome::Miss,
                }
            }
        }
        SemanticGeometry::Opaque { .. } => PickOutcome::Unsupported("opaque"),
    };
    if let Some(started) = narrow_started {
        if let Some(profile) = profile {
            profile.precise_sample(started.elapsed());
        }
    }
    Ok(outcome)
}

/// Entry point of a ray into a tolerance-expanded axis-aligned box. Returns
/// `(parameter, point)` or `None` when the ray misses or the box is degenerate.
fn ray_box_entry(ray: &Ray3, min: Point3, max: Point3, tolerance: f64) -> Option<(f64, Point3)> {
    let mut near = 0.0f64;
    let mut far = f64::INFINITY;
    for (origin, direction, low, high) in [
        (
            ray.origin.x,
            ray.direction.x,
            min.x - tolerance,
            max.x + tolerance,
        ),
        (
            ray.origin.y,
            ray.direction.y,
            min.y - tolerance,
            max.y + tolerance,
        ),
        (
            ray.origin.z,
            ray.direction.z,
            min.z - tolerance,
            max.z + tolerance,
        ),
    ] {
        if !origin.is_finite() || !direction.is_finite() || !low.is_finite() || !high.is_finite() {
            return None;
        }
        if direction == 0.0 {
            if origin < low || origin > high {
                return None;
            }
        } else {
            let a = (low - origin) / direction;
            let b = (high - origin) / direction;
            near = near.max(a.min(b));
            far = far.min(a.max(b));
            if near > far {
                return None;
            }
        }
    }
    if far < 0.0 {
        return None;
    }
    let t = near.max(0.0);
    Some((t, add(ray.origin, scale3(ray.direction, t))))
}
