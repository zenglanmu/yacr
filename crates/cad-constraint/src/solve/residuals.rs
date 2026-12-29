pub(crate) fn residuals(
    state: &[Point],
    radii: &[f64],
    constraints: &[Constraint],
) -> Result<Vec<f64>, SolveError> {
    let mut rows = Vec::new();
    for constraint in constraints {
        match *constraint {
            Constraint::Coincident { a, b } => {
                let first = point(state, a)?;
                let second = point(state, b)?;
                rows.push(first[0] - second[0]);
                rows.push(first[1] - second[1]);
            }
            Constraint::Horizontal { a, b } => {
                let first = point(state, a)?;
                let second = point(state, b)?;
                rows.push(first[1] - second[1]);
            }
            Constraint::Vertical { a, b } => {
                let first = point(state, a)?;
                let second = point(state, b)?;
                rows.push(first[0] - second[0]);
            }
            Constraint::Parallel { a1, b1, a2, b2 } => {
                let first = direction(state, a1, b1)?;
                let second = direction(state, a2, b2)?;
                // Cross product of unit directions: bounded, scale-free.
                rows.push(first[0] * second[1] - first[1] * second[0]);
            }
            Constraint::Perpendicular { a1, b1, a2, b2 } => {
                let first = direction(state, a1, b1)?;
                let second = direction(state, a2, b2)?;
                rows.push(first[0] * second[0] + first[1] * second[1]);
            }
            Constraint::EqualLength { a1, b1, a2, b2 } => {
                let first = point(state, a1)?;
                let second = point(state, b1)?;
                let third = point(state, a2)?;
                let fourth = point(state, b2)?;
                let left = (second[0] - first[0]).hypot(second[1] - first[1]);
                let right = (fourth[0] - third[0]).hypot(fourth[1] - third[1]);
                rows.push(left - right);
            }
            Constraint::Distance { a, b, value } => {
                if !value.is_finite() || value < 0.0 {
                    return Err(SolveError::InvalidDistance);
                }
                let first = point(state, a)?;
                let second = point(state, b)?;
                rows.push((second[0] - first[0]).hypot(second[1] - first[1]) - value);
            }
            Constraint::AxisDistance { a, b, axis, value } => {
                if axis > 1 || !value.is_finite() {
                    return Err(SolveError::InvalidCoordinate);
                }
                let first = point(state, a)?;
                let second = point(state, b)?;
                rows.push(second[axis] - first[axis] - value);
            }
            Constraint::Coordinate { point, axis, value } => {
                if axis > 1 || !value.is_finite() {
                    return Err(SolveError::InvalidCoordinate);
                }
                rows.push(
                    state.get(point).ok_or(SolveError::IndexOutOfRange {
                        index: point,
                        points: state.len(),
                    })?[axis]
                        - value,
                );
            }
            Constraint::Radius { radius, value } => {
                if !value.is_finite() || value <= 0.0 {
                    return Err(SolveError::InvalidRadius);
                }
                rows.push(radius_value(radii, radius)? - value);
            }
            Constraint::Diameter { radius, value } => {
                if !value.is_finite() || value <= 0.0 {
                    return Err(SolveError::InvalidRadius);
                }
                rows.push(2.0 * radius_value(radii, radius)? - value);
            }
            Constraint::Angle {
                a1,
                b1,
                a2,
                b2,
                value,
            } => {
                if !value.is_finite() || value <= 0.0 || value >= std::f64::consts::PI {
                    return Err(SolveError::InvalidAngle);
                }
                let first = direction(state, a1, b1)?;
                let second = direction(state, a2, b2)?;
                let angle = (first[0] * second[1] - first[1] * second[0])
                    .atan2(first[0] * second[0] + first[1] * second[1]);
                // Wrap to the short arc so a target just under pi converges from
                // either side instead of spinning the segment.
                let mut difference = angle - value;
                while difference > std::f64::consts::PI {
                    difference -= std::f64::consts::TAU;
                }
                while difference < -std::f64::consts::PI {
                    difference += std::f64::consts::TAU;
                }
                rows.push(difference);
            }
            Constraint::Tangent {
                a,
                b,
                center,
                radius,
                side,
            } => {
                let normal = direction(state, a, b)?;
                let origin = point(state, a)?;
                let hub = point(state, center)?;
                let signed = normal[0] * (hub[1] - origin[1]) - normal[1] * (hub[0] - origin[0]);
                let side = match side {
                    Some(side) => {
                        if !side.is_finite() || (side != 1.0 && side != -1.0) {
                            return Err(SolveError::InvalidTangentSide);
                        }
                        side
                    }
                    // A legacy row (no stored side) keeps the current side:
                    // the same sign rule the application layer used before the
                    // side was persisted, with `0.0` treated as `+1`.
                    None => {
                        if signed < 0.0 {
                            -1.0
                        } else {
                            1.0
                        }
                    }
                };
                rows.push(signed - side * radius_value(radii, radius)?);
            }
            Constraint::TangentEllipse {
                a,
                b,
                center,
                e1,
                e2,
                major,
                minor,
                side,
            } => {
                let valid = major.is_finite()
                    && major > 1e-9
                    && minor.is_finite()
                    && minor > 1e-9
                    && center.iter().all(|value| value.is_finite())
                    && e1.iter().all(|value| value.is_finite())
                    && e2.iter().all(|value| value.is_finite());
                if !valid {
                    return Err(SolveError::InvalidEllipse);
                }
                let direction = direction(state, a, b)?;
                let origin = point(state, a)?;
                // Unit left normal of `a -> b`; `dot(normal, center - a)` is
                // the same signed distance of the center used by `Tangent`.
                let normal = [-direction[1], direction[0]];
                let signed =
                    normal[0] * (center[0] - origin[0]) + normal[1] * (center[1] - origin[1]);
                let side = match side {
                    Some(side) => {
                        if !side.is_finite() || (side != 1.0 && side != -1.0) {
                            return Err(SolveError::InvalidTangentSide);
                        }
                        side
                    }
                    None => {
                        if signed < 0.0 {
                            -1.0
                        } else {
                            1.0
                        }
                    }
                };
                // Support half-width of the ellipse along the line normal: the
                // distance from the center to either tangent parallel to the
                // line.
                let along_major = normal[0] * e1[0] + normal[1] * e1[1];
                let along_minor = normal[0] * e2[0] + normal[1] * e2[1];
                let half_width = (major * along_major).hypot(minor * along_minor);
                rows.push(signed - side * half_width);
            }
            Constraint::Midpoint { point: hub, a, b } => {
                let first = point(state, a)?;
                let second = point(state, b)?;
                let current = point(state, hub)?;
                rows.push(current[0] - (first[0] + second[0]) * 0.5);
                rows.push(current[1] - (first[1] + second[1]) * 0.5);
            }
            Constraint::MidpointArc {
                point: at,
                center,
                radius,
                e,
            } => {
                if !(e[0].is_finite() && e[1].is_finite()) {
                    return Err(SolveError::InvalidMidpointArc);
                }
                let current = point(state, at)?;
                let hub = point(state, center)?;
                let value = radius_value(radii, radius)?;
                rows.push(current[0] - (hub[0] + value * e[0]));
                rows.push(current[1] - (hub[1] + value * e[1]));
            }
            Constraint::SymmetricAboutLine { p1, p2, a, b } => {
                let normal = direction(state, a, b)?;
                let origin = point(state, a)?;
                let first = point(state, p1)?;
                let second = point(state, p2)?;
                let mid = [(first[0] + second[0]) * 0.5, (first[1] + second[1]) * 0.5];
                rows.push(normal[0] * (mid[1] - origin[1]) - normal[1] * (mid[0] - origin[0]));
                rows.push(normal[0] * (second[0] - first[0]) + normal[1] * (second[1] - first[1]));
            }
            Constraint::SymmetricRadials {
                c1,
                c2,
                r1,
                r2,
                a,
                b,
            } => {
                let normal = direction(state, a, b)?;
                let origin = point(state, a)?;
                let first = point(state, c1)?;
                let second = point(state, c2)?;
                let mid = [(first[0] + second[0]) * 0.5, (first[1] + second[1]) * 0.5];
                rows.push(normal[0] * (mid[1] - origin[1]) - normal[1] * (mid[0] - origin[0]));
                rows.push(normal[0] * (second[0] - first[0]) + normal[1] * (second[1] - first[1]));
                rows.push(radius_value(radii, r1)? - radius_value(radii, r2)?);
            }
            Constraint::FixedPoint { point: at, x, y } => {
                if !x.is_finite() || !y.is_finite() {
                    return Err(SolveError::InvalidCoordinate);
                }
                let current = point(state, at)?;
                rows.push(current[0] - x);
                rows.push(current[1] - y);
            }
            Constraint::PointOnLine { point: at, a, b } => {
                let normal = direction(state, a, b)?;
                let origin = point(state, a)?;
                let current = point(state, at)?;
                rows.push(
                    normal[0] * (current[1] - origin[1]) - normal[1] * (current[0] - origin[0]),
                );
            }
            Constraint::PointOnCircle {
                point: at,
                center,
                radius,
            } => {
                let current = point(state, at)?;
                let hub = point(state, center)?;
                let value = radius_value(radii, radius)?;
                rows.push((current[0] - hub[0]).hypot(current[1] - hub[1]) - value);
            }
            Constraint::PointOnArc {
                point: at,
                center,
                radius,
                start,
                sweep,
            } => {
                if !start.is_finite() || !sweep.is_finite() {
                    return Err(SolveError::InvalidArc);
                }
                let current = point(state, at)?;
                let hub = point(state, center)?;
                let value = radius_value(radii, radius)?;
                if !value.is_finite() {
                    return Err(SolveError::InvalidArc);
                }
                let v = [current[0] - hub[0], current[1] - hub[1]];
                let dist = v[0].hypot(v[1]);
                let tau = std::f64::consts::TAU;
                let wrap = |angle: f64| {
                    let mut delta = angle % tau;
                    if delta < 0.0 {
                        delta += tau;
                    }
                    delta
                };
                let nearest = if dist <= 1e-12 {
                    // The point is at the center, so no radial direction is
                    // defined: fall back to the arc's mid-sweep direction.
                    let mid = start + sweep * 0.5;
                    [hub[0] + value * mid.cos(), hub[1] + value * mid.sin()]
                } else {
                    let phi = v[1].atan2(v[0]);
                    let inside = if sweep >= 0.0 {
                        wrap(phi - start) <= sweep
                    } else {
                        wrap(start - phi) <= -sweep
                    };
                    if inside {
                        [hub[0] + value * v[0] / dist, hub[1] + value * v[1] / dist]
                    } else {
                        let end = start + sweep;
                        let e0 = [hub[0] + value * start.cos(), hub[1] + value * start.sin()];
                        let e1 = [hub[0] + value * end.cos(), hub[1] + value * end.sin()];
                        let d0 = (current[0] - e0[0]).hypot(current[1] - e0[1]);
                        let d1 = (current[0] - e1[0]).hypot(current[1] - e1[1]);
                        if d0 <= d1 {
                            e0
                        } else {
                            e1
                        }
                    }
                };
                rows.push(current[0] - nearest[0]);
                rows.push(current[1] - nearest[1]);
            }
            Constraint::PointOnEllipse {
                point: at,
                center,
                e1,
                e2,
                a,
                b,
            } => {
                let valid = a.is_finite()
                    && a > 1e-9
                    && b.is_finite()
                    && b > 1e-9
                    && e1.iter().all(|value| value.is_finite())
                    && e2.iter().all(|value| value.is_finite());
                if !valid {
                    return Err(SolveError::InvalidEllipse);
                }
                let current = point(state, at)?;
                let d = [current[0] - center[0], current[1] - center[1]];
                let u = (d[0] * e1[0] + d[1] * e1[1]) / a;
                let v = (d[0] * e2[0] + d[1] * e2[1]) / b;
                rows.push(u * u + v * v - 1.0);
            }
            Constraint::PointOnEllipseArc {
                point: at,
                center,
                e1,
                e2,
                major,
                minor,
                start,
                sweep,
            } => {
                let valid = major.is_finite()
                    && major > 1e-9
                    && minor.is_finite()
                    && minor > 1e-9
                    && center.iter().all(|value| value.is_finite())
                    && e1.iter().all(|value| value.is_finite())
                    && e2.iter().all(|value| value.is_finite())
                    && start.is_finite()
                    && sweep.is_finite();
                if !valid {
                    return Err(SolveError::InvalidEllipse);
                }
                let current = point(state, at)?;
                let d = [current[0] - center[0], current[1] - center[1]];
                let px = d[0] * e1[0] + d[1] * e1[1];
                let py = d[0] * e2[0] + d[1] * e2[1];
                let tau = std::f64::consts::TAU;
                let eval = |theta: f64| -> [f64; 2] {
                    let cos = theta.cos();
                    let sin = theta.sin();
                    [
                        center[0] + major * cos * e1[0] + minor * sin * e2[0],
                        center[1] + major * cos * e1[1] + minor * sin * e2[1],
                    ]
                };
                let wrap = |angle: f64| {
                    let mut delta = angle % tau;
                    if delta < 0.0 {
                        delta += tau;
                    }
                    delta
                };
                if (major - minor).abs() <= 1e-12 * major.max(minor) {
                    // A circular ellipse uses the same nearest-point rule as
                    // `PointOnArc`; the angle is measured in the e1/e2 frame.
                    let dist = px.hypot(py);
                    let nearest = if dist <= 1e-12 {
                        eval(start + sweep * 0.5)
                    } else {
                        let phi = py.atan2(px);
                        let inside = if sweep >= 0.0 {
                            wrap(phi - start) <= sweep
                        } else {
                            wrap(start - phi) <= -sweep
                        };
                        if inside {
                            [
                                center[0] + major * d[0] / dist,
                                center[1] + major * d[1] / dist,
                            ]
                        } else {
                            let first = eval(start);
                            let last = eval(start + sweep);
                            let d0 = (current[0] - first[0]).hypot(current[1] - first[1]);
                            let d1 = (current[0] - last[0]).hypot(current[1] - last[1]);
                            if d0 <= d1 {
                                first
                            } else {
                                last
                            }
                        }
                    };
                    rows.push(current[0] - nearest[0]);
                    rows.push(current[1] - nearest[1]);
                } else {
                    // The covered angle set is the closed interval between
                    // `start` and `start + sweep`; a full turn is the whole
                    // period when `|sweep| >= 2*pi`.
                    let (lo, hi) = if sweep.abs() >= tau - 1e-12 {
                        (0.0, tau)
                    } else {
                        let end = start + sweep;
                        (start.min(end), start.max(end))
                    };
                    let stationarity = |theta: f64| -> f64 {
                        let (sin, cos) = theta.sin_cos();
                        (major * major - minor * minor) * sin * cos - major * px * sin
                            + minor * py * cos
                    };
                    let steps = 32usize;
                    let zero = 1e-9;
                    let mut roots: Vec<f64> = Vec::new();
                    let mut previous_theta = lo;
                    let mut previous = stationarity(lo);
                    if previous.abs() <= zero {
                        roots.push(lo);
                    }
                    for step in 1..=steps {
                        let theta = lo + (hi - lo) * (step as f64) / (steps as f64);
                        let value = stationarity(theta);
                        if value.abs() <= zero {
                            roots.push(theta);
                        } else if previous * value < 0.0 {
                            let (mut a, mut b) = (previous_theta, theta);
                            let mut fa = previous;
                            for _ in 0..40 {
                                let mid = 0.5 * (a + b);
                                let fm = stationarity(mid);
                                if fm == 0.0 {
                                    a = mid;
                                    b = mid;
                                    break;
                                }
                                if fa * fm <= 0.0 {
                                    b = mid;
                                } else {
                                    a = mid;
                                    fa = fm;
                                }
                            }
                            roots.push(0.5 * (a + b));
                        }
                        previous_theta = theta;
                        previous = value;
                    }
                    // Candidates are the stationary roots in ascending angle
                    // order followed by the two arc endpoints. Keeping only a
                    // strictly smaller squared distance makes ties
                    // deterministic (earlier candidate wins).
                    let mut best = [0.0; 2];
                    let mut best_sq = f64::INFINITY;
                    for theta in roots.into_iter().chain([lo, hi]) {
                        let candidate = eval(theta);
                        let dx = current[0] - candidate[0];
                        let dy = current[1] - candidate[1];
                        let sq = dx * dx + dy * dy;
                        if sq < best_sq {
                            best = candidate;
                            best_sq = sq;
                        }
                    }
                    rows.push(current[0] - best[0]);
                    rows.push(current[1] - best[1]);
                }
            }
        }
    }
    Ok(rows)
}
