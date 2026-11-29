#![allow(unused_imports, unused_macros)]
use super::*;

/// One candidate fillet circle of an ellipse plan (the same ordering rule as
/// the analytic curve↔curve form).
pub(crate) struct EllipseCandidate {
    pub(crate) score: f64,
    pub(crate) feasible: bool,
    pub(crate) centre: Point3,
    pub(crate) first_tangent: Point3,
    pub(crate) second_tangent: Point3,
}
impl EllipseCandidate {
    pub(crate) fn outranks(&self, other: &Self) -> bool {
        match (self.feasible, other.feasible) {
            (true, false) => true,
            (false, true) => false,
            _ => self.score < other.score,
        }
    }
}
/// One +Z ELLIPSE participant of a FILLET.
///
/// The stored `start`/`sweep` are the ellipse's **parametric (eccentric)**
/// angles, exactly as the domain stores them, so a trim is an angle rewrite of
/// the same entity (never a re-approximation).
#[derive(Debug, Clone, Copy)]
pub(crate) struct EllipseCurve {
    pub center: Point3,
    /// Unit major-axis direction in the `+Z` plane.
    pub major: Point3,
    /// Unit minor-axis direction (`cross(+Z, major)`).
    pub minor: Point3,
    /// Semi-major length.
    pub a: f64,
    /// Semi-minor length.
    pub b: f64,
    pub start: f64,
    pub sweep: f64,
}
impl EllipseCurve {
    /// The point at parametric angle `theta`.
    pub(crate) fn point(self, theta: f64) -> Point3 {
        add(
            self.center,
            add(
                scale(self.major, self.a * theta.cos()),
                scale(self.minor, self.b * theta.sin()),
            ),
        )
    }

    /// The outward unit normal at parametric angle `theta` (`None` if it has no
    /// direction, which cannot happen for a validated `a, b > tol`).
    pub(super) fn normal(self, theta: f64) -> Option<Point3> {
        let normal = add(
            scale(self.major, self.b * theta.cos()),
            scale(self.minor, self.a * theta.sin()),
        );
        let len = length(normal);
        (len.is_finite() && len > 1e-12).then(|| scale(normal, 1.0 / len))
    }

    /// The parametric angle of a point nominally on the ellipse.
    pub(crate) fn theta_of(self, point: Point3) -> Option<f64> {
        if self.a <= 0.0 || self.b <= 0.0 {
            return None;
        }
        let offset = sub(point, self.center);
        let theta = (dot(offset, self.minor) / self.b).atan2(dot(offset, self.major) / self.a);
        theta.is_finite().then_some(theta)
    }

    /// The along-sweep position of `theta` from `start` (`0..2π`).
    pub(crate) fn position(self, theta: f64) -> f64 {
        let sign = self.sweep.signum();
        let mut value = (theta - self.start) * sign % std::f64::consts::TAU;
        if value < 0.0 {
            value += std::f64::consts::TAU;
        }
        value
    }

    pub(crate) fn span(self) -> f64 {
        self.sweep.abs()
    }
}
/// One resolved FILLET participant for the numeric ellipse forms.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Participant {
    Line {
        start: Point3,
        end: Point3,
    },
    Round {
        center: Point3,
        radius: f64,
        arc: Option<(f64, f64)>,
    },
    Ellipse(EllipseCurve),
}
/// The closest point of a participant's supporting curve.
pub(crate) struct ClosestPoint {
    pub(crate) distance: f64,
    pub(crate) point: Point3,
    /// The participant's own parameter at `point` (line projection / angle /
    /// ellipse eccentric angle / spline knot parameter), used by the tangency
    /// polish and by an exact sub-curve trim.
    pub(crate) parameter: f64,
}
impl Participant {
    /// Resolve one non-ELLIPSE participant of the numeric form.
    ///
    /// A SPLINE participant never reaches this form: the command dispatcher routes
    /// any pair containing a SPLINE to [`super::super::corner_spline`] first (the spline
    /// is the driver there). `None` keeps that refusal explicit instead of an
    /// unreachable panic.
    pub(crate) fn from_curve(curve: Curve) -> Option<Self> {
        match curve {
            Curve::Line { start, end } => Some(Self::Line { start, end }),
            Curve::Circle { center, radius } => Some(Self::Round {
                center,
                radius,
                arc: None,
            }),
            Curve::Arc {
                center,
                radius,
                start,
                sweep,
            } => Some(Self::Round {
                center,
                radius,
                arc: Some((start, sweep)),
            }),
            Curve::Ellipse(ellipse) => Some(Self::Ellipse(ellipse)),
            Curve::Spline(_) => None,
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Line { .. } => "LINE",
            Self::Round { arc: None, .. } => "CIRCLE",
            Self::Round { arc: Some(_), .. } => "ARC",
            Self::Ellipse(_) => "ELLIPSE",
        }
    }

    /// The z range this participant occupies (a line must be planar in XY).
    pub(crate) fn z_range(self) -> (f64, f64) {
        match self {
            Self::Line { start, end } => (start.z.min(end.z), start.z.max(end.z)),
            Self::Round { center, .. } => (center.z, center.z),
            Self::Ellipse(ellipse) => (ellipse.center.z, ellipse.center.z),
        }
    }

    pub(crate) fn validate(self, tol: f64) -> Result<(), String> {
        match self {
            Self::Line { start, end } => {
                if !is_finite_point(start) || !is_finite_point(end) {
                    return Err("FILLET.non_finite: the picked object must be finite".into());
                }
                if distance(start, end) <= tol {
                    return Err("FILLET.degenerate_line: the picked object has no direction".into());
                }
                Ok(())
            }
            Self::Round { radius, .. } => {
                if !radius.is_finite() || radius <= tol {
                    return Err("FILLET.degenerate_circle: the picked curve has no radius".into());
                }
                Ok(())
            }
            Self::Ellipse(ellipse) => {
                if !ellipse.a.is_finite()
                    || !ellipse.b.is_finite()
                    || ellipse.a <= tol
                    || ellipse.b <= tol
                {
                    return Err(
                        "FILLET.degenerate_ellipse: the picked ellipse has no usable axes".into(),
                    );
                }
                Ok(())
            }
        }
    }

    /// The closest point on the **supporting** curve (an arc's span is checked by
    /// [`Self::accepts`], not here).
    pub(crate) fn closest(self, from: Point3) -> Option<ClosestPoint> {
        match self {
            Self::Line { start, end } => {
                let direction = sub(end, start);
                let len = length(direction);
                if !len.is_finite() || len <= 1e-12 {
                    return None;
                }
                let unit = scale(direction, 1.0 / len);
                let along = dot(sub(from, start), unit);
                let point = add(start, scale(unit, along));
                Some(ClosestPoint {
                    distance: distance(point, from),
                    point,
                    parameter: along,
                })
            }
            Self::Round {
                center,
                radius,
                arc: _,
            } => {
                let offset = sub(from, center);
                let len = length(offset);
                if !len.is_finite() || len <= 1e-12 {
                    return None;
                }
                let point = add(center, scale(offset, radius / len));
                Some(ClosestPoint {
                    distance: distance(point, from),
                    point,
                    parameter: offset.y.atan2(offset.x),
                })
            }
            Self::Ellipse(ellipse) => closest_on_ellipse(ellipse, from),
        }
    }

    /// Whether a tangent point (and the pick) lies on the finite participant.
    pub(crate) fn accepts(self, tangent: Point3, pick: Point3, tol: f64) -> bool {
        match self {
            Self::Line { start, end } => {
                let direction = sub(end, start);
                let len = length(direction);
                if !len.is_finite() || len <= tol {
                    return false;
                }
                let unit = scale(direction, 1.0 / len);
                let tangent_along = dot(sub(tangent, start), unit);
                let pick_along = dot(sub(pick, start), unit);
                tangent_along > tol
                    && tangent_along <= len + 1e-9
                    && pick_along > tol
                    && pick_along <= len + 1e-9
            }
            Self::Round {
                center,
                radius,
                arc,
            } => {
                let Some((start, sweep)) = arc else {
                    return true;
                };
                let tangent_position = arc_position(center, start, sweep, tangent);
                let pick_position = arc_position(center, start, sweep, pick);
                tangent_position > tol
                    && tangent_position <= sweep.abs() + 1e-9
                    && pick_position <= sweep.abs() + 1e-9
                    && (radius - distance(tangent, center)).abs() <= 1e-7 * (1.0 + radius)
            }
            Self::Ellipse(ellipse) => ellipse_accepts(ellipse, tangent, pick, tol),
        }
    }

    /// Trim the participant at `tangent` on the pick side.
    pub(crate) fn trim(
        self,
        tangent: Point3,
        pick: Point3,
        tol: f64,
    ) -> Result<Option<GeometryUpdate>, String> {
        match self {
            Self::Line { start, end } => {
                retarget_pick_side((start, end), pick, tangent, tol, "FILLET").map(Some)
            }
            Self::Round {
                center,
                arc: Some((start, sweep)),
                ..
            } => trim_arc_to(center, start, sweep, tangent, pick, tol).map(Some),
            Self::Round { arc: None, .. } => Ok(None),
            Self::Ellipse(ellipse) => trim_ellipse(ellipse, tangent, pick, tol).map(Some),
        }
    }
}
/// Whether the tangent and pick both lie on the picked ellipse arc span.
pub(crate) fn ellipse_accepts(
    ellipse: EllipseCurve,
    tangent: Point3,
    pick: Point3,
    tol: f64,
) -> bool {
    let (Some(tangent_theta), Some(pick_theta)) =
        (ellipse.theta_of(tangent), ellipse.theta_of(pick))
    else {
        return false;
    };
    let span = ellipse.span();
    let tangent_position = ellipse.position(tangent_theta);
    let pick_position = ellipse.position(pick_theta);
    tangent_position > tol && tangent_position <= span + 1e-9 && pick_position <= span + 1e-9
}
/// Trim an elliptical arc to the tangent parameter on the pick side.
pub(crate) fn trim_ellipse(
    ellipse: EllipseCurve,
    tangent: Point3,
    pick: Point3,
    tol: f64,
) -> Result<GeometryUpdate, String> {
    let tangent_theta = ellipse.theta_of(tangent).ok_or_else(|| {
        "FILLET.degenerate_ellipse: the tangent point has no ellipse parameter".to_string()
    })?;
    let pick_theta = ellipse.theta_of(pick).ok_or_else(|| {
        "FILLET.pick_outside_ellipse: the pick has no ellipse parameter".to_string()
    })?;
    let span = ellipse.span();
    let tangent_position = ellipse.position(tangent_theta);
    let pick_position = ellipse.position(pick_theta);
    if tangent_position > span + 1e-9 {
        return Err(
            "FILLET.tangent_outside_ellipse: the tangent point does not lie on the picked \
             elliptical arc"
                .into(),
        );
    }
    if pick_position > span + 1e-9 {
        return Err(
            "FILLET.pick_outside_ellipse: the pick does not lie on the picked elliptical arc"
                .into(),
        );
    }
    if tangent_position <= tol {
        return Err(
            "FILLET.degenerate_ellipse: the tangent point is the elliptical arc's own start".into(),
        );
    }
    let sign = ellipse.sweep.signum();
    if pick_position <= tangent_position {
        let sweep = tangent_position * sign;
        if sweep.abs() <= tol {
            return Err("FILLET.degenerate_ellipse: the trim leaves no elliptical arc".into());
        }
        Ok(GeometryUpdate::Ellipse {
            start: ellipse.start,
            sweep,
        })
    } else {
        let sweep = (span - tangent_position) * sign;
        if sweep.abs() <= tol {
            return Err(
                "FILLET.degenerate_ellipse: the trim leaves a near-zero remainder of the picked \
                 elliptical arc"
                    .into(),
            );
        }
        Ok(GeometryUpdate::Ellipse {
            start: ellipse.start + tangent_position * sign,
            sweep,
        })
    }
}
/// The closest point of the supporting ellipse, by bounded numeric minimisation.
pub(crate) fn closest_on_ellipse(ellipse: EllipseCurve, from: Point3) -> Option<ClosestPoint> {
    let samples = 256usize;
    let sweep = ellipse.sweep;
    if !sweep.is_finite() || sweep.abs() <= 1e-12 {
        return None;
    }
    let mut best_theta = ellipse.start;
    let mut best = f64::INFINITY;
    for index in 0..samples {
        let theta = ellipse.start + sweep * (index as f64) / (samples as f64);
        let candidate = distance(ellipse.point(theta), from);
        if candidate < best {
            best = candidate;
            best_theta = theta;
        }
    }
    let step = sweep.abs() / samples as f64;
    let mut low = best_theta - step;
    let mut high = best_theta + step;
    for _ in 0..120 {
        let third = (high - low) / 3.0;
        let lower = low + third;
        let upper = high - third;
        if distance(ellipse.point(lower), from) < distance(ellipse.point(upper), from) {
            high = upper;
        } else {
            low = lower;
        }
    }
    let theta = refine_closest_parameter(ellipse, from, 0.5 * (low + high))?;
    let point = ellipse.point(theta);
    Some(ClosestPoint {
        distance: distance(point, from),
        point,
        parameter: theta,
    })
}
