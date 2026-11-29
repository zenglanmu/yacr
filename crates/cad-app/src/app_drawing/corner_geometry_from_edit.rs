#![allow(unused_imports, unused_macros)]
use super::*;

/// Map the shared two-line planner's result onto this module's plan type.
pub(crate) fn from_edit(edit: helpers::TwoLineEdit) -> TwoLinePlan {
    let line = |(start, end)| GeometryUpdate::Line { start, end };
    TwoLinePlan {
        first: Some(line(edit.first)),
        second: Some(line(edit.second)),
        inserted: edit.inserted,
    }
}
/// The shared [`helpers::TwoLineInput`] view of this module's input.
pub(crate) fn helper_input(input: &TwoLineInput) -> helpers::TwoLineInput {
    helpers::TwoLineInput {
        first: input.first,
        pick_first: input.pick_first,
        second: input.second,
        pick_second: input.pick_second,
    }
}
/// The CHAMFER construction a two-line invocation uses.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum ChamferSpec {
    /// `A` on the first object, `B` on the second (selection order).
    Distances { a: f64, b: f64 },
    /// The distance from the first object and the chamfer angle from it.
    Angle { distance: f64, angle_radians: f64 },
}
/// The one geometry update a two-line edit applies to a picked entity.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum GeometryUpdate {
    Line {
        start: Point3,
        end: Point3,
    },
    /// Rewrite an ARC's start angle and sweep (the trimmed pick side).
    Arc {
        start: f64,
        sweep: f64,
    },
    /// Rewrite an ELLIPSE's parametric start angle and sweep (the trimmed pick
    /// side); `center`/`normal`/`major_axis`/`ratio` are preserved.
    Ellipse {
        start: f64,
        sweep: f64,
    },
    /// Replace a SPLINE by the **exact** sub-curve on the trimmed pick side
    /// (knot insertion + truncation in `cad_geometry::sub_curve`; same degree,
    /// same weights, tangent point as an exact endpoint).
    Spline {
        geometry: Box<SemanticGeometry>,
    },
    /// Re-cut a CIRCLE into the ARC between its two crossings (the `R = 0`
    /// CIRCLE↔CIRCLE sharp corner). `center`/`normal`/`radius` are the entity's own
    /// and are preserved; the entity keeps its id, layer, space, draw order and
    /// source `type_key` — exactly the in-place CIRCLE → ARC change TRIM makes for
    /// a closed target with two cuts.
    CircleToArc {
        start: f64,
        sweep: f64,
    },
}
/// The resolved edit: optional updates for the two picks plus the optional new
/// entity (the chamfer LINE or the fillet ARC).
pub(crate) struct TwoLinePlan {
    pub first: Option<GeometryUpdate>,
    pub second: Option<GeometryUpdate>,
    pub inserted: Option<SemanticGeometry>,
}
/// The geometric kind a FILLET pick resolved to.
#[derive(Debug, Clone)]
pub(crate) enum Curve {
    Line {
        start: Point3,
        end: Point3,
    },
    Circle {
        center: Point3,
        radius: f64,
    },
    Arc {
        center: Point3,
        radius: f64,
        start: f64,
        sweep: f64,
    },
    Ellipse(EllipseCurve),
    /// A validated, shorthand-expanded SPLINE (see [`super::super::corner_spline`]).
    Spline(SplineCurve),
}
impl Curve {
    pub(crate) fn label(&self) -> &'static str {
        match self {
            Self::Line { .. } => "LINE",
            Self::Circle { .. } => "CIRCLE",
            Self::Arc { .. } => "ARC",
            Self::Ellipse(_) => "ELLIPSE",
            Self::Spline(_) => "SPLINE",
        }
    }

    /// Whether this participant is a *profiled* curve, i.e. a smooth curve with a
    /// one-parameter point/normal family: the numeric tangent forms own it as the
    /// driver (ELLIPSE in [`super::super::corner_ellipse`], SPLINE in
    /// [`super::super::corner_spline`]).
    pub(crate) fn is_profiled(&self) -> bool {
        matches!(self, Self::Ellipse(_) | Self::Spline(_))
    }
}
/// The corner of two infinite lines and the pick-side frame.
pub(crate) struct Frame {
    pub(crate) corner: Point3,
    pub(crate) dir1: (f64, f64),
    pub(crate) dir2: (f64, f64),
    pub(crate) keep1: Point3,
    pub(crate) keep1_is_start: bool,
    pub(crate) reach1: f64,
    pub(crate) keep2: Point3,
    pub(crate) keep2_is_start: bool,
    pub(crate) reach2: f64,
}
/// Which command a two-line plan serves (labels + diagnostic text).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum TwoLineCommandKind {
    Chamfer { spec: ChamferSpec, trim: bool },
    Fillet { radius: f64, trim: bool },
}
impl TwoLineCommandKind {
    pub(crate) fn labels(self) -> (&'static str, &'static str) {
        match self {
            Self::Chamfer { .. } => ("CHAMFER", "chamfer lines"),
            Self::Fillet { .. } => ("FILLET", "fillet lines"),
        }
    }

    pub(crate) fn diagnostic(self) -> String {
        match self {
            Self::Chamfer { spec, trim } => format!(
                "CHAMFER: {}; trim={trim} (a LINE joins the objects unless the result is \
                 intersect-only)",
                match spec {
                    ChamferSpec::Distances { a, b } => format!("distance A={a}, B={b}"),
                    ChamferSpec::Angle {
                        distance,
                        angle_radians,
                    } => format!(
                        "distance={distance}, angle={} deg",
                        angle_radians.to_degrees()
                    ),
                }
            ),
            Self::Fillet { radius, trim } => format!(
                "FILLET: radius={radius}; trim={trim} (a tangent ARC is inserted unless R=0)"
            ),
        }
    }
}
/// The resolved geometry of the two picked straight lines.
pub(crate) struct TwoLineInput {
    pub first: (Point3, Point3),
    pub pick_first: Point3,
    pub second: (Point3, Point3),
    pub pick_second: Point3,
}
pub(crate) fn pt(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}
/// A finite, non-degenerate unit XY direction.
pub(crate) fn unit_xy(
    from: Point3,
    to: Point3,
    tol: f64,
    command: &str,
) -> Result<(f64, f64), String> {
    let dx = to.x - from.x;
    let dy = to.y - from.y;
    let len = dx.hypot(dy);
    if !len.is_finite() || len <= tol {
        return Err(format!(
            "{command}.degenerate_line: the picked object has no direction"
        ));
    }
    Ok((dx / len, dy / len))
}
pub(crate) fn point_from(corner: Point3, dir: (f64, f64), dist: f64) -> Point3 {
    pt(corner.x + dir.0 * dist, corner.y + dir.1 * dist, corner.z)
}
pub(crate) fn retarget(keep_is_start: bool, keep: Point3, target: Point3) -> GeometryUpdate {
    GeometryUpdate::Line {
        start: if keep_is_start { keep } else { target },
        end: if keep_is_start { target } else { keep },
    }
}
/// Resolve the intersection corner and the pick-side arms of two straight lines.
pub(crate) fn corner_frame(input: &TwoLineInput, tol: f64, command: &str) -> Result<Frame, String> {
    let TwoLineInput {
        first: (a1, a2),
        pick_first: p1,
        second: (b1, b2),
        pick_second: p2,
    } = *input;
    if !is_finite_point(a1)
        || !is_finite_point(a2)
        || !is_finite_point(p1)
        || !is_finite_point(b1)
        || !is_finite_point(b2)
        || !is_finite_point(p2)
    {
        return Err(format!("{command}.non_finite: picks must be finite"));
    }
    let z_tol = 1e-9 * (1.0 + a1.z.abs() + a2.z.abs() + b1.z.abs() + b2.z.abs());
    if (a2.z - a1.z).abs() > z_tol || (b1.z - a1.z).abs() > z_tol || (b2.z - a1.z).abs() > z_tol {
        return Err(format!(
            "{command}.not_coplanar: needs two coplanar (+Z) straight objects"
        ));
    }
    let (u1x, u1y) = unit_xy(a1, a2, tol, command)?;
    let (u2x, u2y) = unit_xy(b1, b2, tol, command)?;
    let corner = match infinite_line_intersection(a1, a2, b1, b2, tol) {
        LineIntersection::Point(corner) => corner,
        LineIntersection::Parallel => {
            return Err(format!(
                "{command}.lines_parallel: the two lines are parallel and meet no unique corner"
            ));
        }
        LineIntersection::Collinear => {
            return Err(format!(
                "{command}.lines_collinear: the two lines are collinear and have no unique corner"
            ));
        }
    };
    let s1 = (p1.x - corner.x) * u1x + (p1.y - corner.y) * u1y;
    if !s1.is_finite() || s1.abs() <= tol {
        return Err(format!(
            "{command}.pick_at_corner: the pick must be away from the corner"
        ));
    }
    let dir1 = if s1 > 0.0 { (u1x, u1y) } else { (-u1x, -u1y) };
    let s2 = (p2.x - corner.x) * u2x + (p2.y - corner.y) * u2y;
    if !s2.is_finite() || s2.abs() <= tol {
        return Err(format!(
            "{command}.pick_at_corner: the pick must be away from the corner"
        ));
    }
    let dir2 = if s2 > 0.0 { (u2x, u2y) } else { (-u2x, -u2y) };
    let along1_start = (a1.x - corner.x) * dir1.0 + (a1.y - corner.y) * dir1.1;
    let along1_end = (a2.x - corner.x) * dir1.0 + (a2.y - corner.y) * dir1.1;
    let keep1_is_start = along1_start >= along1_end;
    let (keep1, reach1) = if keep1_is_start {
        (a1, along1_start)
    } else {
        (a2, along1_end)
    };
    let along2_start = (b1.x - corner.x) * dir2.0 + (b1.y - corner.y) * dir2.1;
    let along2_end = (b2.x - corner.x) * dir2.0 + (b2.y - corner.y) * dir2.1;
    let keep2_is_start = along2_start >= along2_end;
    let (keep2, reach2) = if keep2_is_start {
        (b1, along2_start)
    } else {
        (b2, along2_end)
    };
    Ok(Frame {
        corner,
        dir1,
        dir2,
        keep1,
        keep1_is_start,
        reach1,
        keep2,
        keep2_is_start,
        reach2,
    })
}
/// The interior angle between the two pick-side arms (`∈ (0, π)`).
pub(crate) fn frame_angle(frame: &Frame) -> f64 {
    (frame.dir1.0 * frame.dir2.0 + frame.dir1.1 * frame.dir2.1)
        .clamp(-1.0, 1.0)
        .acos()
}
/// Plan CHAMFER of two straight lines.
pub(crate) fn plan_chamfer_two_line(
    input: &TwoLineInput,
    spec: ChamferSpec,
    trim: bool,
    tol: f64,
) -> Result<TwoLinePlan, String> {
    let frame = corner_frame(input, tol, "CHAMFER")?;
    if trim {
        if let ChamferSpec::Distances { a, b } = spec {
            // The ordinary distance/distance trim-on form is the shared ADR 0016
            // planner; the angle and No-Trim forms below are this module's.
            return helpers::plan_chamfer(&helper_input(input), a, b, tol)
                .map(from_edit)
                .map_err(|message| format!("CHAMFER.{message}"));
        }
    }
    let (d1, d2) = match spec {
        ChamferSpec::Distances { a, b } => {
            if !a.is_finite() || a < 0.0 || !b.is_finite() || b < 0.0 {
                return Err(
                    "CHAMFER.distance_negative: the distances must be finite and non-negative"
                        .into(),
                );
            }
            (a, b)
        }
        ChamferSpec::Angle {
            distance,
            angle_radians,
        } => {
            if !distance.is_finite() || distance < 0.0 {
                return Err(
                    "CHAMFER.distance_negative: the distance must be finite and non-negative"
                        .into(),
                );
            }
            if !angle_radians.is_finite() || angle_radians < 0.0 {
                return Err(
                    "CHAMFER.angle_out_of_range: the angle must be finite and non-negative".into(),
                );
            }
            if angle_radians == 0.0 {
                if distance > tol {
                    // A zero angle with a positive length would lay the "chamfer"
                    // along the first object (second distance 0), i.e. duplicate
                    // the picked edge instead of cutting a distinct one. Not
                    // documented by AutoCAD, so this build refuses by name.
                    return Err(
                        "CHAMFER.angle_zero: a zero angle with a positive distance would lie \
                         along the first object and cut no distinct edge"
                            .into(),
                    );
                }
                (0.0, 0.0)
            } else {
                // The angle is measured from the first object; the chamfer line
                // from `t1` at angle α meets the second arm at
                // `d₂ = d·sin α / sin(φ + α)`.
                let phi = frame_angle(&frame);
                let denominator = (phi + angle_radians).sin();
                if !denominator.is_finite() || denominator <= 1e-9 {
                    return Err(format!(
                        "CHAMFER.angle_out_of_range: the angle {} deg leaves no wedge on the \
                         second object",
                        angle_radians.to_degrees()
                    ));
                }
                let d2 = distance * angle_radians.sin() / denominator;
                if !d2.is_finite() || d2 < 0.0 {
                    return Err(
                        "CHAMFER.angle_out_of_range: the angle cannot define the second distance"
                            .into(),
                    );
                }
                (distance, d2)
            }
        }
    };
    if d1 <= tol && d2 <= tol {
        // Both zero: extend/trim the two objects to the intersection, create nothing.
        if !trim {
            return Err(
                "CHAMFER.trim_off_no_chamfer: with trim off the intersect-only form creates \
                 nothing"
                    .into(),
            );
        }
        if frame.reach1 <= tol || frame.reach2 <= tol {
            return Err(
                "CHAMFER.degenerate_line: a picked line collapses when moved to the corner".into(),
            );
        }
        return Ok(TwoLinePlan {
            first: Some(retarget(frame.keep1_is_start, frame.keep1, frame.corner)),
            second: Some(retarget(frame.keep2_is_start, frame.keep2, frame.corner)),
            inserted: None,
        });
    }
    if trim && (d1 >= frame.reach1 - tol || d2 >= frame.reach2 - tol) {
        return Err("CHAMFER.distance_too_long: a distance collapses the kept segment".into());
    }
    let t1 = point_from(frame.corner, frame.dir1, d1);
    let t2 = point_from(frame.corner, frame.dir2, d2);
    if distance(t1, t2) <= tol {
        return Err(
            "CHAMFER.degenerate_join: the two chamfer points coincide; nothing to join".into(),
        );
    }
    let (first, second) = if trim {
        (
            Some(retarget(frame.keep1_is_start, frame.keep1, t1)),
            Some(retarget(frame.keep2_is_start, frame.keep2, t2)),
        )
    } else {
        (None, None)
    };
    Ok(TwoLinePlan {
        first,
        second,
        inserted: Some(SemanticGeometry::Line { start: t1, end: t2 }),
    })
}
