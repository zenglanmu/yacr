#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// Measure one selected entity as a closed planar region, or refuse it by
    /// name.
    pub(crate) fn mass_region(&self, entity: &cad_db::DbEntity) -> CadResult<MassRegion> {
        match &entity.geometry {
            SemanticGeometry::Circle {
                center,
                normal,
                radius,
            } => {
                let normal = self.mass_normal(entity, *normal)?;
                if !camera::is_finite_point(*center) {
                    return Err(mass_degenerate(entity, "the circle's centre is not finite"));
                }
                if !radius.is_finite() || *radius <= 0.0 {
                    return Err(mass_degenerate(
                        entity,
                        &format!("the circle's radius {radius} is not a positive finite length"),
                    ));
                }
                let area = std::f64::consts::PI * radius * radius;
                if !area.is_finite() || area <= 0.0 {
                    return Err(mass_degenerate(
                        entity,
                        "the computed circle area is not a positive finite value",
                    ));
                }
                let (u, v) = plane_basis(normal).ok_or_else(|| {
                    mass_degenerate(entity, "the circle's normal does not define a plane basis")
                })?;
                let extents = axis_extents(normal, u, v, *radius);
                // A disc's second moments are the same about every centroidal
                // axis in its plane: ∫x² = ∫y² = πr⁴/4, ∫xy = 0.
                let second = std::f64::consts::FRAC_PI_4 * radius.powi(4);
                Ok(MassRegion {
                    kind: "circle",
                    area,
                    perimeter: (std::f64::consts::TAU * radius, false),
                    min: Point3 {
                        x: center.x - extents.x,
                        y: center.y - extents.y,
                        z: center.z - extents.z,
                    },
                    max: Point3 {
                        x: center.x + extents.x,
                        y: center.y + extents.y,
                        z: center.z + extents.z,
                    },
                    centroid: *center,
                    normal,
                    plane_point: *center,
                    u,
                    v,
                    moments: PlanarMoments {
                        area,
                        first_x: 0.0,
                        first_y: 0.0,
                        second_x: second,
                        second_y: second,
                        second_xy: 0.0,
                    },
                    exact: true,
                    outline: vec![(0..64)
                        .map(|index| {
                            let angle = std::f64::consts::TAU * index as f64 / 64.0;
                            Point3 {
                                x: center.x
                                    + u.x * *radius * angle.cos()
                                    + v.x * *radius * angle.sin(),
                                y: center.y
                                    + u.y * *radius * angle.cos()
                                    + v.y * *radius * angle.sin(),
                                z: center.z
                                    + u.z * *radius * angle.cos()
                                    + v.z * *radius * angle.sin(),
                            }
                        })
                        .collect()],
                    outline_signs: vec![1.0],
                    outline_exact: false,
                    notes: Vec::new(),
                })
            }
            SemanticGeometry::Ellipse {
                center,
                normal,
                major_axis,
                ratio,
                start,
                sweep,
            } => {
                let normal = self.mass_normal(entity, *normal)?;
                if !camera::is_finite_point(*center) || !camera::is_finite_point(*major_axis) {
                    return Err(mass_degenerate(
                        entity,
                        "the ellipse's centre/major axis is not finite",
                    ));
                }
                if !start.is_finite() || !sweep.is_finite() {
                    return Err(mass_degenerate(
                        entity,
                        "the ellipse's start angle/sweep is not finite",
                    ));
                }
                if sweep.abs() < std::f64::consts::TAU - FULL_TURN_TOLERANCE_RADIANS {
                    return Err(CadError::InvalidInput(format!(
                        "massprop.ellipse_arc: entity {} is an elliptical arc (sweep {sweep} rad \
                         of a full turn); MASSPROP needs a closed region",
                        entity.id.0
                    )));
                }
                let major = camera::length3(*major_axis);
                if !major.is_finite() || major <= 0.0 {
                    return Err(mass_degenerate(
                        entity,
                        &format!("the ellipse's major axis length {major} is not positive"),
                    ));
                }
                if !ratio.is_finite() || *ratio <= 0.0 {
                    return Err(mass_degenerate(
                        entity,
                        &format!("the ellipse's ratio {ratio} is not positive and finite"),
                    ));
                }
                let major_unit = camera::normalize3(*major_axis).ok_or_else(|| {
                    mass_degenerate(entity, "the ellipse's major axis has no direction")
                })?;
                let minor_unit =
                    camera::normalize3(camera::cross(normal, major_unit)).ok_or_else(|| {
                        mass_degenerate(
                            entity,
                            "the ellipse's normal and major axis do not define a plane basis",
                        )
                    })?;
                let minor = major * ratio;
                let area = std::f64::consts::PI * major * minor;
                if !area.is_finite() || area <= 0.0 {
                    return Err(mass_degenerate(
                        entity,
                        "the computed ellipse area is not a positive finite value",
                    ));
                }
                // Ramanujan's second approximation for a full ellipse. This is
                // explicitly approximate (no elliptic integral in this build).
                let h = ((major - minor) / (major + minor)).powi(2);
                let perimeter = std::f64::consts::PI
                    * (major + minor)
                    * (1.0 + 3.0 * h / (10.0 + (4.0 - 3.0 * h).sqrt()));
                if !perimeter.is_finite() {
                    return Err(mass_degenerate(
                        entity,
                        "the approximated ellipse perimeter is not finite",
                    ));
                }
                let extents = Point3 {
                    x: (major * major_unit.x).hypot(minor * minor_unit.x),
                    y: (major * major_unit.y).hypot(minor * minor_unit.y),
                    z: (major * major_unit.z).hypot(minor * minor_unit.z),
                };
                let (u, v) = plane_basis(normal).ok_or_else(|| {
                    mass_degenerate(entity, "the ellipse's normal does not define a plane basis")
                })?;
                // The ellipse's own principal second moments: with ξ along the
                // major axis and η along the minor one, ∫ξ² = πa³b/4 and
                // ∫η² = πab³/4, and ∫ξη = 0. Rotate that diagonal tensor into
                // the region frame `(u, v)`.
                let along_major = std::f64::consts::FRAC_PI_4 * major.powi(3) * minor;
                let along_minor = std::f64::consts::FRAC_PI_4 * major * minor.powi(3);
                let e1 = [camera::dot3(major_unit, u), camera::dot3(major_unit, v)];
                let e2 = [camera::dot3(minor_unit, u), camera::dot3(minor_unit, v)];
                Ok(MassRegion {
                    kind: "ellipse",
                    area,
                    perimeter: (perimeter, true),
                    min: Point3 {
                        x: center.x - extents.x,
                        y: center.y - extents.y,
                        z: center.z - extents.z,
                    },
                    max: Point3 {
                        x: center.x + extents.x,
                        y: center.y + extents.y,
                        z: center.z + extents.z,
                    },
                    centroid: *center,
                    normal,
                    plane_point: *center,
                    u,
                    v,
                    moments: PlanarMoments {
                        area,
                        first_x: 0.0,
                        first_y: 0.0,
                        second_x: along_major * e1[0] * e1[0] + along_minor * e2[0] * e2[0],
                        second_y: along_major * e1[1] * e1[1] + along_minor * e2[1] * e2[1],
                        second_xy: along_major * e1[0] * e1[1] + along_minor * e2[0] * e2[1],
                    },
                    exact: true,
                    outline: vec![(0..64)
                        .map(|index| {
                            let angle = std::f64::consts::TAU * index as f64 / 64.0;
                            Point3 {
                                x: center.x
                                    + major_unit.x * major * angle.cos()
                                    + minor_unit.x * minor * angle.sin(),
                                y: center.y
                                    + major_unit.y * major * angle.cos()
                                    + minor_unit.y * minor * angle.sin(),
                                z: center.z
                                    + major_unit.z * major * angle.cos()
                                    + minor_unit.z * minor * angle.sin(),
                            }
                        })
                        .collect()],
                    outline_signs: vec![1.0],
                    outline_exact: false,
                    // The perimeter above is Ramanujan's second approximation, so the
                    // ellipse — and only the ellipse — carries this note. Its area and
                    // second moments are exact and do not depend on it.
                    notes: vec![(
                        "massprop.approx_ellipse_perimeter",
                        format!(
                            "MASSPROP: entity {} perimeter is Ramanujan's second approximation of \
                             the complete elliptic integral; it is not an exact value (the area, \
                             centroid and second moments are exact)",
                            entity.id.0
                        ),
                    )],
                })
            }
            SemanticGeometry::Polyline {
                points,
                bulges,
                closed,
                ..
            } => {
                if !*closed {
                    return Err(CadError::InvalidInput(format!(
                        "massprop.open_polyline: entity {} is an open polyline; MASSPROP needs a \
                         closed region",
                        entity.id.0
                    )));
                }
                if points.iter().any(|p| !camera::is_finite_point(*p))
                    || bulges.iter().any(|b| !b.is_finite())
                {
                    return Err(mass_degenerate(
                        entity,
                        "the polyline has a non-finite vertex or bulge",
                    ));
                }
                let ring = measure_bulged_ring_area(
                    points,
                    bulges,
                    self.measurement.tolerance.computation_world,
                )
                .map_err(|error| mass_polyline_refusal(entity, error))?;
                let normal = camera::normalize3(camera::cross(ring.plane.u, ring.plane.v))
                    .ok_or_else(|| {
                        mass_degenerate(entity, "the polyline's plane normal is not finite")
                    })?;
                let flat: Vec<[f64; 2]> = points
                    .iter()
                    .map(|p| {
                        let d = camera::sub(*p, ring.plane.origin);
                        [camera::dot3(d, ring.plane.u), camera::dot3(d, ring.plane.v)]
                    })
                    .collect();
                let perimeter = bulged_ring_perimeter(points, bulges)
                    .filter(|value| value.is_finite() && *value > 0.0)
                    .ok_or_else(|| {
                        mass_degenerate(entity, "the closed polyline has no finite perimeter")
                    })?;
                let centroid =
                    bulged_ring_centroid(ring.plane, &flat, bulges).ok_or_else(|| {
                        mass_degenerate(
                            entity,
                            "the closed polyline's centroid could not be derived",
                        )
                    })?;
                let (min, max) = bulged_ring_bounds(points, bulges, ring.plane);
                let moments = cad_geometry::bulged_ring_moments(&flat, bulges)
                    .ok_or_else(|| {
                        mass_degenerate(
                            entity,
                            "the closed polyline's second moments could not be derived",
                        )
                    })?
                    .with_positive_area();
                Ok(MassRegion {
                    kind: "closed polyline",
                    area: ring.area,
                    perimeter: (perimeter, false),
                    min,
                    max,
                    centroid,
                    normal,
                    plane_point: ring.plane.origin,
                    u: ring.plane.u,
                    v: ring.plane.v,
                    moments,
                    exact: true,
                    outline: vec![points.clone()],
                    outline_signs: vec![1.0],
                    outline_exact: bulges.iter().all(|bulge| bulge.abs() <= 1e-12),
                    notes: Vec::new(),
                })
            }
            SemanticGeometry::Arc { .. } => Err(CadError::InvalidInput(format!(
                "massprop.arc: entity {} is an ARC (an open curve); MASSPROP needs a closed region",
                entity.id.0
            ))),
            SemanticGeometry::Spline {
                degree,
                knots,
                control_points,
                weights,
                ..
            } => regions::mass_spline_region(
                entity,
                *degree,
                knots,
                control_points,
                weights,
                self.measurement.tolerance.computation_world,
            ),
            SemanticGeometry::Hatch(hatch) => regions::mass_hatch_region(
                entity,
                hatch,
                self.measurement.tolerance.computation_world,
            ),
            // Bodies are routed away before this point (`mass_prop_bodies`); a
            // body reaching the planar-region path would be a dispatch bug.
            SemanticGeometry::Body3d(_) => Err(CadError::Invariant(
                "massprop.body_missing_route: a 3D body reached the planar-region path".into(),
            )),
            other => Err(CadError::Unsupported(format!(
                "massprop.unsupported_kind: MASSPROP measures closed CIRCLE, full ELLIPSE, closed \
                 POLYLINE, closed SPLINE or a HATCH region; entity {} is {}",
                entity.id.0,
                geometry_kind(other)
            ))),
        }
    }

    /// Normalise one circle/ellipse normal, or refuse a degenerate one.
    fn mass_normal(&self, entity: &cad_db::DbEntity, normal: Point3) -> CadResult<Point3> {
        if !camera::is_finite_point(normal) {
            return Err(mass_degenerate(entity, "the region's normal is not finite"));
        }
        camera::normalize3(normal)
            .ok_or_else(|| mass_degenerate(entity, "the region's normal has zero length"))
    }

    /// Refuse a selection whose regions do not share one plane.
    pub(crate) fn ensure_coplanar(&self, regions: &[(EntityId, MassRegion)]) -> CadResult<()> {
        let tolerance = self.measurement.tolerance.computation_world.max(1e-9);
        let (_, first) = &regions[0];
        let first_offset = camera::dot3(first.normal, first.plane_point);
        for (entity, region) in &regions[1..] {
            let parallel = camera::dot3(first.normal, region.normal).abs() >= 1.0 - 1e-9;
            let same_offset =
                (camera::dot3(region.normal, region.plane_point) - first_offset).abs() <= tolerance;
            if !parallel || !same_offset {
                return Err(CadError::InvalidInput(format!(
                    "massprop.not_coplanar: entity {} is not on the selection's plane; MASSPROP \
                     needs all selected regions to be coplanar",
                    entity.0
                )));
            }
        }
        Ok(())
    }
}
/// The one frame the whole selection's second moments are reported in.
///
/// The origin is the first selected region's plane point and the axes are the
/// AutoCAD arbitrary axis of its normal, i.e. the OCS basis a hatch already
/// stores, so a region in a world-XY plane reports `u = +X`, `v = +Y` and its
/// `Ix` is the familiar `∫y² dA`. Every region's own-frame moments are re-expressed
/// in this frame before they are summed, so the per-object lines and the
/// selection line are comparable.
pub(crate) fn selection_frame(first: &MassRegion) -> WorkPlane {
    let (u, v, _) = arbitrary_axis(first.normal);
    WorkPlane {
        origin: first.plane_point,
        u,
        v,
    }
}
/// The normal of a circle/ellipse is a plane normal, not an orientation: `±n`
/// describes the same region. This keeps the reported normal unit-length and
/// deterministic (the stored sign is preserved).
pub(crate) fn plane_basis(normal: Point3) -> Option<(Point3, Point3)> {
    let normal = camera::normalize3(normal)?;
    let helper = if normal.x.abs() < 0.9 {
        Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        }
    } else {
        Point3 {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        }
    };
    let u = camera::normalize3(camera::cross(helper, normal))?;
    let v = camera::normalize3(camera::cross(normal, u))?;
    Some((u, v))
}
/// The circle's half-extent per world axis: every point is `c + r(cosθ·u +
/// sinθ·v)`, so the amplitude along an axis is `r·hypot(u_i, v_i)`.
pub(crate) fn axis_extents(_normal: Point3, u: Point3, v: Point3, radius: f64) -> Point3 {
    Point3 {
        x: radius * u.x.hypot(v.x),
        y: radius * u.y.hypot(v.y),
        z: radius * u.z.hypot(v.z),
    }
}
