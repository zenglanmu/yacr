#![allow(unused_imports, unused_macros)]
use super::*;

/// Exact perimeter of a closed bulged ring.
///
/// Straight chords use [`cad_geometry::polyline_length`] (the existing single
/// chord-length rule); each nonzero bulge replaces its chord with the exact
/// circular-arc length `L·|θ| / (2·|sin(θ/2)|)`, `θ = 4·atan(bulge)`.
pub(crate) fn bulged_ring_perimeter(points: &[Point3], bulges: &[f64]) -> Option<f64> {
    if points.len() != bulges.len() || points.len() < 3 {
        return None;
    }
    let mut closed = points.to_vec();
    closed.push(points[0]);
    let mut total = polyline_length(&closed);
    for (index, bulge) in bulges.iter().enumerate() {
        if *bulge == 0.0 {
            continue;
        }
        let next = (index + 1) % points.len();
        let chord = polyline_length(&[points[index], points[next]]);
        if !chord.is_finite() || chord <= 0.0 {
            return None;
        }
        let theta = 4.0 * bulge.atan();
        let half = theta * 0.5;
        let arc = if half.abs() < 1e-12 {
            chord
        } else {
            chord * theta.abs() / (2.0 * half.sin().abs())
        };
        if !arc.is_finite() {
            return None;
        }
        total += arc - chord;
    }
    total.is_finite().then_some(total)
}
/// Area-weighted centroid of a closed bulged ring, in the ring's own plane.
///
/// This is [`cad_geometry::bulged_ring_moments`]'s first moment divided by its
/// area: the straight-edge polygon integral plus one circular segment per bulge
/// (whose first moments are the exact `sector − triangle` expressions). There is
/// exactly **one** implementation of that arithmetic, in `cad-geometry`, so the
/// centroid and the second moments reported next to it cannot drift apart.
pub(crate) fn bulged_ring_centroid(
    plane: WorkPlane,
    flat: &[[f64; 2]],
    bulges: &[f64],
) -> Option<Point3> {
    let [x, y] = cad_geometry::bulged_ring_moments(flat, bulges)?.centroid()?;
    Some(camera::add(
        plane.origin,
        camera::add(camera::scale3(plane.u, x), camera::scale3(plane.v, y)),
    ))
}
/// Exact world bounding box of a closed bulged ring: every vertex plus every arc
/// axis-extreme angle that lies inside a segment's sweep.
pub(crate) fn bulged_ring_bounds(
    points: &[Point3],
    bulges: &[f64],
    plane: WorkPlane,
) -> (Point3, Point3) {
    let mut min = points[0];
    let mut max = points[0];
    for point in points {
        min = min_point(min, *point);
        max = max_point(max, *point);
    }
    let origin = plane.origin;
    let flat: Vec<[f64; 2]> = points
        .iter()
        .map(|p| {
            let d = camera::sub(*p, origin);
            [camera::dot3(d, plane.u), camera::dot3(d, plane.v)]
        })
        .collect();
    for (index, bulge) in bulges.iter().enumerate() {
        if *bulge == 0.0 {
            continue;
        }
        let a = flat[index];
        let b = flat[(index + 1) % flat.len()];
        let dx = b[0] - a[0];
        let dy = b[1] - a[1];
        let chord = dx.hypot(dy);
        if !chord.is_finite() || chord <= 0.0 {
            continue;
        }
        let theta = 4.0 * bulge.atan();
        let half = theta * 0.5;
        let sagitta = bulge * chord * 0.5;
        let radius = (chord * chord * 0.25 + sagitta * sagitta) / (2.0 * sagitta.abs());
        if !radius.is_finite() || radius <= 0.0 {
            continue;
        }
        let side = if *bulge > 0.0 { 1.0 } else { -1.0 };
        // A positive bulge bows to the **right** of the chord (the same frame
        // `bulge_arc_geometry` uses); `apex` points from the chord to the arc,
        // so the arc centre is on the opposite side (for |θ| < π).
        let left = [-dy / chord, dx / chord];
        let apex = [-left[0] * side, -left[1] * side];
        let center = [
            (a[0] + b[0]) * 0.5 - apex[0] * radius * half.cos(),
            (a[1] + b[1]) * 0.5 - apex[1] * radius * half.cos(),
        ];
        let center3 = camera::add(
            origin,
            camera::add(
                camera::scale3(plane.u, center[0]),
                camera::scale3(plane.v, center[1]),
            ),
        );
        let start = (a[1] - center[1]).atan2(a[0] - center[0]);
        for axis in 0..3 {
            let (u_component, v_component) = match axis {
                0 => (plane.u.x, plane.v.x),
                1 => (plane.u.y, plane.v.y),
                _ => (plane.u.z, plane.v.z),
            };
            let amplitude = u_component.hypot(v_component);
            if amplitude < 1e-15 {
                continue;
            }
            let phase = v_component.atan2(u_component);
            let center_component = match axis {
                0 => center3.x,
                1 => center3.y,
                _ => center3.z,
            };
            for (angle, sign) in [(phase, 1.0), (phase + std::f64::consts::PI, -1.0)] {
                if angle_in_sweep(angle, start, theta) {
                    let value = center_component + sign * radius * amplitude;
                    match axis {
                        0 => {
                            min.x = min.x.min(value);
                            max.x = max.x.max(value);
                        }
                        1 => {
                            min.y = min.y.min(value);
                            max.y = max.y.max(value);
                        }
                        _ => {
                            min.z = min.z.min(value);
                            max.z = max.z.max(value);
                        }
                    }
                }
            }
        }
    }
    (min, max)
}
/// Whether `angle` lies on the signed sweep `[start, start + sweep]`.
pub(crate) fn angle_in_sweep(angle: f64, start: f64, sweep: f64) -> bool {
    let tau = std::f64::consts::TAU;
    let delta = (angle - start).rem_euclid(tau);
    if sweep >= 0.0 {
        delta <= sweep + 1e-12
    } else {
        delta - tau >= sweep - 1e-12
    }
}
pub(crate) fn min_point(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x.min(b.x),
        y: a.y.min(b.y),
        z: a.z.min(b.z),
    }
}
pub(crate) fn max_point(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x.max(b.x),
        y: a.y.max(b.y),
        z: a.z.max(b.z),
    }
}
pub(crate) fn format_point(p: Point3) -> String {
    format!("({:.6}, {:.6}, {:.6})", p.x, p.y, p.z)
}
pub(crate) fn mass_degenerate(entity: &cad_db::DbEntity, reason: &str) -> CadError {
    CadError::InvalidInput(format!(
        "massprop.degenerate: entity {} cannot be measured: {reason}",
        entity.id.0
    ))
}
/// Refuse a second-moment report whose accumulated tensor is not a real region's.
///
/// Every exact path already refuses a zero/near-zero area before this point; this
/// code exists so a numerically impossible tensor (non-finite, negative, or a
/// product of inertia beyond `sqrt(Ix·Iy)`) is named rather than printed.
pub(crate) fn mass_inertia_degenerate(reason: &str) -> CadError {
    CadError::InvalidInput(format!(
        "massprop.inertia_degenerate: {reason}; no second moment is reported"
    ))
}
/// Map one [`AreaError`] from the bulge-aware ring measurement to a **MASSPROP**
/// refusal code (the shared `AREA OBJECT` mapper names that command instead).
pub(crate) fn mass_polyline_refusal(entity: &cad_db::DbEntity, error: AreaError) -> CadError {
    let id = entity.id.0;
    match error {
        AreaError::Degenerate => {
            CadError::InvalidInput(format!("massprop.degenerate: entity {id} has zero area"))
        }
        AreaError::TooFewPoints(count) => CadError::InvalidInput(format!(
            "massprop.polyline_plane: entity {id} encloses no ring ({count} distinct vertices)"
        )),
        AreaError::UndeterminedPlane => CadError::InvalidInput(format!(
            "massprop.polyline_plane: entity {id}'s plane cannot be derived from its vertices, so              the bulge sign frame is undetermined"
        )),
        AreaError::NonPlanar => CadError::InvalidInput(format!(
            "massprop.non_planar: entity {id} is not planar within the computation tolerance"
        )),
        AreaError::SelfIntersecting => CadError::InvalidInput(format!(
            "massprop.self_intersecting: entity {id} is self-intersecting; area is undefined"
        )),
        AreaError::BulgesMismatch { points, bulges } => CadError::InvalidInput(format!(
            "massprop.degenerate: entity {id} is a corrupt polyline ({points} vertices, {bulges}              bulges; one bulge per vertex is required)"
        )),
    }
}
