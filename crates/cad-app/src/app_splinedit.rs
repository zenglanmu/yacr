//! `SPLINEDIT <option>`: bounded, real NURBS edits of the single selected
//! model-space `SPLINE` (Work-only).
//!
//! This replaces the Wave 4 `splinedit.unsupported: this build has no NURBS edit
//! surface` refusal for the **typed** command line. AutoCAD's interactive
//! option prompt is not implemented, so a bare `SPLINEDIT` (payload `None`)
//! answers the stable `splinedit.argument` refusal and never fakes a prompt.
//!
//! ## Implemented options
//!
//! | option | effect | curve |
//! | --- | --- | --- |
//! | `MOVE <index> <x> <y> [<z>]` | one control point moves to the typed point | shape changes |
//! | `ADD <index>` | one control point is inserted by exact Boehm knot insertion at the midpoint of the knot span that puts the new point at polygon index `<index>` | **exact**: the curve is unchanged |
//! | `ADD <index> <x> <y> [<z>]` | the same insertion, then the inserted control point is placed at the typed coordinates | shape changes by that one control point |
//! | `DELETE <index>` | control point `<index>` and its paired knot `index + degree + 1` are removed | shape changes; requires an open spline and at least `degree + 1` points left |
//! | `CLOSE` | the last control point is moved onto the first and `closed` is set | one open spline becomes a closed loop (C0 seam) |
//! | `OPEN` | a closed spline is opened: a clamped spline with coincident end control points drops its last (repeated-start) control point and the last knot; a flag-only closure clears the flag | shape of the kept spans is unchanged |
//! | `REVERSE` | control points, weights and the knot vector are reversed (`k' = k_min + k_max − k`); the same curve is traced in the opposite direction | **exact**: same point set |
//! | `WEIGHT <index> <w>` | one control-point weight is set (`w` finite and `> 0`) | rational shape change; an all-ones shorthand becomes explicit |
//! | `ELEVATE [<new_degree>]` | exact NURBS degree elevation of a clamped spline: the target degree is the argument, or the current degree plus one when bare (2..=8) | **exact**: the same curve at the higher degree |
//!
//! `ELEVATE` is implemented by [`elevate`] (Bézier decomposition, exact Bézier
//! elevation in homogeneous coordinates, then exact inverse knot insertion back
//! to the minimal knot multiplicities: internal multiplicity `m` becomes
//! `m + t`, the clamped end multiplicities become `degree + t + 1`, and the
//! control-point count is `n + t·(distinct_knots − 1)`). The target degree is a
//! typed **degree**, not the official "new order" prompt's order
//! (`order = degree + 1`); a bare `ELEVATE` raises the degree by one, which is
//! the official default of "new order = current order + 1". The build bounds
//! are degree ≤ 8 (`splinedit.max_degree`) and at most 1024 elevated control
//! points (`splinedit.point_budget`); a non-increasing target is
//! `splinedit.degree`, and an unclamped source is `splinedit.not_clamped`.
//! `FIT` (fit-data edits) is still admitted to the typed parser and refused by
//! name (`splinedit.unsupported: ...`) without writing; nothing half-wired is
//! silently accepted.
//!
//! ## Definition rules
//!
//! The stored `Spline` uses two sanctioned shorthands: `knots: []` is the
//! clamped-uniform vector (`cad_geometry::clamped_uniform_knots(n, degree)`) and
//! `weights: []` is one per control point. Every option materialises them for
//! its computation; options that do not need to change a vector (`MOVE`, `CLOSE`,
//! `REVERSE`, `WEIGHT` on an explicit vector) copy the stored shorthand through
//! unchanged. `ADD`, `DELETE`, `OPEN` (trim), `ELEVATE` and a weight change
//! from the shorthand write explicit vectors — each is the same geometry the
//! shorthand names, never a repair of a malformed non-empty vector. `ELEVATE`
//! always writes explicit knots (they change) and keeps the empty all-ones
//! weight shorthand when the source carried it. A stored definition
//! that is malformed (wrong knot/weight count, non-monotone knots, non-finite
//! point, non-positive weight) is refused by `splinedit.invalid_definition`
//! before any transaction.
//!
//! ## Selection, space and transaction
//!
//! The input is the current selection: exactly one `SelectionRef` in this
//! document, directly addressable (no block instance, no sub-element) and in
//! model space — the same model-space rule `PEDIT` applies to its SPLINE
//! options. A paper-space, block-member or sub-element reference is refused by
//! name (`splinedit.selection_space` / `splinedit.not_addressable`), as are
//! zero/multiple selections (`splinedit.selection`) and a non-SPLINE entity
//! (`splinedit.not_spline`). Every successful edit updates the same row in one
//! drawing transaction / one undo step, keeping the entity id, layer, space,
//! draw order and type key (`AcDbSpline`); undo/redo are symmetric through the
//! stored row patch. A refusal or a no-op writes nothing, bumps no revision and
//! records no history entry.

use std::sync::Arc;

use cad_domain::{CadError, CadResult, ObjectId, Point3, SemanticGeometry, SpaceId};
use cad_history::{drawing_patch, DrawingUndoRecord};

use super::*;

mod elevate;

/// Endpoint-coincidence tolerance for the closed-spline rules, matching the
/// closed-spline inference tolerance the JOIN/LENGTHEN paths use
/// (`TolerancePolicy::default()` → `computation_world 1e-9` / `topology_world
/// 1e-6` → `join_tolerance() == 1e-6`).
const SPLINE_CLOSE_TOLERANCE: f64 = 1e-6;

/// A `splinedit.<code>: <detail>` refusal (ASCII, machine-stable prefix).
fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("splinedit.{code}: {detail}"))
}

/// The named capability-gap refusal (nothing is written).
fn unsupported(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::Unsupported(format!("splinedit.{code}: {detail}"))
}

/// The named refusal for a recognised but unimplemented official option.
fn unsupported_option(option: &str) -> CadError {
    let detail = match option {
        "FIT" => {
            "FIT DATA edits (fit-point add/close/delete/join/move/open/purge/tangency/tolerance) \
                  are not implemented"
        }
        _ => "this option is not implemented",
    };
    CadError::Unsupported(format!(
        "splinedit.unsupported: {detail}; the spline was not modified"
    ))
}

/// The named no-op outcome: no transaction, no revision bump, no undo entry.
fn unchanged_outcome(code: &str, message: String) -> CommandOutcome {
    CommandOutcome {
        objects: Vec::new(),
        changes: None,
        diagnostics: vec![Diagnostic {
            object: None,
            code: code.into(),
            message,
        }],
        measurement: None,
        point_report: None,
    }
}

/// The one planned result of a typed option.
enum Plan {
    Noop {
        code: &'static str,
        message: String,
    },
    Write {
        geometry: SemanticGeometry,
        label: &'static str,
    },
}

fn finite_point(point: Point3) -> bool {
    point.x.is_finite() && point.y.is_finite() && point.z.is_finite()
}

/// The exact closed-spline endpoint rule used when deciding whether a control
/// frame is already closed (the same inference as
/// `cad_domain::is_closed_spline`, at [`SPLINE_CLOSE_TOLERANCE`]).
fn endpoints_coincide(control_points: &[Point3], tolerance: f64) -> bool {
    let (Some(first), Some(last)) = (control_points.first(), control_points.last()) else {
        return false;
    };
    control_points.len() >= 2
        && (first.x - last.x).abs() <= tolerance
        && (first.y - last.y).abs() <= tolerance
        && (first.z - last.z).abs() <= tolerance
}

/// `cad_geometry::clamped_uniform_knots` with the same two sanctioned
/// shorthands expanded, plus the full structural check of a stored definition.
fn materialize(
    degree: u32,
    knots: &[f64],
    control_points: &[Point3],
    weights: &[f64],
) -> CadResult<(Vec<f64>, Vec<f64>)> {
    let p = degree as usize;
    let n = control_points.len();
    if degree < 1 {
        return Err(invalid(
            "invalid_definition",
            format!("the stored spline has degree {degree}; a NURBS curve needs degree >= 1"),
        ));
    }
    if n < p + 1 {
        return Err(invalid(
            "invalid_definition",
            format!(
                "the stored degree-{degree} spline has {n} control points; it needs at least {}",
                p + 1
            ),
        ));
    }
    if !control_points.iter().all(|point| finite_point(*point)) {
        return Err(invalid(
            "invalid_definition",
            "the stored spline has a non-finite control point",
        ));
    }
    let knots = if knots.is_empty() {
        cad_geometry::clamped_uniform_knots(n, p)
    } else {
        if knots.len() != n + p + 1 {
            return Err(invalid(
                "invalid_definition",
                format!(
                    "the stored degree-{degree} spline with {n} control points needs {} knots, \
                     but stores {}",
                    n + p + 1,
                    knots.len()
                ),
            ));
        }
        if !knots.iter().all(|knot| knot.is_finite()) {
            return Err(invalid(
                "invalid_definition",
                "the stored spline has a non-finite knot",
            ));
        }
        if knots.windows(2).any(|pair| pair[1] < pair[0]) {
            return Err(invalid(
                "invalid_definition",
                "the stored spline knots are not non-decreasing",
            ));
        }
        knots.to_vec()
    };
    let weights = if weights.is_empty() {
        vec![1.0; n]
    } else {
        if weights.len() != n {
            return Err(invalid(
                "invalid_definition",
                format!(
                    "the stored spline with {n} control points needs {n} weights, but stores {}",
                    weights.len()
                ),
            ));
        }
        if !weights.iter().all(|w| w.is_finite() && *w > 0.0) {
            return Err(invalid(
                "invalid_definition",
                "the stored spline has a non-positive or non-finite weight",
            ));
        }
        weights.to_vec()
    };
    Ok((knots, weights))
}

/// Whether the (materialised) knot vector is clamped at both ends: the first
/// `degree + 1` and the last `degree + 1` knots each share one value.
fn is_clamped(knots: &[f64], p: usize, n: usize) -> bool {
    let start = knots[p];
    let end = knots[n];
    let same = |a: f64, b: f64| a == b;
    knots[..=p].iter().all(|knot| same(*knot, start))
        && knots[n..].iter().all(|knot| same(*knot, end))
}

/// One exact Boehm knot insertion of `t` (strictly inside the knot span
/// `span`) into the stored frame: the control points are interpolated in
/// homogeneous coordinates `(w·x, w·y, w·z, w)` so a rational curve is kept
/// exactly, and the knot is inserted directly after `span`.
///
/// Returns the new knot vector, control points and weights (all `n + 1` long).
fn insert_knot_once(
    knots: &[f64],
    control_points: &[Point3],
    weights: &[f64],
    p: usize,
    span: usize,
    t: f64,
) -> (Vec<f64>, Vec<Point3>, Vec<f64>) {
    let n = control_points.len();
    let lower = span as isize - p as isize;
    let upper = span as isize;
    let mut new_points = Vec::with_capacity(n + 1);
    let mut new_weights = Vec::with_capacity(n + 1);
    for index in 0..=n {
        let position = index as isize;
        if position <= lower {
            new_points.push(control_points[index]);
            new_weights.push(weights[index]);
        } else if position > upper {
            new_points.push(control_points[index - 1]);
            new_weights.push(weights[index - 1]);
        } else {
            let denominator = knots[index + p] - knots[index];
            let alpha = if denominator != 0.0 {
                (t - knots[index]) / denominator
            } else {
                0.0
            };
            let w_next = weights[index];
            let w_prev = weights[index - 1];
            let w = alpha * w_next + (1.0 - alpha) * w_prev;
            let x = (alpha * control_points[index].x * w_next
                + (1.0 - alpha) * control_points[index - 1].x * w_prev)
                / w;
            let y = (alpha * control_points[index].y * w_next
                + (1.0 - alpha) * control_points[index - 1].y * w_prev)
                / w;
            let z = (alpha * control_points[index].z * w_next
                + (1.0 - alpha) * control_points[index - 1].z * w_prev)
                / w;
            new_points.push(Point3 { x, y, z });
            new_weights.push(w);
        }
    }
    let mut new_knots = Vec::with_capacity(knots.len() + 1);
    new_knots.extend_from_slice(&knots[..=span]);
    new_knots.push(t);
    new_knots.extend_from_slice(&knots[span + 1..]);
    (new_knots, new_points, new_weights)
}

/// Apply one typed option to a stored spline, before any transaction exists.
///
/// `stored_knots` / `stored_weights` are the vectors exactly as stored (empty
/// shorthands included) so options that do not change them keep them verbatim.
fn plan_option(
    request: &SplineEditCommand,
    degree: u32,
    stored_knots: &[f64],
    control_points: &[Point3],
    stored_weights: &[f64],
    closed: bool,
) -> CadResult<Plan> {
    if let SplineEditCommand::Unsupported { option } = request {
        return Err(unsupported_option(option));
    }

    // Every option first validates the stored definition the same way the
    // database's write validator will (so an unindexable source is refused
    // before any planning, never halfway through).
    let (knots, weights) = materialize(degree, stored_knots, control_points, stored_weights)?;
    let p = degree as usize;
    let n = control_points.len();
    let knots_shorthand = stored_knots.is_empty();
    let weights_shorthand = stored_weights.is_empty();
    let closed_by_geometry = endpoints_coincide(control_points, SPLINE_CLOSE_TOLERANCE);
    let effectively_closed = closed || closed_by_geometry;

    let write = |geometry: SemanticGeometry, label: &'static str| -> CadResult<Plan> {
        Ok(Plan::Write { geometry, label })
    };

    match request {
        SplineEditCommand::Unsupported { .. } => unreachable!("handled above"),
        SplineEditCommand::Move { index, point } => {
            if *index >= n {
                return Err(invalid(
                    "index",
                    format!(
                        "MOVE needs a control point index in 0..={}, got {index}",
                        n - 1
                    ),
                ));
            }
            if !finite_point(*point) {
                return Err(invalid("point", "the MOVE point must be finite"));
            }
            if closed_by_geometry && (*index == 0 || *index == n - 1) {
                return Err(invalid(
                    "closed_endpoint",
                    format!(
                        "control point {index} is one of the two coincident end points of a \
                         closed spline; moving it alone would open the loop (run OPEN first)"
                    ),
                ));
            }
            let mut new_points = control_points.to_vec();
            new_points[*index] = *point;
            if new_points.as_slice() == control_points {
                return Ok(Plan::Noop {
                    code: "splinedit.unchanged",
                    message: format!(
                        "SPLINEDIT MOVE: control point {index} is already at that point; nothing \
                         was written"
                    ),
                });
            }
            write(
                SemanticGeometry::Spline {
                    degree,
                    knots: stored_knots.to_vec(),
                    control_points: new_points,
                    weights: stored_weights.to_vec(),
                    closed,
                },
                "MOVE",
            )
        }
        SplineEditCommand::Add { index, point } => {
            if *index == 0 || *index >= n {
                return Err(invalid(
                    "index",
                    format!(
                        "ADD needs a new control point position in 1..={}, got {index}",
                        n.saturating_sub(1)
                    ),
                ));
            }
            if let Some(point) = point {
                if !finite_point(*point) {
                    return Err(invalid("point", "the ADD point must be finite"));
                }
            }
            // The new control point's polygon position `j` is produced by the
            // knot insertion whose span `k` satisfies `j = k - p + 1`, i.e.
            // `k = j + p - 1`. Only a non-degenerate span can take a new knot.
            let span = *index + p - 1;
            if span + 1 >= knots.len() || knots[span] >= knots[span + 1] {
                return Err(invalid(
                    "span_degenerate",
                    format!(
                        "ADD at control point position {index} falls on a zero-length knot span \
                         (knots[{span}] == knots[{}]); choose another index",
                        span + 1
                    ),
                ));
            }
            let t = 0.5 * (knots[span] + knots[span + 1]);
            let (new_knots, mut new_points, new_weights) =
                insert_knot_once(&knots, control_points, &weights, p, span, t);
            if let Some(point) = point {
                // The inserted control point is at polygon index `index`
                // (`span - p + 1`); placing it at the typed coordinates is the
                // documented shape-changing arm of ADD.
                new_points[*index] = *point;
            }
            write(
                SemanticGeometry::Spline {
                    degree,
                    knots: new_knots,
                    control_points: new_points,
                    weights: if weights_shorthand {
                        // All-ones stays all-ones under homogeneous insertion.
                        Vec::new()
                    } else {
                        new_weights
                    },
                    closed,
                },
                "ADD",
            )
        }
        SplineEditCommand::Delete { index } => {
            if *index >= n {
                return Err(invalid(
                    "index",
                    format!(
                        "DELETE needs a control point index in 0..={}, got {index}",
                        n - 1
                    ),
                ));
            }
            if effectively_closed {
                return Err(invalid(
                    "closed",
                    "DELETE needs an open spline; run OPEN first (deleting from a closed frame \
                     would silently break its closure)",
                ));
            }
            if n - 1 < p + 1 {
                return Err(invalid(
                    "too_few_control_points",
                    format!(
                        "DELETE would leave {} control points; degree {degree} needs at least {}",
                        n - 1,
                        p + 1
                    ),
                ));
            }
            // A basis function N_{i,p} is supported on [k_i, k_{i+p+1}]; the
            // paired knot that goes with control point i is k_{i+p+1}.
            let knot_index = *index + p + 1;
            let mut new_knots = knots.clone();
            new_knots.remove(knot_index);
            let mut new_points = control_points.to_vec();
            new_points.remove(*index);
            let new_weights = if weights_shorthand {
                Vec::new()
            } else {
                let mut new_weights = stored_weights.to_vec();
                new_weights.remove(*index);
                new_weights
            };
            let new_n = n - 1;
            if new_knots[p] >= new_knots[new_n] {
                return Err(invalid(
                    "degenerate",
                    format!(
                        "DELETE at index {index} would leave a zero-length parameter domain \
                         (knots[{p}] == knots[{new_n}])"
                    ),
                ));
            }
            write(
                SemanticGeometry::Spline {
                    degree,
                    knots: new_knots,
                    control_points: new_points,
                    weights: new_weights,
                    closed: false,
                },
                "DELETE",
            )
        }
        SplineEditCommand::Close => {
            if effectively_closed {
                return Err(invalid(
                    "already_closed",
                    "CLOSE needs an open spline; the spline is already closed (flag or coincident \
                     end points)",
                ));
            }
            if !is_clamped(&knots, p, n) || knots[p] >= knots[n] {
                return Err(invalid(
                    "not_clamped",
                    "CLOSE needs a clamped spline with a non-degenerate domain; a periodic or \
                     otherwise unclamped frame has no end control point to place on the first one",
                ));
            }
            let mut new_points = control_points.to_vec();
            new_points[n - 1] = new_points[0];
            write(
                SemanticGeometry::Spline {
                    degree,
                    knots: stored_knots.to_vec(),
                    control_points: new_points,
                    weights: stored_weights.to_vec(),
                    closed: true,
                },
                "CLOSE",
            )
        }
        SplineEditCommand::Open => {
            if !effectively_closed {
                return Err(invalid(
                    "not_closed",
                    "OPEN needs a closed spline (closed flag or coincident end control points)",
                ));
            }
            if !is_clamped(&knots, p, n) || knots[p] >= knots[n] {
                return Err(invalid(
                    "not_clamped",
                    "OPEN needs a clamped spline with a non-degenerate domain; a periodic or \
                     otherwise unclamped frame is not opened by this build",
                ));
            }
            if closed_by_geometry {
                // The closed frame repeats the start point as its last control
                // point. Dropping that point and the last knot trims the closing
                // span: the remaining curve is exactly the source on the
                // shortened parameter domain.
                if n - 1 < p + 1 {
                    return Err(invalid(
                        "too_few_control_points",
                        format!(
                            "OPEN would leave {} control points; degree {degree} needs at least \
                             {}",
                            n - 1,
                            p + 1
                        ),
                    ));
                }
                let new_n = n - 1;
                let mut new_knots = knots.clone();
                new_knots.pop();
                if new_knots[p] >= new_knots[new_n] {
                    return Err(invalid(
                        "degenerate",
                        "OPEN would leave a zero-length parameter domain",
                    ));
                }
                let new_points = control_points[..new_n].to_vec();
                let new_weights = if weights_shorthand {
                    Vec::new()
                } else {
                    stored_weights[..new_n].to_vec()
                };
                write(
                    SemanticGeometry::Spline {
                        degree,
                        knots: new_knots,
                        control_points: new_points,
                        weights: new_weights,
                        closed: false,
                    },
                    "OPEN",
                )
            } else {
                // The flag alone claims a loop while the end control points are
                // already distinct: clearing it opens the spline and the frame
                // stays exactly as stored.
                write(
                    SemanticGeometry::Spline {
                        degree,
                        knots: stored_knots.to_vec(),
                        control_points: control_points.to_vec(),
                        weights: stored_weights.to_vec(),
                        closed: false,
                    },
                    "OPEN",
                )
            }
        }
        SplineEditCommand::Reverse => {
            let new_points: Vec<Point3> = control_points.iter().rev().copied().collect();
            let new_weights: Vec<f64> = if weights_shorthand {
                Vec::new()
            } else {
                stored_weights.iter().rev().copied().collect()
            };
            let new_knots: Vec<f64> = if knots_shorthand {
                Vec::new()
            } else {
                // Reversal about the curve's parameter interval: the reversed
                // basis has knots k'_i = k_min + k_max - k_{m-1-i}, so the same
                // point set is traced in the opposite direction.
                let low = knots[0];
                let high = knots[knots.len() - 1];
                knots.iter().rev().map(|knot| low + high - *knot).collect()
            };
            if new_points.as_slice() == control_points
                && new_weights.as_slice() == stored_weights
                && new_knots.as_slice() == stored_knots
            {
                return Ok(Plan::Noop {
                    code: "splinedit.unchanged",
                    message: "SPLINEDIT REVERSE: the stored frame is already its own reverse; \
                              nothing was written"
                        .into(),
                });
            }
            write(
                SemanticGeometry::Spline {
                    degree,
                    knots: new_knots,
                    control_points: new_points,
                    weights: new_weights,
                    closed,
                },
                "REVERSE",
            )
        }
        SplineEditCommand::Weight { index, weight } => {
            if *index >= n {
                return Err(invalid(
                    "index",
                    format!(
                        "WEIGHT needs a control point index in 0..={}, got {index}",
                        n - 1
                    ),
                ));
            }
            if !weight.is_finite() || *weight <= 0.0 {
                return Err(invalid(
                    "weight",
                    format!("WEIGHT needs a finite positive weight, got {weight}"),
                ));
            }
            let current = weights[*index];
            if current == *weight {
                return Ok(Plan::Noop {
                    code: "splinedit.unchanged",
                    message: format!(
                        "SPLINEDIT WEIGHT: control point {index} already has weight {weight}; \
                         nothing was written"
                    ),
                });
            }
            let mut new_weights = weights.clone();
            new_weights[*index] = *weight;
            write(
                SemanticGeometry::Spline {
                    degree,
                    knots: stored_knots.to_vec(),
                    control_points: control_points.to_vec(),
                    weights: new_weights,
                    closed,
                },
                "WEIGHT",
            )
        }
        SplineEditCommand::Elevate { degree: target } => {
            let target = match target {
                Some(target) => *target,
                None => degree.checked_add(1).ok_or_else(|| {
                    invalid(
                        "max_degree",
                        format!(
                            "a stored spline of degree {degree} has no representable higher \
                             degree (the build supports degrees up to {})",
                            crate::SPLINE_ELEVATE_MAX_DEGREE
                        ),
                    )
                })?,
            };
            let elevated =
                elevate::elevate_degree(degree, target, &knots, control_points, &weights)?;
            write(
                SemanticGeometry::Spline {
                    degree: target,
                    knots: elevated.knots,
                    control_points: elevated.control_points,
                    // The all-ones shorthand stays the empty shorthand: an
                    // elevated polynomial spline is still polynomial.
                    weights: if weights_shorthand {
                        Vec::new()
                    } else {
                        elevated.weights
                    },
                    closed,
                },
                "ELEVATE",
            )
        }
    }
}

impl Application {
    /// `SPLINEDIT`: apply one typed option to the single selected model-space
    /// SPLINE (one transaction / one undo step for a real change).
    pub(crate) fn spline_edit_command(
        &mut self,
        session: &SessionState,
        command: &Command,
        ext: ExtendedCommandId,
    ) -> CadResult<CommandOutcome> {
        debug_assert_eq!(ext, ExtendedCommandId::SplineEdit);
        let request = match &command.payload {
            CommandPayload::SplineEdit(request) => request.clone(),
            CommandPayload::None => {
                return Err(invalid(
                    "argument",
                    "SPLINEDIT needs a typed option on the current single selected SPLINE: MOVE \
                     <index> <x> <y> [<z>] | ADD <index> [<x> <y> [<z>]] | DELETE <index> | \
                     CLOSE | OPEN | REVERSE | WEIGHT <index> <w> | ELEVATE [<new_degree>]. The \
                     interactive prompts are not available",
                ));
            }
            _ => {
                return Err(invalid(
                    "payload",
                    "SPLINEDIT takes a SplineEdit payload; the current selection is the input",
                ));
            }
        };

        // Only the unimplemented official options short-circuit before the
        // selection rules; every refusal below this point names its reason and
        // writes nothing.
        if let SplineEditCommand::Unsupported { option } = &request {
            return Err(unsupported_option(option));
        }

        let references = session.selection.refs().to_vec();
        if references.len() != 1 {
            return Err(invalid(
                "selection",
                format!(
                    "SPLINEDIT edits exactly one SPLINE, got {} selected (the interactive \
                     Select objects prompt is not implemented)",
                    references.len()
                ),
            ));
        }
        let reference = &references[0];
        if reference.document != command.document {
            return Err(invalid(
                "foreign_document",
                format!(
                    "the selected ref for entity {} belongs to another document",
                    reference.entity.0
                ),
            ));
        }
        if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
            return Err(unsupported(
                "not_addressable",
                format!(
                    "SPLINEDIT needs a directly addressable model-space SPLINE; entity {} is \
                     referenced through a block instance or a sub-element",
                    reference.entity.0
                ),
            ));
        }

        let document_id = command.document;
        let document = self
            .workspace
            .documents
            .get_mut(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        let mut candidate = document.drawing.as_ref().clone();
        let drawing = &mut candidate;
        let entity = drawing.entity(reference.entity).cloned().ok_or_else(|| {
            invalid(
                "missing",
                format!(
                    "entity {} does not exist in this drawing",
                    reference.entity.0
                ),
            )
        })?;
        if entity.space != SpaceId::Model {
            return Err(unsupported(
                "selection_space",
                format!(
                    "SPLINEDIT edits model-space SPLINE entities only; entity {} is in another \
                     space",
                    entity.id.0
                ),
            ));
        }
        let SemanticGeometry::Spline {
            degree,
            knots,
            control_points,
            weights,
            closed,
        } = entity.geometry.clone()
        else {
            return Err(unsupported(
                "not_spline",
                format!(
                    "SPLINEDIT needs a SPLINE selection; entity {} is a {}",
                    entity.id.0,
                    crate::app_drawing::class_name(&entity.geometry)
                ),
            ));
        };

        let plan = plan_option(&request, degree, &knots, &control_points, &weights, closed)?;
        let (new_geometry, label) = match plan {
            Plan::Noop { code, message } => return Ok(unchanged_outcome(code, message)),
            Plan::Write { geometry, label } => (geometry, label),
        };

        let entity_id = entity.id;
        let mut after = entity.clone();
        after.geometry = new_geometry;
        after.object.type_key = crate::app_drawing::class_name(&after.geometry).to_string();
        let transaction = crate::app_drawing::next_transaction_id();
        let change_set = {
            let mut staged = drawing.begin_drawing_transaction("splinedit", transaction)?;
            staged.update_entity(after)?;
            staged.commit()?
        };
        // Read the committed entity back so the undo patch's `after` is the
        // exact stored value, never a re-derivation.
        let stored = drawing.entity(entity_id).cloned().ok_or_else(|| {
            CadError::Invariant("SPLINEDIT: the spline vanished after commit".into())
        })?;
        let patches = vec![drawing_patch(entity_id, Some(entity), Some(stored))];
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: "splinedit".to_string(),
                patches,
                block_patches: Vec::new(),
                layer_patches: Vec::new(),
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches: Vec::new(),
                merge_key: None,
            },
        )?;

        Ok(CommandOutcome {
            objects: vec![ObjectId(entity_id.0)],
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: Some(ObjectId(entity_id.0)),
                code: "splinedit.applied".into(),
                // Locale-neutral technical diagnostic: English ASCII only.
                message: format!(
                    "SPLINEDIT {}: updated entity {} in one transaction",
                    label, entity_id.0
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
