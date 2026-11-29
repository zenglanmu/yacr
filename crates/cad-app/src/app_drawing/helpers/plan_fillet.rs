#![allow(unused_imports, unused_macros)]
use super::*;

/// Plan a FILLET of two straight lines (ADR 0016 decision B).
///
/// `R = 0` trims/extends both lines to their corner and inserts **no** new entity
/// — the exact result of CHAMFER `0/0` (the ADR names the parity test). `R > 0`
/// inserts a tangent ARC: the centre is `R` from both lines on the pick side, the
/// tangent distance from the corner is `R / tan(θ/2)`, and both lines are trimmed
/// to the tangent points.
///
/// **The centre construction is UNVERIFIED (geometric inference)**: Autodesk
/// publishes no formula, so the ADR requires this label and a pick-side test.
/// Refusals: a non-finite/negative radius; every [`corner_frame`] refusal
/// (including **parallel** lines — AutoCAD auto-adjusts, we refuse); a radius too
/// large for either line.
pub(crate) fn plan_fillet(
    input: &TwoLineInput,
    radius: f64,
    tol: f64,
) -> Result<TwoLineEdit, String> {
    if !radius.is_finite() || radius < 0.0 {
        return Err("FILLET radius must be finite and non-negative".into());
    }
    let frame = corner_frame(input, tol, "FILLET")?;
    if radius == 0.0 {
        if frame.reach1 <= tol || frame.reach2 <= tol {
            return Err("FILLET cannot reach the corner (degenerate pick side)".into());
        }
        return Ok(TwoLineEdit {
            first: retarget(frame.keep1_is_start, frame.keep1, frame.corner),
            second: retarget(frame.keep2_is_start, frame.keep2, frame.corner),
            inserted: None,
        });
    }
    // UNVERIFIED (geometric inference): the tangent-arc centre formula below is
    // inferred, not quoted from Autodesk. The tangent distance from the corner is
    // `d = R / tan(θ/2)` and the centre lies on the pick-side bisector at
    // `R / sin(θ/2)` from the corner.
    let dot = (frame.dir1.0 * frame.dir2.0 + frame.dir1.1 * frame.dir2.1).clamp(-1.0, 1.0);
    let theta = dot.acos();
    let half = theta * 0.5;
    let (sin_half, cos_half) = half.sin_cos();
    if !sin_half.is_finite() || sin_half.abs() <= 1e-12 || !cos_half.is_finite() {
        return Err("FILLET needs two lines that meet at a real angle".into());
    }
    let tan_half = sin_half / cos_half;
    if !tan_half.is_finite() || tan_half.abs() <= 1e-12 {
        return Err("FILLET needs two lines that meet at a real angle".into());
    }
    let tangent_distance = radius / tan_half;
    if !tangent_distance.is_finite()
        || tangent_distance >= frame.reach1 - tol
        || tangent_distance >= frame.reach2 - tol
    {
        return Err("FILLET radius is too large for the picked lines".into());
    }
    let t1 = point_from(frame.corner, frame.dir1, tangent_distance);
    let t2 = point_from(frame.corner, frame.dir2, tangent_distance);
    let bisector = (frame.dir1.0 + frame.dir2.0, frame.dir1.1 + frame.dir2.1);
    let bisector_len = bisector.0.hypot(bisector.1);
    if !bisector_len.is_finite() || bisector_len <= 1e-12 {
        return Err("FILLET needs two lines that meet at a real angle".into());
    }
    let centre_distance = radius / sin_half;
    let centre = Point3 {
        x: frame.corner.x + bisector.0 / bisector_len * centre_distance,
        y: frame.corner.y + bisector.1 / bisector_len * centre_distance,
        z: frame.corner.z,
    };
    let start = (t1.y - centre.y).atan2(t1.x - centre.x);
    let end = (t2.y - centre.y).atan2(t2.x - centre.x);
    let sweep = normalize_signed(end - start);
    if !sweep.is_finite() || sweep.abs() <= 1e-12 {
        return Err("FILLET arc is degenerate".into());
    }
    let arc = SemanticGeometry::Arc {
        center: centre,
        normal: Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
        radius,
        start,
        sweep,
    };
    Ok(TwoLineEdit {
        first: retarget(frame.keep1_is_start, frame.keep1, t1),
        second: retarget(frame.keep2_is_start, frame.keep2, t2),
        inserted: Some(arc),
    })
}
/// Normalise an angle into `(-π, π]` (the signed minor sweep).
pub(crate) fn normalize_signed(angle: f64) -> f64 {
    let tau = std::f64::consts::TAU;
    let mut value = angle % tau;
    if value <= -std::f64::consts::PI {
        value += tau;
    } else if value > std::f64::consts::PI {
        value -= tau;
    }
    value
}
/// Offset a LINE by the perpendicular distance to `side_point` (3D-exact).
///
/// Returns the parallel line and the offset distance. A degenerate source or a
/// point on the (infinite) line is an explicit refusal; the new line lies on the
/// side the point is on.
pub(crate) fn offset_line(
    start: Point3,
    end: Point3,
    side_point: Point3,
) -> CadResult<(SemanticGeometry, f64)> {
    let tol = offset_tolerance();
    let dir = (end.x - start.x, end.y - start.y, end.z - start.z);
    let len = (dir.0 * dir.0 + dir.1 * dir.1 + dir.2 * dir.2).sqrt();
    if !len.is_finite() || len <= tol {
        return Err(CadError::InvalidInput(
            "OFFSET source LINE is degenerate (zero length)".into(),
        ));
    }
    let u = (dir.0 / len, dir.1 / len, dir.2 / len);
    let v = (
        side_point.x - start.x,
        side_point.y - start.y,
        side_point.z - start.z,
    );
    let along = v.0 * u.0 + v.1 * u.1 + v.2 * u.2;
    let perp = (v.0 - along * u.0, v.1 - along * u.1, v.2 - along * u.2);
    let distance = (perp.0 * perp.0 + perp.1 * perp.1 + perp.2 * perp.2).sqrt();
    if !distance.is_finite() || distance <= tol {
        return Err(CadError::InvalidInput(
            "OFFSET distance must be positive; pick a point off the line".into(),
        ));
    }
    let n = (perp.0 / distance, perp.1 / distance, perp.2 / distance);
    Ok((
        SemanticGeometry::Line {
            start: Point3 {
                x: start.x + distance * n.0,
                y: start.y + distance * n.1,
                z: start.z + distance * n.2,
            },
            end: Point3 {
                x: end.x + distance * n.0,
                y: end.y + distance * n.1,
                z: end.z + distance * n.2,
            },
        },
        distance,
    ))
}
/// Offset a CIRCLE so its new radius is `|side_point − centre|`.
///
/// The side is implicit: a point outside the circle grows it, inside shrinks it.
/// A point at the centre, or a point on the circle (a zero offset), is an
/// explicit refusal rather than a silent no-op.
pub(crate) fn offset_circle(
    center: Point3,
    normal: Point3,
    radius: f64,
    side_point: Point3,
) -> CadResult<(SemanticGeometry, f64)> {
    let tol = offset_tolerance();
    let dx = side_point.x - center.x;
    let dy = side_point.y - center.y;
    let dz = side_point.z - center.z;
    let distance = (dx * dx + dy * dy + dz * dz).sqrt();
    if !distance.is_finite() || distance <= tol {
        return Err(CadError::InvalidInput(
            "OFFSET distance must be positive; pick a point away from the centre".into(),
        ));
    }
    if (distance - radius.abs()).abs() <= tol {
        return Err(CadError::InvalidInput(
            "OFFSET distance must be positive; pick a point off the circle".into(),
        ));
    }
    Ok((
        SemanticGeometry::Circle {
            center,
            normal,
            radius: distance,
        },
        distance,
    ))
}
/// Offset an ARC so its new radius is `|side_point − centre|`.
///
/// Exactly the CIRCLE distance model ([`offset_circle`]): the same 3D distance
/// decides the radius, so an arc and a circle sharing a centre/radius agree about
/// what the pick means. The arc keeps `center`, `normal`, `start` and `sweep`
/// byte-identical and only its `radius` changes (a negative sweep stays
/// negative). A degenerate radius, a pick at the centre and a zero offset are
/// named refusals, never a silent no-op.
pub(crate) fn offset_arc(
    center: Point3,
    normal: Point3,
    radius: f64,
    start: f64,
    sweep: f64,
    side_point: Point3,
) -> CadResult<(SemanticGeometry, f64)> {
    let tol = offset_tolerance();
    if !radius.is_finite() || radius <= tol {
        return Err(CadError::InvalidInput(format!(
            "OFFSET arc: source radius must be finite and positive, got {radius}"
        )));
    }
    let dx = side_point.x - center.x;
    let dy = side_point.y - center.y;
    let dz = side_point.z - center.z;
    let distance = (dx * dx + dy * dy + dz * dz).sqrt();
    if !distance.is_finite() || distance <= tol {
        return Err(CadError::InvalidInput(
            "OFFSET arc: distance must be positive; pick a point away from the centre".into(),
        ));
    }
    if (distance - radius).abs() <= tol {
        return Err(CadError::InvalidInput(
            "OFFSET arc: distance must be positive; pick a point off the arc's circle".into(),
        ));
    }
    let new_radius = distance;
    // The guard above already rejects a non-positive pick distance; this keeps
    // the constructed radius's own contract explicit if that ever changes.
    if !new_radius.is_finite() || new_radius <= tol {
        return Err(CadError::InvalidInput(format!(
            "OFFSET arc: computed radius must be finite and positive, got {new_radius}"
        )));
    }
    Ok((
        SemanticGeometry::Arc {
            center,
            normal,
            radius: new_radius,
            start,
            sweep,
        },
        new_radius,
    ))
}
