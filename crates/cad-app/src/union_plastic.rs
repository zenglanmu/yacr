
/// Exact plastic modulus of the unified region set about the equal-area axis
/// perpendicular to `direction`.
fn union_plastic(
    regions: &[ExactRegion],
    direction: [f64; 2],
    total_area: f64,
    total_moment: f64,
) -> Option<f64> {
    if !(total_area.is_finite() && total_area > 0.0) {
        return None;
    }
    let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
    for region in regions {
        let (min, max) = region.bounds(direction);
        low = low.min(min);
        high = high.max(max);
    }
    if !(low.is_finite() && high.is_finite() && high > low) {
        return None;
    }
    for _ in 0..100 {
        let mid = (low + high) * 0.5;
        let above: f64 = regions
            .iter()
            .map(|region| region.area_above(direction, mid))
            .sum();
        if above > total_area * 0.5 {
            low = mid;
        } else {
            high = mid;
        }
    }
    let split = (low + high) * 0.5;
    let area_above: f64 = regions
        .iter()
        .map(|region| region.area_above(direction, split))
        .sum();
    let moment_above: f64 = regions
        .iter()
        .map(|region| region.moment_above(direction, split))
        .sum();
    let z = 2.0 * moment_above + split * (total_area - 2.0 * area_above) - total_moment;
    (z.is_finite() && z > 0.0).then_some(z)
}

/// Exact `(Sx, Sy, S1, S2, Zx, Zy, Z1, Z2)` for the unified exact regions.
fn exact_union_props(
    regions: &[ExactRegion],
    inertia: &PlanarInertia,
    principal: &PrincipalAxes,
    total: &PlanarMoments,
) -> Option<SectionModuli> {
    let minor_axis = principal.minor_axis();
    let major_axis = principal.major_axis;
    let extreme = |direction: [f64; 2]| {
        regions
            .iter()
            .map(|region| region.extreme(direction, inertia.centroid))
            .fold(0.0f64, f64::max)
    };
    let c_x = extreme([0.0, 1.0]);
    let c_y = extreme([1.0, 0.0]);
    let c_major = extreme(minor_axis);
    let c_minor = extreme(major_axis);
    if c_x <= 1e-12 || c_y <= 1e-12 || c_major <= 1e-12 || c_minor <= 1e-12 {
        return None;
    }
    let moment = |direction: [f64; 2]| total.first_x * direction[0] + total.first_y * direction[1];
    Some((
        inertia.inertia_x / c_x,
        inertia.inertia_y / c_y,
        principal.major / c_major,
        principal.minor / c_minor,
        union_plastic(regions, [0.0, 1.0], total.area, moment([0.0, 1.0]))?,
        union_plastic(regions, [1.0, 0.0], total.area, moment([1.0, 0.0]))?,
        union_plastic(regions, minor_axis, total.area, moment(minor_axis))?,
        union_plastic(regions, major_axis, total.area, moment(major_axis))?,
    ))
}

/// Build the unified exact path for a selection of conics and line/arc HATCH
/// loops. Any other entity (polyline, spline, sampled hatch edge) returns `None`.
fn exact_selection(
    entities: &[cad_db::DbEntity],
    regions: &[(EntityId, crate::app_massprop::MassRegion)],
    frame: WorkPlane,
    total: &PlanarMoments,
) -> Option<(Vec<ExactRegion>, PlanarMoments, &'static str)> {
    if entities.len() != regions.len() || entities.is_empty() {
        return None;
    }
    let mut exact = Vec::new();
    let mut exact_total = *total;
    let mut has_conic = false;
    let mut has_hatch = false;
    let mut has_polyline = false;
    let mut has_spline = false;
    for (entity, (_, region)) in entities.iter().zip(regions) {
        match &entity.geometry {
            SemanticGeometry::Circle { .. } | SemanticGeometry::Ellipse { .. } => {
                let region = conic_region(entity, frame)?;
                exact.push(ExactRegion::Conic {
                    conic: region.conic,
                    center: region.center,
                    sign: 1.0,
                });
                has_conic = true;
            }
            SemanticGeometry::Polyline {
                points,
                bulges,
                closed: true,
                ..
            } => {
                let mut flat = Vec::with_capacity(points.len());
                for point in points {
                    let d = Point3 {
                        x: point.x - frame.origin.x,
                        y: point.y - frame.origin.y,
                        z: point.z - frame.origin.z,
                    };
                    flat.push([dot3(d, frame.u), dot3(d, frame.v)]);
                }
                exact.push(ExactRegion::Arc(seat::arc_loop(&flat, bulges, 1.0)?));
                has_polyline = true;
            }
            SemanticGeometry::Hatch(hatch) => {
                let source = hatch.loops();
                if source.len() != region.outline_signs.len() {
                    return None;
                }
                let plane = hatch.plane();
                let (plane_u, plane_v, _) = arbitrary_axis(plane.normal);
                let hatch_plane = WorkPlane {
                    origin: plane.world_origin(),
                    u: plane_u,
                    v: plane_v,
                };
                for (loop_, sign) in source.iter().zip(&region.outline_signs) {
                    if let Some(edges) = &loop_.source_edges {
                        if edges
                            .iter()
                            .any(|edge| matches!(edge, BoundaryEdge::Spline { .. }))
                        {
                            return None;
                        }
                        let mut exact_loop = seat::from_edges(edges, *sign)?;
                        let plane = hatch.plane();
                        exact_loop.map(
                            |point| hatch_frame_point(plane, frame, point),
                            |vector| hatch_frame_vector(plane, frame, vector),
                        );
                        exact_loop.set_parity(*sign)?;
                        if edges
                            .iter()
                            .any(|edge| matches!(edge, BoundaryEdge::EllipticArc { .. }))
                        {
                            // Elliptical source edges were sampled into the
                            // stored points; replace those moments exactly.
                            let sampled = sampled_loop_moments(loop_, hatch_plane, frame)?;
                            let exact = exact_loop.planar_moments()?;
                            exact_total = exact_total + sampled.scaled(-*sign) + exact;
                        }
                        exact.push(ExactRegion::Arc(exact_loop));
                        has_hatch = true;
                        continue;
                    }
                    let mut points = Vec::with_capacity(loop_.points.len());
                    for point in &loop_.points {
                        let world = hatch.plane().to_world(*point);
                        let d = Point3 {
                            x: world.x - frame.origin.x,
                            y: world.y - frame.origin.y,
                            z: world.z - frame.origin.z,
                        };
                        points.push([dot3(d, frame.u), dot3(d, frame.v)]);
                    }
                    exact.push(ExactRegion::Arc(seat::arc_loop(
                        &points,
                        &loop_.bulges,
                        *sign,
                    )?));
                    has_hatch = true;
                }
            }
            SemanticGeometry::Spline {
                degree,
                knots,
                control_points,
                weights,
                ..
            } => {
                let sampled = reexpress(
                    region.moments,
                    WorkPlane {
                        origin: region.plane_point,
                        u: region.u,
                        v: region.v,
                    },
                    frame,
                )?;
                if weights.iter().all(|weight| (weight - 1.0).abs() <= 1e-12) {
                    let loop_ =
                        spline_seat::spline_loop(*degree, knots, control_points, weights, frame)?;
                    let exact_moments = loop_.planar_moments()?;
                    exact_total = exact_total + sampled.scaled(-1.0) + exact_moments;
                    exact.push(ExactRegion::Spline(loop_));
                } else {
                    let region =
                        rational_spline_conic(*degree, knots, control_points, weights, frame)?;
                    let exact_moments = region.conic.planar_moments(region.center);
                    exact_total = exact_total + sampled.scaled(-1.0) + exact_moments;
                    exact.push(ExactRegion::Conic {
                        conic: region.conic,
                        center: region.center,
                        sign: 1.0,
                    });
                }
                has_spline = true;
            }
            _ => return None,
        }
    }
    if exact.is_empty() {
        return None;
    }
    let label = if has_spline {
        if has_conic || has_hatch || has_polyline {
            "mixed exact boundary regions"
        } else {
            "spline boundary regions"
        }
    } else {
        match (has_conic, has_hatch, has_polyline) {
            (true, true, false) => "conic and arc-boundary regions",
            (true, false, true) => "conic and line/arc boundary regions",
            (true, true, true) => "conic and mixed boundary regions",
            (true, false, false) => "conic union",
            (false, true, false) => "arc-bounded hatch",
            (false, false, true) => "line/arc boundary regions",
            (false, true, true) => "line/arc boundary regions",
            (false, false, false) => return None,
        }
    };
    Some((exact, exact_total, label))
}
