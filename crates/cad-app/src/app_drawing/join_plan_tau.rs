#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) const TAU: f64 = std::f64::consts::TAU;
/// One inclusive span along the common line (world units from the reference
/// origin).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Span {
    pub(crate) start: f64,
    pub(crate) end: f64,
}
/// The merged geometry a JOIN will insert, resolved before any write.
pub(crate) enum Joined {
    Line {
        start: Point3,
        end: Point3,
    },
    Arc {
        center: Point3,
        normal: Point3,
        radius: f64,
        start: f64,
        sweep: f64,
    },
    Circle {
        center: Point3,
        normal: Point3,
        radius: f64,
    },
    Ellipse {
        center: Point3,
        normal: Point3,
        major_axis: Point3,
        ratio: f64,
        start: f64,
        sweep: f64,
    },
    Polyline {
        points: Vec<Point3>,
        bulges: Vec<f64>,
        closed: bool,
    },
    Spline(SplineCurve),
    /// A geometry a planner already assembled (the mixed NURBS weld).
    Raw(Box<SemanticGeometry>),
}
impl Joined {
    pub(crate) fn geometry(self) -> SemanticGeometry {
        match self {
            Joined::Line { start, end } => SemanticGeometry::Line { start, end },
            Joined::Arc {
                center,
                normal,
                radius,
                start,
                sweep,
            } => SemanticGeometry::Arc {
                center,
                normal,
                radius,
                start,
                sweep,
            },
            Joined::Circle {
                center,
                normal,
                radius,
            } => SemanticGeometry::Circle {
                center,
                normal,
                radius,
            },
            Joined::Ellipse {
                center,
                normal,
                major_axis,
                ratio,
                start,
                sweep,
            } => SemanticGeometry::Ellipse {
                center,
                normal,
                major_axis,
                ratio,
                start,
                sweep,
            },
            Joined::Polyline {
                points,
                bulges,
                closed,
            } => SemanticGeometry::Polyline {
                points,
                bulges,
                closed,
                width: 0.0,
            },
            Joined::Spline(curve) => curve.geometry(),
            Joined::Raw(geometry) => *geometry,
        }
    }
}
/// Resolve the one merged geometry from the sources, or refuse by name.
pub(crate) fn plan_join(sources: &[DbEntity], options: JoinOptions) -> CadResult<Joined> {
    for source in sources {
        refuse_unjointable(source)?;
    }
    match options.mode {
        JoinMode::Multiple => plan_multiple(sources, options.close),
        JoinMode::SourceObject => plan_source_object(sources, options.close),
    }
}
/// Objects AutoCAD never joins: CIRCLEs, closed curves and construction lines.
pub(crate) fn refuse_unjointable(source: &DbEntity) -> CadResult<()> {
    let tol = join_tolerance();
    match &source.object.type_key[..] {
        "AcDbXline" | "AcDbRay" => {
            return Err(unsupported(
                "join.construction_line",
                format!(
                    "entity {} is an infinite construction line; JOIN needs finite curves",
                    source.id.0
                ),
            ));
        }
        _ => {}
    }
    match &source.geometry {
        SemanticGeometry::Circle { .. } => Err(invalid(
            "join.closed_object",
            format!(
                "entity {} is a CIRCLE; a closed object cannot be joined",
                source.id.0
            ),
        )),
        SemanticGeometry::Polyline { closed: true, .. } => Err(invalid(
            "join.closed_object",
            format!(
                "entity {} is a closed POLYLINE; a closed object cannot be joined",
                source.id.0
            ),
        )),
        SemanticGeometry::Ellipse { sweep, .. } if sweep.abs() >= TAU - tol => Err(invalid(
            "join.closed_object",
            format!(
                "entity {} is a full ELLIPSE; a closed object cannot be joined",
                source.id.0
            ),
        )),
        SemanticGeometry::Spline {
            closed,
            control_points,
            ..
        } if is_closed_spline(*closed, control_points, tol) => Err(invalid(
            "join.closed_object",
            format!(
                "entity {} is a closed SPLINE (closed flag or coincident endpoints); a closed \
                 object cannot be joined",
                source.id.0
            ),
        )),
        _ => Ok(()),
    }
}
pub(crate) fn plan_source_object(sources: &[DbEntity], close: bool) -> CadResult<Joined> {
    match &sources[0].geometry {
        SemanticGeometry::Line { .. } => {
            ensure_all(sources, |geometry| {
                matches!(geometry, SemanticGeometry::Line { .. })
            })?;
            plan_lines(&line_list(sources))
        }
        SemanticGeometry::Arc { .. } => {
            ensure_all(sources, |geometry| {
                matches!(geometry, SemanticGeometry::Arc { .. })
            })?;
            plan_arcs(&arc_list(sources), close)
        }
        SemanticGeometry::Polyline { .. } => plan_polyline_sources(sources, close),
        SemanticGeometry::Ellipse { .. } => {
            ensure_all(sources, |geometry| {
                matches!(geometry, SemanticGeometry::Ellipse { .. })
            })?;
            plan_ellipses(&ellipse_list(sources), close)
        }
        SemanticGeometry::Spline { .. } => {
            // AutoCAD's SPLINE source accepts lines and arcs as well: a source
            // SPLINE plus any LINE/ARC (or elliptical arc) that touches it welds
            // into one exact rational SPLINE through `nurbs::plan_mixed_weld`.
            // A pure SPLINE selection keeps the exact C0 concatenation.
            let all_spline = sources
                .iter()
                .all(|source| matches!(source.geometry, SemanticGeometry::Spline { .. }));
            // An open pure-SPLINE selection keeps the exact C0 concatenation.
            // `Close` needs the NURBS weld below: only it can set the stored
            // closed flag (and it still refuses a gap by name).
            if all_spline && !close {
                return plan_splines(sources);
            }
            let weldable = sources.iter().all(|source| {
                matches!(
                    source.geometry,
                    SemanticGeometry::Spline { .. }
                        | SemanticGeometry::Line { .. }
                        | SemanticGeometry::Arc { .. }
                        | SemanticGeometry::Ellipse { .. }
                )
            });
            if !weldable {
                return Err(invalid(
                    "join.mixed_kinds",
                    "a SPLINE source joins LINEs, ARCs, elliptical arcs and SPLINEs; a POLYLINE \
                     pick is not part of that set (convert it or use JOIN MULTIPLE)",
                ));
            }
            super::super::nurbs::plan_mixed_weld(sources, close)
        }
        other => Err(unsupported(
            "join.unsupported",
            format!("{} cannot be joined", class_name(other)),
        )),
    }
}
pub(crate) fn ensure_all(
    sources: &[DbEntity],
    accepts: impl Fn(&SemanticGeometry) -> bool,
) -> CadResult<()> {
    if sources.iter().all(|source| accepts(&source.geometry)) {
        Ok(())
    } else {
        Err(invalid(
            "join.mixed_kinds",
            "the first pick's kind is the join source; the other picks must be the same kind \
             (use JOIN MULTIPLE for a mixed selection)",
        ))
    }
}
pub(crate) fn line_list(sources: &[DbEntity]) -> Vec<(Point3, Point3)> {
    sources
        .iter()
        .filter_map(|source| match &source.geometry {
            SemanticGeometry::Line { start, end } => Some((*start, *end)),
            _ => None,
        })
        .collect()
}
pub(crate) type ArcEntry = (Point3, Point3, f64, f64, f64);
pub(crate) fn arc_list(sources: &[DbEntity]) -> Vec<ArcEntry> {
    sources
        .iter()
        .filter_map(|source| match &source.geometry {
            SemanticGeometry::Arc {
                center,
                normal,
                radius,
                start,
                sweep,
            } => Some((*center, *normal, *radius, *start, *sweep)),
            _ => None,
        })
        .collect()
}
pub(crate) type EllipseEntry = (Point3, Point3, Point3, f64, f64, f64);
pub(crate) fn ellipse_list(sources: &[DbEntity]) -> Vec<EllipseEntry> {
    sources
        .iter()
        .filter_map(|source| match &source.geometry {
            SemanticGeometry::Ellipse {
                center,
                normal,
                major_axis,
                ratio,
                start,
                sweep,
            } => Some((*center, *normal, *major_axis, *ratio, *start, *sweep)),
            _ => None,
        })
        .collect()
}
pub(crate) fn plan_multiple(sources: &[DbEntity], close: bool) -> CadResult<Joined> {
    let has_spline = sources
        .iter()
        .any(|source| matches!(source.geometry, SemanticGeometry::Spline { .. }));
    let has_ellipse = sources
        .iter()
        .any(|source| matches!(source.geometry, SemanticGeometry::Ellipse { .. }));
    let all_lines = sources
        .iter()
        .all(|source| matches!(source.geometry, SemanticGeometry::Line { .. }));
    let all_arcs = sources
        .iter()
        .all(|source| matches!(source.geometry, SemanticGeometry::Arc { .. }));
    let all_ellipses = sources
        .iter()
        .all(|source| matches!(source.geometry, SemanticGeometry::Ellipse { .. }));
    let all_splines = sources
        .iter()
        .all(|source| matches!(source.geometry, SemanticGeometry::Spline { .. }));
    let all_polyline_family = sources.iter().all(|source| {
        matches!(
            source.geometry,
            SemanticGeometry::Line { .. }
                | SemanticGeometry::Arc { .. }
                | SemanticGeometry::Polyline { .. }
        )
    });

    if all_lines && collinear(&line_list(sources)) {
        return plan_lines(&line_list(sources));
    }
    if all_arcs && arcs_share_circle(&arc_list(sources)) {
        return plan_arcs(&arc_list(sources), close);
    }
    if all_ellipses {
        return plan_ellipses(&ellipse_list(sources), close);
    }
    if all_splines && !close {
        return plan_splines(sources);
    }
    if has_spline || has_ellipse {
        return super::super::nurbs::plan_mixed_weld(sources, close);
    }
    if all_polyline_family {
        return plan_polyline_sources(sources, close);
    }
    let kinds: Vec<&str> = sources
        .iter()
        .map(|source| class_name(&source.geometry))
        .collect();
    Err(unsupported(
        "join.unsupported",
        format!("JOIN MULTIPLE cannot weld {}", kinds.join(", ")),
    ))
}
pub(crate) fn collinear(lines: &[(Point3, Point3)]) -> bool {
    let Ok(reference) = longest_line(lines) else {
        return false;
    };
    let direction = sub(reference.1, reference.0);
    let reference_length = length(direction);
    if reference_length <= join_tolerance() {
        return false;
    }
    let unit = scale(direction, 1.0 / reference_length);
    let tol = join_tolerance();
    lines.iter().all(|(start, end)| {
        let chord = sub(*end, *start);
        let chord_length = length(chord);
        if chord_length <= tol {
            return false;
        }
        let along = scale(chord, 1.0 / chord_length);
        let across = sub(along, scale(unit, dot(along, unit)));
        if length(across) > (tol / chord_length).max(1e-12) {
            return false;
        }
        [start, end].iter().all(|point| {
            let offset = sub(**point, reference.0);
            let along = dot(offset, unit);
            length(sub(offset, scale(unit, along))) <= tol
        })
    })
}
pub(crate) fn longest_line(lines: &[(Point3, Point3)]) -> CadResult<(Point3, Point3)> {
    lines
        .iter()
        .max_by(|a, b| {
            length(sub(a.1, a.0))
                .partial_cmp(&length(sub(b.1, b.0)))
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .copied()
        .ok_or_else(|| invalid("join.needs_two", "no LINE to merge"))
}
pub(crate) fn arcs_share_circle(arcs: &[ArcEntry]) -> bool {
    let tol = join_tolerance();
    let Some((center, normal, radius, _, _)) = arcs.first().copied() else {
        return false;
    };
    arcs.iter()
        .all(|(other_center, other_normal, other_radius, _, _)| {
            distance(center, *other_center) <= tol
                && dot(normal, *other_normal) > 0.0
                && (other_radius.abs() - radius.abs()).abs() <= tol
        })
}
