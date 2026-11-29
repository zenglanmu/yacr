#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn plan_join(
    drawing: &DrawingDatabase,
    command: &Command,
    base: &DbEntity,
    refs: &[SelectionRef],
) -> CadResult<Plan> {
    let SemanticGeometry::Polyline { closed, width, .. } = &base.geometry else {
        return Err(unsupported(
            "not_polyline",
            "PEDIT JOIN needs the base selection to be a POLYLINE",
        ));
    };
    if *closed {
        return Err(invalid(
            "join.closed",
            "PEDIT JOIN needs an open base polyline; a closed polyline has no free end",
        ));
    }
    let (chain, deleted, tessellated) = join_pieces(drawing, command, base, refs)?;
    let mut label = format!("JOIN ({} objects welded)", deleted.len());
    if tessellated > 0 {
        label.push_str(&format!(
            ", {tessellated} SPLINE pick(s) tessellated to polyline segments"
        ));
    }
    Ok(Plan::Write {
        geometry: Box::new(SemanticGeometry::Polyline {
            points: chain.points,
            bulges: chain.bulges,
            closed: false,
            width: *width,
        }),
        label,
        deleted,
    })
}
pub(crate) fn plan_fit(geometry: SemanticGeometry) -> CadResult<Plan> {
    let SemanticGeometry::Polyline {
        points,
        closed,
        bulges,
        width,
    } = geometry
    else {
        return Err(unsupported("not_polyline", "FIT needs a POLYLINE"));
    };
    let fitted = if closed {
        fit_bulges_closed(&points)?
    } else {
        fit_bulges(&points)?
    };
    // A fit whose bulges are all zero is the already-straight frame.
    if fitted.iter().all(|bulge| bulge.abs() <= 1e-12)
        && bulges.iter().all(|bulge| bulge.abs() <= 1e-12)
    {
        return Ok(Plan::Noop {
            code: "pedit.already_fit",
            message: "PEDIT FIT: the polyline is already a straight frame; nothing was written"
                .into(),
        });
    }
    Ok(Plan::Write {
        geometry: Box::new(SemanticGeometry::Polyline {
            points,
            bulges: fitted,
            closed,
            width,
        }),
        label: if closed {
            "FIT (closed tangent-continuous arc ring)".into()
        } else {
            "FIT (tangent-continuous arc chain)".into()
        },
        deleted: Vec::new(),
    })
}
pub(crate) fn plan_spline(geometry: SemanticGeometry, precision: u8) -> CadResult<Plan> {
    if precision > 99 {
        return Err(invalid(
            "spline_precision",
            format!("PEDIT SPLINE precision must be 0..=99, got {precision}"),
        ));
    }
    let SemanticGeometry::Polyline { points, closed, .. } = geometry else {
        return Err(unsupported("not_polyline", "SPLINE needs a POLYLINE"));
    };
    let minimum = if closed { 3 } else { 2 };
    if points.len() < minimum {
        return Err(invalid(
            "too_few_vertices",
            format!(
                "PEDIT SPLINE needs at least {minimum} vertices on a{} polyline, got {}",
                if closed { " closed" } else { "n open" },
                points.len()
            ),
        ));
    }
    // The degree is fixed by the ring's own vertex count; the closed frame then
    // repeats the first vertex so the control polygon closes on itself.
    let degree = 3.min(points.len() - 1) as u32;
    let mut control_points = points;
    if closed {
        let first = control_points[0];
        control_points.push(first);
    }
    let n = control_points.len();
    Ok(Plan::Write {
        geometry: Box::new(SemanticGeometry::Spline {
            degree,
            knots: clamped_uniform_knots(n, degree as usize),
            control_points,
            weights: vec![1.0; n],
            // A closed POLYLINE becomes a closed SPLINE: the frame already
            // repeats the first vertex, and the flag states the same fact.
            closed,
        }),
        label: if closed {
            format!("SPLINE (closed control frame, precision {precision})")
        } else {
            format!("SPLINE (control frame, precision {precision})")
        },
        deleted: Vec::new(),
    })
}
pub(crate) fn plan_decurve(geometry: SemanticGeometry) -> CadResult<Plan> {
    match geometry {
        SemanticGeometry::Polyline {
            points,
            mut bulges,
            closed,
            ..
        } => {
            if bulges.iter().all(|bulge| bulge.abs() <= 1e-12) {
                return Ok(Plan::Noop {
                    code: "pedit.already_decurved",
                    message: "PEDIT DECURVE: the polyline has no fit/spline data; nothing was \
                              written"
                        .into(),
                });
            }
            bulges.fill(0.0);
            Ok(Plan::Write {
                geometry: Box::new(SemanticGeometry::Polyline {
                    points,
                    bulges,
                    closed,
                    width: 0.0,
                }),
                label: "DECURVE (bulges cleared, frame restored)".into(),
                deleted: Vec::new(),
            })
        }
        SemanticGeometry::Spline {
            degree,
            knots,
            control_points,
            weights,
            ..
        } => {
            let Some((points, bulges, closed)) =
                pedit_spline_restore(&degree, &knots, &control_points, &weights)
            else {
                return Err(unsupported(
                    "decurve_spline",
                    "PEDIT DECURVE only restores a SPLINE written by `PEDIT SPLINE` (clamped \
                     uniform degree min(3, n-1), unit weights, closed frames repeated at the \
                     start vertex); this spline is not that form",
                ));
            };
            Ok(Plan::Write {
                geometry: Box::new(SemanticGeometry::Polyline {
                    points,
                    bulges,
                    closed,
                    width: 0.0,
                }),
                label: "DECURVE (SPLINE control frame restored)".into(),
                deleted: Vec::new(),
            })
        }
        other => Err(unsupported(
            "not_polyline",
            format!(
                "DECURVE needs a POLYLINE or a PEDIT SPLINE, got {}",
                class_name(&other)
            ),
        )),
    }
}
