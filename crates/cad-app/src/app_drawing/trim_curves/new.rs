#![allow(unused_imports, unused_macros)]
use super::*;

impl TargetCurve {
    /// The supported targets: LINE, ARC and CIRCLE, plus SPLINE (`supported` names
    /// the set in the refusal so TRIM and EXTEND stay honest about their own
    /// subset). EXTEND builds this variant only for TRIM-style target resolution;
    /// its SPLINE continuation is planned by `super::super::extend_spline`.
    ///
    /// An ARC whose sweep exceeds one full turn is refused: it has no single
    /// periodic period, so its cuts would fold at the wrong place.
    ///
    /// An ELLIPSE is **not** accepted here: this constructor is the shared one for
    /// every [`TargetCurve`] consumer (BREAK/DIVIDE/LENGTHEN/TREX/EXTRIM), and
    /// widening their kind list is not part of this lane. TRIM/EXTEND use
    /// [`Self::new_trim_extend`].
    pub(crate) fn new(
        geometry: &SemanticGeometry,
        command: &str,
        supported: &str,
    ) -> CadResult<Self> {
        Self::build(geometry, command, supported, false)
    }

    /// The TRIM/EXTEND constructor: [`Self::new`] **plus** an `ELLIPSE` (and
    /// elliptical arc) target.
    ///
    /// An ellipse is a genuinely parameterised conic in this domain
    /// (`center`/`normal`/`major_axis`/`ratio`/`start`/`sweep`), so a cut is a
    /// parameter value and the kept piece is the same ellipse with a new
    /// `start`/`sweep` — no refit, no polyline, no new variant.
    pub(crate) fn new_trim_extend(
        geometry: &SemanticGeometry,
        command: &str,
        supported: &str,
    ) -> CadResult<Self> {
        Self::build(geometry, command, supported, true)
    }

    fn build(
        geometry: &SemanticGeometry,
        command: &str,
        supported: &str,
        accept_ellipse: bool,
    ) -> CadResult<Self> {
        match geometry {
            SemanticGeometry::Line { start, end } => Ok(Self::Line {
                start: *start,
                end: *end,
            }),
            SemanticGeometry::Arc {
                center,
                normal,
                radius,
                start,
                sweep,
            } => {
                // More than one full turn has no single periodic period, so its
                // cuts would fold at the wrong place: refuse instead of guessing.
                if !sweep.is_finite() || sweep.abs() > TAU + 1e-9 {
                    return Err(CadError::Unsupported(format!(
                        "{command} target ARC sweep must be at most one full turn, got {sweep}"
                    )));
                }
                Ok(Self::Arc {
                    center: *center,
                    normal: *normal,
                    radius: radius.abs(),
                    start: *start,
                    sweep: *sweep,
                })
            }
            SemanticGeometry::Circle {
                center,
                normal,
                radius,
            } => Ok(Self::Arc {
                center: *center,
                normal: *normal,
                radius: radius.abs(),
                start: 0.0,
                sweep: TAU,
            }),
            SemanticGeometry::Ellipse {
                center,
                normal,
                major_axis,
                ratio,
                start,
                sweep,
            } if accept_ellipse => {
                if !sweep.is_finite() || sweep.abs() > TAU + 1e-9 {
                    return Err(CadError::Unsupported(format!(
                        "{command} target ELLIPSE sweep must be at most one full turn, got {sweep}"
                    )));
                }
                if ellipse_frame(*normal, *major_axis, *ratio).is_none() {
                    return Err(CadError::Unsupported(format!(
                        "{command} target ELLIPSE is degenerate: its stored major axis or ratio \
                         has no parameterisation"
                    )));
                }
                Ok(Self::Ellipse {
                    center: *center,
                    normal: *normal,
                    major_axis: *major_axis,
                    ratio: *ratio,
                    start: *start,
                    sweep: *sweep,
                })
            }
            SemanticGeometry::Spline {
                degree,
                knots,
                control_points,
                weights,
                closed,
            } => Ok(Self::Spline(Box::new(SplineTarget::new(
                *degree,
                knots,
                control_points,
                weights,
                *closed,
            )?))),
            other => Err(CadError::Unsupported(format!(
                "{command} target must be {supported}; {} is not supported",
                geometry_kind(other)
            ))),
        }
    }

    /// A short lowercase label for plan-level messages ("line", "arc", "circle",
    /// "ellipse", "spline").
    pub(crate) fn label(&self) -> &'static str {
        match self {
            Self::Line { .. } => "line",
            Self::Arc { .. } if self.is_periodic() => "circle",
            Self::Arc { .. } => "arc",
            Self::Ellipse { .. } if self.is_periodic() => "ellipse",
            Self::Ellipse { .. } => "elliptical arc",
            Self::Spline(_) => "spline",
        }
    }

    /// A full circle has no ends: its parameter space wraps.
    ///
    /// A SPLINE is never periodic here: TRIM splits its stored knot domain as an
    /// open interval, so a closed spline keeps the open seam its knot domain
    /// describes (its start/end, not a wrap). The stored closed flag is carried
    /// but not used by this command.
    pub(crate) fn is_periodic(&self) -> bool {
        matches!(
            self,
            Self::Arc { sweep, .. } | Self::Ellipse { sweep, .. }
                if sweep.abs() >= TAU - 1e-9
        )
    }

    /// The target's world length (chord for a line, arc length for an arc, a
    /// sampled chord length for a spline or an ellipse).
    pub(crate) fn length(&self) -> f64 {
        match self {
            Self::Line { start, end } => length(sub(*end, *start)),
            Self::Arc { radius, sweep, .. } => radius * sweep.abs(),
            // Sampled: an ellipse has no closed-form arc length. It is used only
            // for the parameter tolerance and the degenerate-span guard, never
            // reported as a measurement.
            Self::Ellipse { .. } => {
                const SEGMENTS: usize = 256;
                let mut total = 0.0;
                let mut previous = self.point_at(0.0);
                for index in 1..=SEGMENTS {
                    let point = self.point_at(index as f64 / SEGMENTS as f64);
                    total += length(sub(point, previous));
                    previous = point;
                }
                total
            }
            Self::Spline(spline) => spline.length(),
        }
    }

    /// The finite geometry the trim cuts are resolved against.
    pub(crate) fn geometry(&self) -> SemanticGeometry {
        match self {
            Self::Line { start, end } => SemanticGeometry::Line {
                start: *start,
                end: *end,
            },
            Self::Arc {
                center,
                normal,
                radius,
                start,
                sweep,
            } => SemanticGeometry::Arc {
                center: *center,
                normal: *normal,
                radius: *radius,
                start: *start,
                sweep: *sweep,
            },
            Self::Ellipse {
                center,
                normal,
                major_axis,
                ratio,
                start,
                sweep,
            } => SemanticGeometry::Ellipse {
                center: *center,
                normal: *normal,
                major_axis: *major_axis,
                ratio: *ratio,
                start: *start,
                sweep: *sweep,
            },
            // The shorthand-expanded form, so the intersector never has to decide
            // what `knots: []` means: that decision is made once, by the target.
            Self::Spline(spline) => spline.geometry(),
        }
    }

    /// The point at parameter `u` (extrapolated outside `[0, 1]` for a LINE/ARC/
    /// ELLIPSE; a SPLINE has no continuation, so it is clamped to the knot
    /// domain).
    pub(crate) fn point_at(&self, u: f64) -> Point3 {
        match self {
            Self::Line { start, end } => add(*start, scale(sub(*end, *start), u)),
            Self::Arc {
                center,
                normal,
                radius,
                start,
                sweep,
            } => {
                let (ax, ay, _) = cad_geometry::arbitrary_axis(*normal);
                let angle = start + sweep * u;
                add(
                    *center,
                    add(
                        scale(ax, radius * angle.cos()),
                        scale(ay, radius * angle.sin()),
                    ),
                )
            }
            Self::Ellipse {
                center,
                normal,
                major_axis,
                ratio,
                start,
                sweep,
            } => {
                let angle = start + sweep * u;
                let minor = ellipse_minor(*normal, *major_axis, *ratio);
                add(
                    *center,
                    add(scale(*major_axis, angle.cos()), scale(minor, angle.sin())),
                )
            }
            Self::Spline(spline) => spline.point_at(u),
        }
    }

    /// The parameter of `p` on the target, without clamping or range filtering.
    ///
    /// For a LINE this is the projection onto the segment (any real value); for
    /// an arc it is measured in units of the arc's own sweep, so `u == 1` is the
    /// far end and a point one full turn further away is `u ± TAU/|sweep|`. A
    /// point off the arc's plane is `None` (it cannot lie on the curve).
    ///
    /// This is the **boundary-hit** parameter, where the point really is on the
    /// curve (an off-plane or off-radius hit must not become a cut). The pick uses
    /// [`Self::project_param`] instead, which projects a near miss onto the curve.
    /// A SPLINE is inverted exactly, within the target's own sampled-cut bound; a
    /// hit farther away than that is `None`.
    pub(crate) fn param_of(&self, p: Point3, tol: f64) -> Option<f64> {
        match self {
            Self::Line { start, end } => {
                let d = sub(*end, *start);
                let len2 = dot(d, d);
                if !len2.is_finite() || len2 <= 0.0 {
                    return None;
                }
                Some(dot(sub(p, *start), d) / len2)
            }
            Self::Arc {
                center,
                normal,
                radius,
                start,
                sweep,
            } => {
                if radius.abs() <= tol || sweep.abs() <= 1e-12 {
                    return None;
                }
                let (ax, ay, n) = cad_geometry::arbitrary_axis(*normal);
                let v = sub(p, *center);
                if dot(v, n).abs() > tol {
                    return None;
                }
                let angle = dot(v, ay).atan2(dot(v, ax));
                let raw = if *sweep >= 0.0 {
                    norm_tau(angle - start)
                } else {
                    -norm_tau(start - angle)
                };
                Some(raw / sweep)
            }
            Self::Ellipse {
                center,
                normal,
                major_axis,
                ratio,
                start,
                sweep,
            } => {
                if sweep.abs() <= 1e-12 {
                    return None;
                }
                let normal = normalize(*normal);
                let v = sub(p, *center);
                if dot(v, normal).abs() > tol {
                    return None;
                }
                let (major_len, minor_unit, minor_len) =
                    ellipse_frame(normal, *major_axis, *ratio)?;
                let major_unit = scale(*major_axis, 1.0 / major_len);
                let angle = (dot(v, minor_unit) / minor_len).atan2(dot(v, major_unit) / major_len);
                let raw = if *sweep >= 0.0 {
                    norm_tau(angle - start)
                } else {
                    -norm_tau(start - angle)
                };
                Some(raw / sweep)
            }
            Self::Spline(spline) => spline.param_of(p, tol),
        }
    }
}
