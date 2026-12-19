#![allow(unused_imports, unused_macros)]
use super::*;

/// One visible `LINE`/`ARC` entity as a face-walk edge, or `None` when it is not a
/// usable edge in the seed's `+Z` plane.
///
/// Lines must have both endpoints at the seed elevation; arcs must sweep about an
/// upward normal at the seed elevation. A full-turn (or degenerate) arc is not an
/// edge: its endpoints coincide, so it is a self-loop the face walk cannot use —
/// skipped, never split or sampled here.
pub(crate) fn edge_from_geometry(
    source: EntityId,
    geometry: &SemanticGeometry,
    seed: Point3,
) -> Option<PlanarEdge> {
    match geometry {
        SemanticGeometry::Line { start, end } => {
            if !is_finite_point(*start) || !is_finite_point(*end) {
                return None;
            }
            let tolerance = plane_tolerance(seed.z.abs().max(start.z.abs()).max(end.z.abs()));
            if (start.z - seed.z).abs() > tolerance || (end.z - seed.z).abs() > tolerance {
                return None;
            }
            if distance(*start, *end) <= STITCH_TOLERANCE {
                return None;
            }
            Some(PlanarEdge {
                source,
                start: *start,
                end: *end,
                curve: EdgeCurve::Line,
            })
        }
        SemanticGeometry::Arc {
            center,
            normal,
            radius,
            start,
            sweep,
        } => {
            if !is_finite_point(*center)
                || !is_finite_point(*normal)
                || !start.is_finite()
                || !sweep.is_finite()
            {
                return None;
            }
            if !radius.is_finite() || *radius <= 0.0 {
                return None;
            }
            let normal_length = normal.x.hypot(normal.y).hypot(normal.z);
            if !normal_length.is_finite() || normal_length <= 1e-12 {
                return None;
            }
            if normal.z / normal_length < 1.0 - UPWARD_NORMAL_TOLERANCE {
                return None;
            }
            let tolerance = plane_tolerance(seed.z.abs().max(center.z.abs()));
            if (center.z - seed.z).abs() > tolerance {
                return None;
            }
            if sweep.abs() <= DEGENERATE_SWEEP || sweep.abs() >= std::f64::consts::TAU - 1e-9 {
                // A full turn (or an over-turn) has coincident endpoints and is not
                // a face-walk edge; see the doc above.
                return None;
            }
            // The endpoints use the same arbitrary-axis frame the tessellator and
            // the HATCH stitcher use, so the face walk clusters the drawn points.
            let (axis_x, axis_y, _) = cad_geometry::arbitrary_axis(*normal);
            let point_at = |angle: f64| Point3 {
                x: center.x + axis_x.x * radius * angle.cos() + axis_y.x * radius * angle.sin(),
                y: center.y + axis_x.y * radius * angle.cos() + axis_y.y * radius * angle.sin(),
                z: center.z + axis_x.z * radius * angle.cos() + axis_y.z * radius * angle.sin(),
            };
            let start_point = point_at(*start);
            let end_point = point_at(*start + *sweep);
            if distance(start_point, end_point) <= STITCH_TOLERANCE {
                return None;
            }
            Some(PlanarEdge {
                source,
                start: start_point,
                end: end_point,
                curve: EdgeCurve::Arc {
                    center: *center,
                    radius: *radius,
                    sweep: *sweep,
                },
            })
        }
        _ => None,
    }
}
/// Pick the containing boundary with the smallest area, then its islands.
///
/// First the on-edge refusal (applies to **every** candidate, with the exact bulge
/// geometry — never the sampled fill ring), then containment, then the smallest-
/// area choice with the equal-area ambiguity check, then every other candidate
/// whose ring lies inside the chosen outer ring (all nesting depths — the existing
/// even-odd fill/style rules decide holes).
pub(crate) fn choose_boundary(
    candidates: &[CandidateBoundary],
    seed_2d: [f64; 2],
) -> Result<(&CandidateBoundary, Vec<&CandidateBoundary>), BoundaryPickError> {
    for candidate in candidates {
        if loop_distance(seed_2d, &candidate.loop_) <= SEED_EDGE_TOLERANCE {
            return Err(BoundaryPickError::OnEdge);
        }
    }

    let mut containing: Vec<&CandidateBoundary> = candidates
        .iter()
        .filter(|candidate| cad_domain::hatch::point_in_ring(seed_2d, &candidate.ring))
        .collect();
    if containing.is_empty() {
        return Err(BoundaryPickError::NotFound);
    }
    containing.sort_by(|a, b| a.area.partial_cmp(&b.area).unwrap_or(Ordering::Equal));
    if let [first, second, ..] = containing.as_slice() {
        let largest = first.area.abs().max(second.area.abs());
        if (second.area - first.area).abs() <= AREA_TIE_TOLERANCE * largest {
            return Err(BoundaryPickError::Ambiguous);
        }
    }
    let outer = containing[0];
    let islands: Vec<&CandidateBoundary> = candidates
        .iter()
        .filter(|candidate| {
            !std::ptr::eq(*candidate, outer)
                && cad_domain::hatch::ring_is_inside(&candidate.ring, &outer.ring)
        })
        .collect();
    Ok((outer, islands))
}
/// Map the shared pick error onto HATCHPOINT's stable `hatch.boundary_*` codes.
pub(crate) fn hatch_pick_refusal(error: BoundaryPickError) -> CadError {
    CadError::InvalidInput(format!(
        "hatch.boundary_{}: {}",
        error.code(),
        error.detail()
    ))
}
/// The seed's own `+Z` hatch plane.
///
/// Every discovered candidate is already constrained to an upward normal at the
/// seed elevation within [`plane_tolerance`]; using the seed plane for the loop
/// frame keeps entity loops and `LINE`/`ARC` faces in one frame (for a `+Z` normal
/// the projection is simply `(x, y)`, so this is the frame the pipeline used).
pub(crate) fn seed_plane(seed: Point3) -> HatchPlane {
    HatchPlane::new(
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
        seed.z,
    )
}
/// The absolute 2D distance from `point` to a bulged loop's boundary.
///
/// A `LINE` segment uses the plain point-to-segment distance and a bulged segment
/// the exact circular arc (centre/radius recovered from the bulge, then the swept
/// angular range tested), so neither the on-edge rule nor the area rule depends on
/// the arc sampling the fill uses.
pub(crate) fn loop_distance(point: [f64; 2], loop_: &HatchLoop) -> f64 {
    let count = loop_.points.len();
    if count == 0 {
        return f64::INFINITY;
    }
    let mut best = f64::INFINITY;
    for index in 0..count {
        let a = loop_.points[index];
        let b = loop_.points[(index + 1) % count];
        let bulge = loop_.bulges.get(index).copied().unwrap_or(0.0);
        let distance = if bulge == 0.0 {
            distance_to_segment(point, a, b)
        } else {
            distance_to_arc(point, a, b, bulge)
        };
        best = best.min(distance);
    }
    best
}
/// The absolute 2D distance from `point` to the circular arc `a → b` of `bulge`.
pub(crate) fn distance_to_arc(point: [f64; 2], a: [f64; 2], b: [f64; 2], bulge: f64) -> f64 {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let chord = dx.hypot(dy);
    if !bulge.is_finite() || chord <= f64::MIN_POSITIVE {
        return distance_to_segment(point, a, b);
    }
    let sweep = 4.0 * bulge.atan();
    let half = sweep / 2.0;
    let (sin_half, cos_half) = half.sin_cos();
    if sin_half.abs() <= 1e-12 {
        return distance_to_segment(point, a, b);
    }
    // The same frame the domain sampler uses: a positive bulge puts the centre on
    // the left of `a → b`.
    let radius = chord / (2.0 * sin_half);
    let middle = [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1])];
    let left = [-dy / chord, dx / chord];
    let center = [
        middle[0] + left[0] * radius * cos_half,
        middle[1] + left[1] * radius * cos_half,
    ];
    let start_angle = (a[1] - center[1]).atan2(a[0] - center[0]);
    let theta = (point[1] - center[1]).atan2(point[0] - center[0]);
    if angle_within(theta, start_angle, sweep) {
        ((point[0] - center[0]).hypot(point[1] - center[1]) - radius.abs()).abs()
    } else {
        (point[0] - a[0])
            .hypot(point[1] - a[1])
            .min((point[0] - b[0]).hypot(point[1] - b[1]))
    }
}
/// The absolute shoelace area of a 2D ring.
///
/// Implemented with [`cad_geometry::signed_area`] over `z = 0` points so the
/// area rule is the same one the rest of the geometry layer uses.
pub(crate) fn ring_area(ring: &[[f64; 2]]) -> f64 {
    let points: Vec<Point3> = ring
        .iter()
        .map(|[x, y]| Point3 {
            x: *x,
            y: *y,
            z: 0.0,
        })
        .collect();
    cad_geometry::signed_area(&points)
}
/// The 2D point-to-segment distance (`segment` is `a → b`).
pub(crate) fn distance_to_segment(point: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let length_squared = dx * dx + dy * dy;
    if length_squared <= f64::MIN_POSITIVE {
        return (point[0] - a[0]).hypot(point[1] - a[1]);
    }
    let t = (((point[0] - a[0]) * dx + (point[1] - a[1]) * dy) / length_squared).clamp(0.0, 1.0);
    let nearest = [a[0] + t * dx, a[1] + t * dy];
    (point[0] - nearest[0]).hypot(point[1] - nearest[1])
}
