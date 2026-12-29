
/// Sample one ARC, SPLINE or bulged open polyline into an open polyline.
fn sample_curved_path(entity: &cad_db::DbEntity) -> CadResult<Vec<Point3>> {
    match &entity.geometry {
        SemanticGeometry::Arc {
            center,
            normal,
            radius,
            start,
            sweep,
        } => {
            if !radius.is_finite() || *radius <= 0.0 {
                return Err(invalid(
                    "sweep.path_degenerate",
                    "the arc path has no positive radius",
                ));
            }
            if sweep.abs() < 1e-9 {
                return Err(invalid(
                    "sweep.path_degenerate",
                    "the arc path has zero sweep",
                ));
            }
            if sweep.abs() >= std::f64::consts::TAU - 1e-9 {
                return Err(invalid(
                    "sweep.path_closed",
                    "SWEEP follows an open path; a full-circle arc is closed",
                ));
            }
            let normal = normalize(*normal)
                .ok_or_else(|| invalid("sweep.path_degenerate", "the arc path has no plane"))?;
            let (u, v) = plane_basis(normal);
            const ARC_SEGMENTS: usize = 16;
            let points = (0..=ARC_SEGMENTS)
                .map(|index| {
                    let angle = *start + *sweep * index as f64 / ARC_SEGMENTS as f64;
                    add(
                        *center,
                        add(mul(u, *radius * angle.cos()), mul(v, *radius * angle.sin())),
                    )
                })
                .collect();
            Ok(points)
        }
        SemanticGeometry::Spline {
            degree,
            knots,
            control_points,
            weights,
            ..
        } => {
            if control_points.is_empty() {
                return Err(invalid(
                    "sweep.path_degenerate",
                    "the spline path has no control points",
                ));
            }
            let curve = NurbsCurve::new(
                *degree as usize,
                control_points.clone(),
                knots.clone(),
                weights.clone(),
            )
            .map_err(|error| {
                invalid(
                    "sweep.path_unsupported",
                    format!("the spline path cannot be evaluated ({error})"),
                )
            })?;
            let (t_start, t_end) = curve.domain();
            let start = curve.evaluate(t_start);
            let end = curve.evaluate(t_end);
            let span = control_points.iter().fold(0.0f64, |acc, point| {
                acc.max((point.x * point.x + point.y * point.y + point.z * point.z).sqrt())
            });
            let tolerance = (span * 1e-3).max(1e-6);
            let params = TessellationParams {
                tolerance,
                max_segments: 64,
                min_segments: 8,
            };
            let samples = curve.discretize(tolerance, &params);
            if samples.len() < 2 {
                return Err(invalid(
                    "sweep.path_degenerate",
                    "the sampled spline path has fewer than two points",
                ));
            }
            if length(sub(end, start)) <= tolerance {
                return Err(invalid(
                    "sweep.path_closed",
                    "SWEEP follows an open path; the spline closes on itself",
                ));
            }
            Ok(samples)
        }
        SemanticGeometry::Polyline {
            points,
            bulges,
            closed: false,
            ..
        } => {
            if points.len() < 3 {
                return Err(invalid(
                    "sweep.path_unsupported",
                    "a bulged polyline path needs at least three points to define its plane",
                ));
            }
            let (normal, _) = profile_plane(points).map_err(reframe)?;
            let mut sampled = vec![points[0]];
            for index in 0..points.len() - 1 {
                let start = points[index];
                let end = points[index + 1];
                if length(sub(end, start)) <= 1e-12 {
                    return Err(invalid(
                        "sweep.path_degenerate",
                        "a polyline path segment has zero length",
                    ));
                }
                let bulge = bulges.get(index).copied().unwrap_or(0.0);
                if bulge.abs() <= 1e-12 {
                    sampled.push(end);
                    continue;
                }
                let arc = bulge_arc_geometry(start, end, bulge, normal).ok_or_else(|| {
                    invalid(
                        "sweep.path_degenerate",
                        "a bulged path segment cannot be sampled",
                    )
                })?;
                let SemanticGeometry::Arc {
                    center,
                    normal: arc_normal,
                    radius,
                    start: start_angle,
                    sweep,
                } = arc
                else {
                    return Err(invalid(
                        "sweep.path_degenerate",
                        "a bulged path segment did not resolve to an arc",
                    ));
                };
                let (u, v, _) = arbitrary_axis(arc_normal);
                for step in 1..=16 {
                    let angle = start_angle + sweep * step as f64 / 16.0;
                    sampled.push(add(
                        center,
                        add(mul(u, radius * angle.cos()), mul(v, radius * angle.sin())),
                    ));
                }
            }
            Ok(sampled)
        }
        _ => Err(invalid(
            "sweep.path_unsupported",
            "only an ARC, SPLINE or bulged polyline chain is sampled",
        )),
    }
}

/// One path station: position, local path direction, accumulated twist and the
/// fraction of the path length already travelled.
pub(crate) struct Station {
    pub(crate) point: Point3,
    pub(crate) direction: Point3,
    pub(crate) angle: f64,
    pub(crate) t: f64,
}

/// How the total SWEEP twist is distributed along the path.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum TwistLaw {
    /// Cumulative angle proportional to arc length (constant per unit length).
    Linear,
    /// Every path segment receives an equal share of the total twist.
    PerSegment,
    /// Cumulative angle follows a smoothstep of the arc length (eases in/out).
    Eased,
}

impl TwistLaw {
    /// Resolve the session `sweepTwistLaw` value, refusing an unknown mode.
    pub(crate) fn from_number(value: f64) -> CadResult<Self> {
        if value == SWEEP_TWIST_LAW_LINEAR {
            Ok(Self::Linear)
        } else if value == SWEEP_TWIST_LAW_PER_SEGMENT {
            Ok(Self::PerSegment)
        } else if value == SWEEP_TWIST_LAW_EASED {
            Ok(Self::Eased)
        } else {
            Err(invalid(
                "sweep.twist_law",
                format!(
                    "the sweep twist law must be 0 (linear), 1 (per segment) or 2 (eased), got \
                     {value}"
                ),
            ))
        }
    }

    /// The diagnostic spelling of this law.
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Linear => "linear",
            Self::PerSegment => "per-segment",
            Self::Eased => "eased",
        }
    }
}

/// Build the path stations, subdividing a segment when a twist band would turn
/// more than 90 degrees under the selected distribution law.
pub(crate) fn stations(
    path: &[Point3],
    twist: f64,
    tangent: Point3,
    law: TwistLaw,
) -> CadResult<Vec<Station>> {
    let mut lengths = Vec::with_capacity(path.len() - 1);
    let mut total = 0.0f64;
    for pair in path.windows(2) {
        let segment = sub(pair[1], pair[0]);
        let len = length(segment);
        if len <= 1e-12 {
            return Err(invalid(
                "sweep.path_degenerate",
                "a path segment has zero length",
            ));
        }
        if dot(segment, tangent) < -1e-9 {
            return Err(invalid(
                "sweep.path_reversal",
                "a path segment moves against the first segment; the swept section would fold",
            ));
        }
        lengths.push(len);
        total += len;
    }
    let segment_count = lengths.len();
    let mut bands = vec![1usize; segment_count];
    if twist != 0.0 {
        let mut band_total = 0usize;
        for (index, len) in lengths.iter().enumerate() {
            let bound = match law {
                TwistLaw::Linear => twist * (*len / total),
                TwistLaw::PerSegment => twist / segment_count as f64,
                // The smoothstep derivative peaks at 1.5 in the middle.
                TwistLaw::Eased => 1.5 * twist * (*len / total),
            };
            let needed = ((bound.abs() / TWIST_MAX_BAND_ANGLE).ceil() as usize).max(1);
            if needed > TWIST_MAX_BANDS_PER_SEGMENT || band_total + needed > TWIST_MAX_BANDS {
                return Err(invalid(
                    "sweep.twist_fold",
                    "the requested twist needs more bands than the sweep builder allows; a \
                     coarser chain would fold the section, so the twist is refused",
                ));
            }
            band_total += needed;
            bands[index] = needed;
        }
    }
    let directions: Vec<Point3> = path
        .windows(2)
        .map(|pair| {
            normalize(sub(pair[1], pair[0]))
                .ok_or_else(|| invalid("sweep.path_degenerate", "the path has zero length"))
        })
        .collect::<CadResult<_>>()?;
    let mut stations = Vec::new();
    let mut travelled = 0.0f64;
    for (index, pair) in path.windows(2).enumerate() {
        if index == 0 {
            stations.push(Station {
                point: path[0],
                direction: directions[index],
                angle: 0.0,
                t: 0.0,
            });
        }
        let count = bands[index];
        for step in 1..=count {
            let local = step as f64 / count as f64;
            let t = (travelled + lengths[index] * local) / total;
            let angle = match law {
                TwistLaw::Linear => twist * t,
                TwistLaw::PerSegment => twist * (index as f64 + local) / segment_count as f64,
                TwistLaw::Eased => twist * t * t * (3.0 - 2.0 * t),
            };
            stations.push(Station {
                point: add(pair[0], mul(sub(pair[1], pair[0]), local)),
                direction: directions[index],
                angle,
                t,
            });
        }
        travelled += lengths[index];
    }
    Ok(stations)
}

/// Build one section ring per station, optionally scaling each about its path
/// point so its radial distance follows the guide.
pub(crate) fn rings(
    base: &[Point3],
    path: &[Point3],
    stations: &[Station],
    guide: Option<&[Point3]>,
) -> CadResult<Vec<Vec<Point3>>> {
    let guide = match guide {
        Some(points) => {
            if points.len() != base.len() {
                return Err(invalid(
                    "sweep.guide_vertex_count",
                    format!(
                        "the guide has {} points but the profile has {} vertices",
                        points.len(),
                        base.len()
                    ),
                ));
            }
            // The guide is a per-vertex target ring in the profile's plane; the
            // intermediate sections are a linear morph between the two rings.
            let normal = normalize(cross(sub(base[1], base[0]), sub(base[2], base[0])))
                .ok_or_else(|| invalid("sweep.guide_degenerate", "the profile has no plane"))?;
            let scale = points
                .iter()
                .fold(0.0f64, |acc, point| acc.max(length(sub(*point, base[0]))));
            for point in points {
                let offset = sub(*point, base[0]);
                if dot(offset, normal).abs() > 1e-6 * (1.0 + scale) {
                    return Err(invalid(
                        "sweep.guide_not_coplanar",
                        "the per-vertex guide is not coplanar with the profile; its points must \
                         lie in the profile plane",
                    ));
                }
            }
            Some(points)
        }
        None => None,
    };
    let mut rings = Vec::with_capacity(stations.len());
    for station in stations {
        let ring: Vec<Point3> = base
            .iter()
            .enumerate()
            .map(|(index, vertex)| {
                let base_offset = sub(*vertex, path[0]);
                let offset = match guide {
                    Some(points) => {
                        let target = sub(points[index], path[0]);
                        add(base_offset, mul(sub(target, base_offset), station.t))
                    }
                    None => base_offset,
                };
                rotate_about(
                    add(station.point, offset),
                    station.point,
                    station.direction,
                    station.angle,
                )
            })
            .collect();
        rings.push(ring);
    }
    Ok(rings)
}

/// Rotate `point` about the axis `(origin, direction)` by `angle` radians.
fn rotate_about(point: Point3, origin: Point3, direction: Point3, angle: f64) -> Point3 {
    let v = sub(point, origin);
    let cos = angle.cos();
    let sin = angle.sin();
    add(
        origin,
        add(
            add(mul(v, cos), mul(cross(direction, v), sin)),
            mul(direction, dot(direction, v) * (1.0 - cos)),
        ),
    )
}
