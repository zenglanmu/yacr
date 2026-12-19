//! `MEASURE`: place POINT marks at a fixed **arc-length interval** on one curve.
//!
//! This is the drawing command, not the measurement tool. The distance/angle/area
//! inquiry keeps its own official selector (`DIST`, and `MEASUREGEOM DISTANCE`);
//! the canonical `MEASURE` name belongs to this command because that is what the
//! reference product's `MEASURE` does: it **marks** an object at measured
//! intervals instead of reporting a number.
//!
//! ## Input
//!
//! The current selection is the whole input — exactly DIVIDE's zero-point shape
//! ([`crate::app_drawing::divide`]): no object is picked inside the command. The
//! segment length is the typed `MEASURE <distance>` argument, carried in
//! [`crate::CommandPayload::MeasurePoints`]; a bare `MEASURE` is refused by name
//! (`measure.needs_interval`) because this build has no in-command length prompt.
//!
//! ## Mark placement (interval, never equal divisions)
//!
//! | target | marks |
//! | --- | --- |
//! | `LINE`, `ARC` (open), open `LWPOLYLINE`, `SPLINE`, elliptical arc | at `k · interval`, `k = 1, 2, …` while the distance is **inside** the curve |
//! | `CIRCLE`, a full-turn `ARC`, a full `ELLIPSE`, a closed `LWPOLYLINE` (periodic) | the same walk plus the start mark (`k = 0`) |
//!
//! The walk stops **before** the far end: a mark is never placed on the open
//! curve's endpoint, and no mark is placed past the end, so the last gap is
//! `interval` or less and the remainder is simply unmarked — exactly the rule
//! DIVIDE uses for its `k/N` parameters (`0 < k/N < 1` on an open curve, the
//! seam included on a periodic one). Nothing is rounded to "fit": a curve that is
//! not an exact multiple of the interval keeps its honest remainder.
//!
//! Arc length is the authority, never a raw curve parameter: LINE/ARC/CIRCLE use
//! the shared [`TargetCurve`] model (arc-length proportional by construction),
//! SPLINE and ELLIPSE invert a chord-length table ([`ArcLengthTable`]), and a
//! LWPOLYLINE is walked by its exact per-segment table (straight chords and
//! circular bulges), the same walkers DIVIDE and ARRAYPATH use.
//!
//! Every mark is a new `POINT` on the **active layer** in **model space**, in one
//! transaction / one undo step, through the shared create funnel; the source
//! curve is **retained**.
//!
//! ## Refusals (all before any write)
//!
//! | code | meaning |
//! | --- | --- |
//! | `measure.needs_interval` | the command carried no payload (bare `MEASURE`) |
//! | `measure.invalid_payload` | a payload shape this command does not take |
//! | `measure.invalid_interval` | the interval is not a finite number `> 0` |
//! | `measure.needs_one` | `refs` does not hold exactly one selected entity |
//! | `measure.not_addressable` | block-instance member, sub-element, or non-model-space target |
//! | `measure.target_missing` | the ref does not resolve (or belongs to another document) |
//! | `measure.degenerate` | non-finite/degenerate geometry, fewer than two vertices, non-positive total length |
//! | `measure.no_marks` | the interval is not shorter than the curve, so no mark fits |
//! | `measure.too_many` | the interval would need more than [`MAX_MEASURE_MARKS`] marks |
//!
//! Every other geometry kind is the explicit [`CadError::Unsupported`]. Work-only
//! through [`crate::CommandId::MeasurePoints`].
//!
//! ## Boundary: no block option
//!
//! This build has no current-block selection to place, so `MEASURE B …` / `MEASURE
//! BLOCK …` never reaches this command: it falls outside the session's argument
//! grammar (`commands::measure_grammar`) and is refused there, before IPC, with a
//! sentence that names DIVIDE's block option as the supported block path. No
//! INSERT is ever fabricated here.

#![allow(unused_imports, unused_macros)]
use super::arc_length::ArcLengthTable;
use super::polyline_curve::PolylineCurve;
use super::trim_curves::{cut_tolerance, TargetCurve};
use super::*;

/// The most marks one `MEASURE` run may place.
///
/// The interval is a free length, so a tiny value on a long curve could ask for
/// an unbounded number of entities. This is the honest budget: past it the
/// command refuses by name (`measure.too_many`) instead of writing a drawing the
/// user cannot inspect or undo in reasonable time. DIVIDE's own cap is the
/// `2..=1024` segment range; this one is a mark count because an interval has no
/// natural upper bound.
pub(crate) const MAX_MEASURE_MARKS: usize = 4096;

/// The curve kinds `MEASURE` walks (exactly DIVIDE's set).
const MEASURE_KINDS: &str = "LINE, ARC, CIRCLE, SPLINE, ELLIPSE or LWPOLYLINE";

/// A `MEASURE` refusal: `InvalidInput` carrying its stable code.
fn refusal(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

/// The curve kind a refusal reports (ASCII, no class prefix).
fn kind_name(geometry: &SemanticGeometry) -> &'static str {
    super::divide::kind_name(geometry)
}

impl Application {
    /// `MEASURE` the one selected curve at a fixed arc-length interval.
    ///
    /// One transaction / one undo step, and every refusal happens before it is
    /// opened (no revision bump, no `ChangeSet`, no undo entry).
    pub(crate) fn measure_points(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let (refs, interval) = match &command.payload {
            CommandPayload::MeasurePoints { refs, interval } => (refs.clone(), *interval),
            CommandPayload::None => {
                return Err(refusal(
                    "measure.needs_interval",
                    "MEASURE needs the segment length on the command line: select one object and \
                     type MEASURE <distance>. This build has no in-command length prompt and no \
                     block option (use DIVIDE's block option to place blocks)",
                ));
            }
            other => {
                return Err(refusal(
                    "measure.invalid_payload",
                    format!(
                        "MEASURE takes a MeasurePoints payload (selected curve + interval), got {}",
                        match other {
                            CommandPayload::Points(points) => format!("{} point(s)", points.len()),
                            _ => "another payload".to_string(),
                        }
                    ),
                ));
            }
        };
        // 1. A finite, strictly positive interval. Never clamped, never defaulted.
        if !interval.is_finite() || interval <= 0.0 {
            return Err(refusal(
                "measure.invalid_interval",
                format!("MEASURE needs a finite segment length greater than 0, got {interval}"),
            ));
        }
        // 2. Exactly one selected curve.
        let [reference] = refs.as_slice() else {
            return Err(refusal(
                "measure.needs_one",
                format!(
                    "MEASURE needs exactly one selected curve, got {}",
                    refs.len()
                ),
            ));
        };
        // 3. Directly addressable model-space entities only. The check runs
        //    before the drawing is read so a block-instance member or a
        //    sub-element is never mistaken for a whole selectable curve.
        if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
            return Err(refusal(
                "measure.not_addressable",
                format!(
                    "MEASURE target {} is a block-instance member or sub-element; only directly \
                     addressable model-space entities can be measured",
                    reference.entity.0
                ),
            ));
        }
        let document_id = command.document;
        let (source_id, marks, closed) = {
            let document = self
                .workspace
                .documents
                .get(&document_id)
                .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
            let drawing = document.drawing.as_ref();
            let (sources, _diagnostics) = Self::resolve_selection(
                drawing,
                document_id,
                &refs,
                "measure",
                "MEASURE",
                "measure",
                false,
            )
            .map_err(|error| {
                refusal(
                    "measure.target_missing",
                    format!(
                        "MEASURE target {} does not resolve: {}",
                        reference.entity.0,
                        super::divide::error_detail(error)
                    ),
                )
            })?;
            let source = sources.into_iter().next().ok_or_else(|| {
                refusal(
                    "measure.target_missing",
                    format!("MEASURE target {} does not resolve", reference.entity.0),
                )
            })?;
            if source.space != SpaceId::Model {
                return Err(refusal(
                    "measure.not_addressable",
                    format!(
                        "MEASURE target {} is not a model-space entity; only model space is \
                         supported",
                        source.id.0
                    ),
                ));
            }
            let (marks, closed) = interval_marks(&source.geometry, interval)?;
            (source.id, marks, closed)
        };

        let mark_count = marks.len();
        let geometries: Vec<SemanticGeometry> =
            marks.into_iter().map(SemanticGeometry::Point).collect();
        let mut outcome =
            self.commit_new_entities(session, command, geometries, "measure curve")?;
        outcome.diagnostics.push(Diagnostic {
            object: Some(ObjectId(source_id.0)),
            code: "drawing.measure".into(),
            message: format!(
                "MEASURE: source {} marked with {mark_count} POINT(s) every {interval} arc-length \
                 units along the {} curve",
                source_id.0,
                if closed { "closed" } else { "open" }
            ),
        });
        Ok(outcome)
    }
}

/// The mark points for `interval` on `geometry`, plus whether the curve is
/// periodic (the seam carries a mark).
fn interval_marks(geometry: &SemanticGeometry, interval: f64) -> CadResult<(Vec<Point3>, bool)> {
    match geometry {
        // LINE/ARC/CIRCLE: the shared parameter model, whose `point_at` is
        // arc-length proportional for these kinds.
        SemanticGeometry::Line { .. }
        | SemanticGeometry::Arc { .. }
        | SemanticGeometry::Circle { .. } => {
            let curve = TargetCurve::new(geometry, "MEASURE", MEASURE_KINDS)?;
            let periodic = super::divide::path_is_periodic(geometry);
            let total = curve.length();
            let marks = walk_interval(periodic, total, interval, |distance| {
                curve.point_at(distance / total)
            })?;
            Ok((marks, periodic))
        }
        // SPLINE: sample the exact curve, build a chord-length table and invert
        // it. The raw knot parameter is deliberately never used as "length".
        SemanticGeometry::Spline { .. } => {
            let curve = TargetCurve::new(geometry, "MEASURE", MEASURE_KINDS)?;
            let point_at = |u: f64| curve.point_at(u);
            let table = ArcLengthTable::sample(&point_at);
            let total = table.total();
            let marks = walk_interval(false, total, interval, |distance| {
                point_at(table.parameter_at(distance))
            })?;
            Ok((marks, false))
        }
        // ELLIPSE: the one validated conic parameter mapping DIVIDE/ARRAYPATH
        // use, inverted through the same chord table. A degenerate frame is
        // re-coded as `measure.degenerate` (its own caller reports a different
        // command name).
        SemanticGeometry::Ellipse {
            center,
            normal,
            major_axis,
            ratio,
            start,
            sweep,
        } => {
            let point_at = super::divide::ellipse_path_point_at(
                *center,
                *normal,
                *major_axis,
                *ratio,
                *start,
                *sweep,
            )
            .map_err(|_| {
                refusal(
                    "measure.degenerate",
                    "the MEASURE target ELLIPSE has a degenerate frame or a sweep of more than one \
                     full turn",
                )
            })?;
            let periodic = super::divide::path_is_periodic(geometry);
            let table = ArcLengthTable::sample(&point_at);
            let total = table.total();
            let marks = walk_interval(periodic, total, interval, |distance| {
                point_at(table.parameter_at(distance))
            })?;
            Ok((marks, periodic))
        }
        // A LWPOLYLINE: exact straight chords and exact circular bulges.
        SemanticGeometry::Polyline {
            points,
            bulges,
            closed,
            ..
        } => {
            if points.iter().any(|point| !is_finite_point(*point)) {
                return Err(refusal(
                    "measure.degenerate",
                    "MEASURE polyline vertices must be finite",
                ));
            }
            let curve = PolylineCurve::new(points, bulges, *closed, "measure")?;
            let total = curve.total_length();
            let marks = walk_interval(*closed, total, interval, |distance| {
                curve.point_at_distance(distance)
            })?;
            Ok((marks, *closed))
        }
        other => Err(CadError::Unsupported(format!(
            "MEASURE supports {MEASURE_KINDS} only; {} is not supported",
            kind_name(other)
        ))),
    }
}

/// Walk `interval`, `2 · interval`, … (plus the seam when `periodic`) along a
/// curve of `total` length, calling `point_at_distance` for every in-range mark.
///
/// The loop is bounded three ways so it can never spin: `interval` was validated
/// `> 0`, every step grows the distance, and [`MAX_MEASURE_MARKS`] caps the
/// output. A distance that is not strictly inside the curve ends the walk (no
/// mark on the far endpoint, none past it).
fn walk_interval(
    periodic: bool,
    total: f64,
    interval: f64,
    point_at_distance: impl Fn(f64) -> Point3,
) -> CadResult<Vec<Point3>> {
    let eps = cut_tolerance();
    if !total.is_finite() || total <= eps {
        return Err(refusal(
            "measure.degenerate",
            "the MEASURE target has no measurable length",
        ));
    }
    let first = if periodic { 0 } else { 1 };
    let mut marks: Vec<Point3> = Vec::new();
    let mut step = first;
    loop {
        let distance = step as f64 * interval;
        if !distance.is_finite() || distance >= total - eps {
            break;
        }
        if marks.len() >= MAX_MEASURE_MARKS {
            return Err(refusal(
                "measure.too_many",
                format!(
                    "MEASURE places at most {MAX_MEASURE_MARKS} marks; an interval of {interval} \
                     on a curve {total} long needs more, so nothing was written"
                ),
            ));
        }
        let point = point_at_distance(distance);
        if !is_finite_point(point) {
            return Err(refusal(
                "measure.degenerate",
                "the MEASURE target produced a non-finite mark position",
            ));
        }
        marks.push(point);
        step += 1;
    }
    if marks.is_empty() {
        return Err(refusal(
            "measure.no_marks",
            format!(
                "the interval {interval} is not shorter than the curve length {total}, so no mark \
                 fits and nothing was written"
            ),
        ));
    }
    Ok(marks)
}
