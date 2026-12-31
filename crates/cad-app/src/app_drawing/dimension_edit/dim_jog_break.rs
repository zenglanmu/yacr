//! `DIMJOGLINE` and `DIMBREAK` (R60): bounded real implementations.
//!
//! Both commands edit exactly one selected **linear or aligned** dimension and
//! store their result on the dimension entity as the optional line-decoration
//! records (`DimensionGeometry::jog` / `DimensionGeometry::breaks`, payload
//! minor 127):
//!
//! * `DIMJOGLINE ADD <x> <y>` projects the typed drawing-plane point onto the
//!   dimension line and stores a jog at that point with the style's arrow size
//!   (`DIMASZ`) as its height (fallback `1.0` when the snapshot's arrow size is
//!   not positive); a point that projects outside the dimension line is
//!   `dimjogline.outside`. `DIMJOGLINE REMOVE` clears the record. A repeated
//!   `ADD` overwrites the single jog record; an identical `ADD` or a `REMOVE`
//!   with no jog is the named no-op `dimjogline.unchanged` (no transaction).
//!   The display gains the raised rectangular jog symbol; measurement and text
//!   are unchanged.
//! * `DIMBREAK` is payload-free. The selection is exactly one dimension plus
//!   zero or more crossing `LINE`/`POLYLINE`/`ARC`/`CIRCLE` entities in the same
//!   space. With crossing objects it intersects the dimension line and the
//!   drawn extension lines with them (XY projection of the dimension plane) and
//!   records a gap of fixed width [`DIMBREAK_GAP_WIDTH`] centred on each
//!   crossing; the display line children are literally split at the gaps. A new
//!   gap that overlaps an existing one on the same target replaces it; disjoint
//!   existing gaps are kept. No intersection is `dimbreak.no_intersection`, an
//!   unsupported crossing type is `dimbreak.unsupported_object`, a crossing in
//!   another space is `dimbreak.space`; every refusal writes nothing. With the
//!   dimension alone selected, all break records are removed (`dimbreak.removed`;
//!   none to remove is the named no-op `dimbreak.unchanged`).
//!
//! The records are **static**: moving a crossing object does not recompute the
//! gaps (re-run DIMBREAK to refresh); a MOVE/ROTATE/SCALE of the dimension
//! transforms the records with the geometry. One transaction / one undo step
//! per successful command; nothing here deletes, trims or shortens the
//! dimension entity.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_domain::{DimensionBreak, DimensionBreakTarget, DimensionJog, DIMBREAK_GAP_WIDTH};

/// Validate that a dimension is a linear or aligned subtype for `name`.
fn require_linear_kind(dimension: &DimensionGeometry, name: &str) -> CadResult<()> {
    match dimension.kind() {
        DimensionKind::Linear { .. } | DimensionKind::Aligned => Ok(()),
        kind => Err(unsupported(
            &format!("{name}.unsupported_kind"),
            format!(
                "{} has no linear dimension line/extension lines to decorate; only a linear or \
                 aligned dimension is supported",
                describe_dimension_kind(kind)
            ),
        )),
    }
}

/// The linear dimension frame: `(direction, first, second, dimension_line)`.
fn linear_frame(dimension: &DimensionGeometry) -> CadResult<(Point3, Point3, Point3, Point3)> {
    match (dimension.kind(), &dimension.definition().points) {
        (
            DimensionKind::Linear { rotation },
            DimensionPoints::Linear {
                first,
                second,
                dimension_line,
            },
        ) => Ok((direction_of(rotation), *first, *second, *dimension_line)),
        (
            DimensionKind::Aligned,
            DimensionPoints::Linear {
                first,
                second,
                dimension_line,
            },
        ) => {
            let raw = sub(*second, *first);
            let len = dot(raw, raw).sqrt();
            if !len.is_finite() || len <= MIN_DIMENSION_EDIT_EXTENT {
                return Err(invalid(
                    "dimjogline.degenerate",
                    "the aligned dimension has no measurable direction",
                ));
            }
            Ok((
                scale_point(raw, 1.0 / len),
                *first,
                *second,
                *dimension_line,
            ))
        }
        _ => Err(unsupported(
            "dimjogline.unsupported_kind",
            "only a linear or aligned dimension has a dimension line",
        )),
    }
}

/// Build the `CREATE`d jog record for a typed drawing-plane point.
fn jog_from_position(dimension: &DimensionGeometry, x: f64, y: f64) -> CadResult<DimensionJog> {
    let (direction, first, second, dimension_line) = linear_frame(dimension)?;
    let t1 = dot(sub(first, dimension_line), direction);
    let t2 = dot(sub(second, dimension_line), direction);
    let (lo, hi) = if t1 <= t2 { (t1, t2) } else { (t2, t1) };
    let span = hi - lo;
    if !span.is_finite() || span <= MIN_DIMENSION_EDIT_EXTENT {
        return Err(invalid(
            "dimjogline.degenerate",
            "the dimension line has no length to place a jog on",
        ));
    }
    let tol = 1e-7 * (1.0 + span);
    let z = plane_z(&dimension.definition().points);
    let point = Point3 { x, y, z };
    let tc = dot(sub(point, dimension_line), direction);
    if !tc.is_finite() || !(lo - tol..=hi + tol).contains(&tc) {
        return Err(invalid(
            "dimjogline.outside",
            format!(
                "the jog location ({x}, {y}) projects outside the dimension line; DIMJOGLINE \
                 places the jog on the drawn dimension line between its two extension feet"
            ),
        ));
    }
    let center = add(dimension_line, scale_point(direction, tc.clamp(lo, hi)));
    let arrow = dimension.style().arrow_size;
    let height = if arrow.is_finite() && arrow > MIN_DIMENSION_EDIT_EXTENT {
        arrow
    } else {
        1.0
    };
    DimensionJog::new(center, height).map_err(|error| invalid("dimjogline.degenerate", error))
}

impl Application {
    /// `DIMJOGLINE ADD <x> <y>|REMOVE` on exactly one selected linear/aligned
    /// dimension.
    pub(crate) fn dim_jogline(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let request = match batch_payload(command, "dimjogline")? {
            DimensionBatchPayload::JogLine(request) => *request,
            _ => {
                return Err(invalid(
                    "dimjogline.payload",
                    "DIMJOGLINE takes ADD <x> <y> or REMOVE",
                ))
            }
        };
        let references = session.selection.refs();
        if references.len() != 1 {
            return Err(invalid(
                "dimjogline.selection",
                format!(
                    "DIMJOGLINE needs exactly one selected dimension, got {}",
                    references.len()
                ),
            ));
        }
        let drawing = drawing_of(self, command)?;
        let selected = resolve_selected_dimensions(&drawing, command, references, "dimjogline")?;
        let target = &selected[0];
        require_linear_kind(&target.dimension, "dimjogline")?;
        if !target.dimension.is_synthesized_display() {
            return Err(invalid(
                "dimjogline.picture",
                "DIMJOGLINE needs a synthesized dimension line; an imported picture-display \
                 dimension has no dimension line to jog",
            ));
        }
        let after_dimension = match request {
            DimJogLineCommand::Add { x, y } => {
                if !x.is_finite() || !y.is_finite() {
                    return Err(invalid(
                        "dimjogline.bad_position",
                        "the jog position must be finite",
                    ));
                }
                let jog = jog_from_position(&target.dimension, x, y)?;
                target
                    .dimension
                    .with_jog(Some(jog))
                    .map_err(|error| invalid("dimjogline.degenerate", error))?
            }
            DimJogLineCommand::Remove => target
                .dimension
                .with_jog(None)
                .map_err(|error| invalid("dimjogline.degenerate", error))?,
        };
        if after_dimension == target.dimension {
            return Ok(unchanged_outcome(
                "dimjogline.unchanged",
                "DIMJOGLINE: the jog is already at the requested position, or there is no jog to \
                 remove (no transaction)",
            ));
        }
        let mut entity = target.entity.clone();
        entity.geometry = SemanticGeometry::Dimension(Box::new(after_dimension));
        self.commit_dimension_changes(
            command,
            vec![(target.entity.clone(), entity)],
            "dimjogline",
            "dimjogline.applied",
            "DIMJOGLINE: updated the jog line of one dimension; measurement and text are \
             unchanged",
        )
    }

    /// `DIMBREAK` (payload-free): the selection names one dimension and,
    /// optionally, the crossing objects that break its dimension/extension
    /// lines; with only the dimension selected every break record is removed.
    pub(crate) fn dim_break(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        if !matches!(command.payload, CommandPayload::None) {
            return Err(invalid(
                "dimbreak.payload",
                "DIMBREAK takes no payload; the selected dimension and crossing objects are the \
                 input",
            ));
        }
        let drawing = drawing_of(self, command)?;
        let references = session.selection.refs().to_vec();
        if references.is_empty() {
            return Err(invalid(
                "dimbreak.selection",
                "DIMBREAK needs exactly one selected dimension and optionally crossing objects; \
                 nothing was written",
            ));
        }
        let mut seen = std::collections::BTreeSet::new();
        let mut target: Option<SelectedDimension> = None;
        let mut crossings: Vec<DbEntity> = Vec::new();
        for reference in &references {
            if !seen.insert(reference.entity) {
                return Err(invalid(
                    "dimbreak.duplicate",
                    format!("entity {} is selected twice", reference.entity.0),
                ));
            }
            if reference.document != command.document {
                return Err(invalid(
                    "dimbreak.not_addressable",
                    "the selected entity belongs to another document",
                ));
            }
            if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
                return Err(invalid(
                    "dimbreak.not_addressable",
                    "a block-instance member or sub-element cannot be edited; select the \
                     dimension and crossing entities themselves",
                ));
            }
            let entity = drawing.entity(reference.entity).cloned().ok_or_else(|| {
                invalid(
                    "dimbreak.target_missing",
                    format!(
                        "the selected entity {} no longer exists",
                        reference.entity.0
                    ),
                )
            })?;
            if matches!(&entity.geometry, SemanticGeometry::Dimension(_)) {
                if target.is_some() {
                    return Err(invalid(
                        "dimbreak.selection",
                        "DIMBREAK needs exactly one selected dimension; more than one was \
                         selected, so nothing was written",
                    ));
                }
                let SemanticGeometry::Dimension(dimension) = entity.geometry.clone() else {
                    unreachable!("checked by matches! above");
                };
                target = Some(SelectedDimension {
                    entity,
                    dimension: *dimension,
                });
            } else {
                crossings.push(entity);
            }
        }
        let Some(target) = target else {
            return Err(invalid(
                "dimbreak.selection",
                "DIMBREAK needs exactly one selected dimension; none was selected, so nothing \
                 was written",
            ));
        };
        require_linear_kind(&target.dimension, "dimbreak")?;
        if !target.dimension.is_synthesized_display() {
            return Err(invalid(
                "dimbreak.picture",
                "DIMBREAK needs a synthesized dimension line/extension lines; an imported \
                 picture-display dimension has none to break",
            ));
        }
        if crossings.is_empty() {
            // Official remove form: the dimension alone selected clears every
            // break record.
            if target.dimension.breaks().is_empty() {
                return Ok(unchanged_outcome(
                    "dimbreak.unchanged",
                    "DIMBREAK: the dimension has no break records to remove (no transaction)",
                ));
            }
            let removed = target.dimension.breaks().len();
            let after = target
                .dimension
                .with_breaks(Vec::new())
                .map_err(|error| invalid("dimbreak.degenerate", error))?;
            let mut entity = target.entity.clone();
            entity.geometry = SemanticGeometry::Dimension(Box::new(after));
            return self.commit_dimension_changes(
                command,
                vec![(target.entity.clone(), entity)],
                "dimbreak",
                "dimbreak.removed",
                &format!(
                    "DIMBREAK: removed {removed} break record(s) from one dimension; the \
                     dimension's geometry, measurement and text are unchanged"
                ),
            );
        }
        for crossing in &crossings {
            if crossing.space != target.entity.space {
                return Err(invalid(
                    "dimbreak.space",
                    format!(
                        "crossing entity {} is in a different space than the dimension; select \
                         crossing objects in the dimension's own space",
                        crossing.id.0
                    ),
                ));
            }
            if !supported_crossing(&crossing.geometry) {
                return Err(invalid(
                    "dimbreak.unsupported_object",
                    format!(
                        "entity {} is a {}; DIMBREAK breaks dimension lines at LINE, POLYLINE, \
                         ARC or CIRCLE crossings only",
                        crossing.id.0,
                        geometry_kind(&crossing.geometry)
                    ),
                ));
            }
        }
        let new_gaps = collect_breaks(&target.dimension, &crossings)?;
        let merged = merge_breaks(target.dimension.breaks(), &new_gaps);
        if merged.as_slice() == target.dimension.breaks() {
            return Ok(unchanged_outcome(
                "dimbreak.unchanged",
                "DIMBREAK: the selected crossings already match the stored break records (no \
                 transaction)",
            ));
        }
        let added = merged.len();
        let after = target
            .dimension
            .with_breaks(merged)
            .map_err(|error| invalid("dimbreak.degenerate", error))?;
        let mut entity = target.entity.clone();
        entity.geometry = SemanticGeometry::Dimension(Box::new(after));
        self.commit_dimension_changes(
            command,
            vec![(target.entity.clone(), entity)],
            "dimbreak",
            "dimbreak.applied",
            &format!(
                "DIMBREAK: recorded {added} break gap(s) on one dimension's line(s); the \
                 measurement and text are unchanged"
            ),
        )
    }
}

/// Whether a crossing geometry type is one DIMBREAK understands.
fn supported_crossing(geometry: &SemanticGeometry) -> bool {
    matches!(
        geometry,
        SemanticGeometry::Line { .. }
            | SemanticGeometry::Polyline { .. }
            | SemanticGeometry::Circle { .. }
            | SemanticGeometry::Arc { .. }
    )
}

/// One drawn target line of a linear/aligned dimension.
struct TargetLine {
    target: DimensionBreakTarget,
    start: Point3,
    end: Point3,
    direction: Point3,
    length: f64,
}

/// The drawn dimension line and extension lines of a dimension, matching the
/// shared synthesis' suppression/offset rules.
fn target_lines(dimension: &DimensionGeometry) -> CadResult<Vec<TargetLine>> {
    let (direction, first, second, dimension_line) = linear_frame(dimension)?;
    let style = dimension.style();
    let project = |point: Point3| {
        let t = dot(sub(point, dimension_line), direction);
        add(dimension_line, scale_point(direction, t))
    };
    let q1 = project(first);
    let q2 = project(second);
    let mut segments: Vec<(DimensionBreakTarget, Point3, Point3)> = Vec::new();
    for (index, (point, foot)) in [(first, q1), (second, q2)].into_iter().enumerate() {
        let suppressed = if index == 0 {
            style.suppress_ext1
        } else {
            style.suppress_ext2
        };
        if suppressed {
            continue;
        }
        let v = sub(foot, point);
        let len = dot(v, v).sqrt();
        if len <= MIN_DIMENSION_EDIT_EXTENT {
            continue;
        }
        let u = scale_point(v, 1.0 / len);
        let start = add(point, scale_point(u, style.ext_offset));
        let end = add(foot, scale_point(u, style.ext_beyond));
        segments.push((
            if index == 0 {
                DimensionBreakTarget::ExtensionLine1
            } else {
                DimensionBreakTarget::ExtensionLine2
            },
            start,
            end,
        ));
    }
    let mid = scale_point(add(q1, q2), 0.5);
    match (style.suppress_dim1, style.suppress_dim2) {
        (false, false) => segments.push((DimensionBreakTarget::DimensionLine, q1, q2)),
        (true, false) => segments.push((DimensionBreakTarget::DimensionLine, mid, q2)),
        (false, true) => segments.push((DimensionBreakTarget::DimensionLine, q1, mid)),
        (true, true) => {}
    }
    let mut lines = Vec::new();
    for (target, start, end) in segments {
        let raw = sub(end, start);
        let length = dot(raw, raw).sqrt();
        if !length.is_finite() || length <= MIN_DIMENSION_EDIT_EXTENT {
            continue;
        }
        lines.push(TargetLine {
            target,
            start,
            end,
            direction: scale_point(raw, 1.0 / length),
            length,
        });
    }
    Ok(lines)
}

/// Compute the gap records for the selected crossing objects. Refuses
/// `dimbreak.no_intersection` when nothing crosses the drawn dimension lines.
fn collect_breaks(
    dimension: &DimensionGeometry,
    crossings: &[DbEntity],
) -> CadResult<Vec<DimensionBreak>> {
    let lines = target_lines(dimension)?;
    let half = DIMBREAK_GAP_WIDTH * 0.5;
    let mut gaps: Vec<DimensionBreak> = Vec::new();
    for line in &lines {
        let mut parameters: Vec<f64> = Vec::new();
        for crossing in crossings {
            for (x, y) in intersect_crossing(&crossing.geometry, line) {
                let point = Point3 {
                    x,
                    y,
                    z: line.start.z,
                };
                let t = dot(sub(point, line.start), line.direction);
                let tol = 1e-7 * (1.0 + line.length);
                if t.is_finite() && t >= -tol && t <= line.length + tol {
                    parameters.push(t.clamp(0.0, line.length));
                }
            }
        }
        parameters.sort_by(|a, b| a.total_cmp(b));
        let eps = 1e-7 * (1.0 + line.length);
        let mut unique: Vec<f64> = Vec::new();
        for t in parameters {
            if unique.last().is_some_and(|last| (t - last).abs() <= eps) {
                continue;
            }
            unique.push(t);
        }
        let mut intervals: Vec<(f64, f64)> = Vec::new();
        for t in unique {
            let lo = (t - half).max(0.0);
            let hi = (t + half).min(line.length);
            if hi - lo > 1e-9 {
                intervals.push((lo, hi));
            }
        }
        let mut merged: Vec<(f64, f64)> = Vec::new();
        for (lo, hi) in intervals {
            if let Some(last) = merged.last_mut() {
                if lo <= last.1 + 1e-9 {
                    last.1 = last.1.max(hi);
                    continue;
                }
            }
            merged.push((lo, hi));
        }
        for (lo, hi) in merged {
            let start_z = line.start.z + (line.end.z - line.start.z) * (lo / line.length);
            let end_z = line.start.z + (line.end.z - line.start.z) * (hi / line.length);
            let mut start = add(line.start, scale_point(line.direction, lo));
            let mut end = add(line.start, scale_point(line.direction, hi));
            start.z = start_z;
            end.z = end_z;
            gaps.push(
                DimensionBreak::new(line.target, start, end)
                    .map_err(|error| invalid("dimbreak.degenerate", error))?,
            );
        }
    }
    if gaps.is_empty() {
        return Err(invalid(
            "dimbreak.no_intersection",
            "the selected crossing objects do not cross the dimension line or its drawn \
             extension lines; nothing was written",
        ));
    }
    gaps.sort_by(compare_breaks);
    Ok(gaps)
}

/// Deterministic order: target line, then start/end coordinates.
fn compare_breaks(a: &DimensionBreak, b: &DimensionBreak) -> std::cmp::Ordering {
    let a_start = a.start();
    let b_start = b.start();
    let a_end = a.end();
    let b_end = b.end();
    a.target()
        .cmp(&b.target())
        .then(a_start.x.total_cmp(&b_start.x))
        .then(a_start.y.total_cmp(&b_start.y))
        .then(a_start.z.total_cmp(&b_start.z))
        .then(a_end.x.total_cmp(&b_end.x))
        .then(a_end.y.total_cmp(&b_end.y))
        .then(a_end.z.total_cmp(&b_end.z))
}

/// Whether two gaps on the same target overlap along that target line.
fn breaks_overlap(a: &DimensionBreak, b: &DimensionBreak) -> bool {
    if a.target() != b.target() {
        return false;
    }
    let a_start = a.start();
    let a_end = a.end();
    let dx = a_end.x - a_start.x;
    let dy = a_end.y - a_start.y;
    let len = (dx * dx + dy * dy).sqrt();
    if len <= 1e-12 {
        return false;
    }
    let ux = dx / len;
    let uy = dy / len;
    let project = |p: Point3| (p.x - a_start.x) * ux + (p.y - a_start.y) * uy;
    let b_start = b.start();
    let b_end = b.end();
    let b0 = project(b_start);
    let b1 = project(b_end);
    let (lo, hi) = if b0 <= b1 { (b0, b1) } else { (b1, b0) };
    hi.min(len) - lo.max(0.0) > 1e-9
}

/// Merge the new breaks into the stored list: a new gap replaces every existing
/// gap it overlaps on the same target line; disjoint existing gaps are kept;
/// duplicate new gaps collapse to one.
fn merge_breaks(existing: &[DimensionBreak], new: &[DimensionBreak]) -> Vec<DimensionBreak> {
    let mut new_unique: Vec<DimensionBreak> = Vec::new();
    for gap in new {
        if new_unique
            .iter()
            .any(|kept| kept.target() == gap.target() && breaks_overlap(kept, gap))
        {
            continue;
        }
        new_unique.push(gap.clone());
    }
    let mut merged: Vec<DimensionBreak> = existing
        .iter()
        .filter(|old| {
            !new_unique
                .iter()
                .any(|gap| gap.target() == old.target() && breaks_overlap(gap, old))
        })
        .cloned()
        .collect();
    merged.extend(new_unique);
    merged.sort_by(compare_breaks);
    merged.dedup_by(|a, b| a.target() == b.target() && breaks_overlap(a, b));
    merged
}

/// The XY intersections of one crossing geometry with the infinite target line.
fn intersect_crossing(geometry: &SemanticGeometry, line: &TargetLine) -> Vec<(f64, f64)> {
    let mut points: Vec<(f64, f64)> = Vec::new();
    match geometry {
        SemanticGeometry::Line { start, end } => {
            if let Some(point) = segment_crossing(*start, *end, line) {
                points.push(point);
            }
        }
        SemanticGeometry::Polyline {
            points: vertices,
            bulges,
            closed,
            ..
        } => {
            let count = vertices.len();
            let segment_count = if *closed {
                count
            } else {
                count.saturating_sub(1)
            };
            for index in 0..segment_count {
                let p0 = vertices[index];
                let p1 = vertices[(index + 1) % count];
                let bulge = bulges.get(index).copied().unwrap_or(0.0);
                if bulge.abs() <= 1e-12 {
                    if let Some(point) = segment_crossing(p0, p1, line) {
                        points.push(point);
                    }
                } else {
                    for point in bulge_arc_crossing(p0, p1, bulge, line) {
                        points.push(point);
                    }
                }
            }
        }
        SemanticGeometry::Circle { center, radius, .. } => {
            for point in circle_crossing(*center, *radius, line) {
                points.push(point);
            }
        }
        SemanticGeometry::Arc {
            center,
            radius,
            start,
            sweep,
            ..
        } => {
            for (x, y) in circle_crossing(*center, *radius, line) {
                let angle = (y - center.y).atan2(x - center.x);
                if angle_on_arc(angle, *start, *sweep) {
                    points.push((x, y));
                }
            }
        }
        _ => {}
    }
    points
}

/// Segment-segment crossing of a crossing line against the infinite target
/// line, in XY. Parallel/collinear lines do not cross at a unique point.
fn segment_crossing(start: Point3, end: Point3, line: &TargetLine) -> Option<(f64, f64)> {
    let ax = start.x;
    let ay = start.y;
    let bx = end.x - start.x;
    let by = end.y - start.y;
    let cx = line.start.x;
    let cy = line.start.y;
    let dx = line.direction.x;
    let dy = line.direction.y;
    let denom = bx * dy - by * dx;
    if denom.abs() <= 1e-12 {
        return None;
    }
    let tx = cx - ax;
    let ty = cy - ay;
    let t = (tx * dy - ty * dx) / denom;
    let eps = 1e-9;
    // `t` parameterises the crossing segment (0..=1); the target parameter is a
    // distance along the unit target direction and is range-checked against the
    // drawn target segment by the caller (`collect_breaks`).
    if !(-eps..=1.0 + eps).contains(&t) {
        return None;
    }
    Some((ax + t * bx, ay + t * by))
}

/// The XY intersection points of an infinite line (the target line) with a
/// circle.
fn circle_crossing(center: Point3, radius: f64, line: &TargetLine) -> Vec<(f64, f64)> {
    if !radius.is_finite() || radius <= 0.0 {
        return Vec::new();
    }
    let ox = line.start.x - center.x;
    let oy = line.start.y - center.y;
    let dx = line.direction.x;
    let dy = line.direction.y;
    let a = dx * dx + dy * dy;
    if a <= 1e-18 {
        return Vec::new();
    }
    let b = 2.0 * (ox * dx + oy * dy);
    let c = ox * ox + oy * oy - radius * radius;
    let discriminant = b * b - 4.0 * a * c;
    if discriminant < -1e-9 {
        return Vec::new();
    }
    let root = discriminant.max(0.0).sqrt();
    let mut out = Vec::new();
    for s in [(-b - root) / (2.0 * a), (-b + root) / (2.0 * a)] {
        out.push((line.start.x + dx * s, line.start.y + dy * s));
    }
    out
}

/// Whether an angle (radians) lies on an arc starting at `start` with signed
/// `sweep` (a full circle sweep covers every angle).
fn angle_on_arc(angle: f64, start: f64, sweep: f64) -> bool {
    let two_pi = std::f64::consts::TAU;
    let eps = 1e-9;
    if sweep.abs() >= two_pi - eps {
        return true;
    }
    if sweep >= 0.0 {
        let delta = (angle - start).rem_euclid(two_pi);
        delta <= sweep + eps || two_pi - delta <= eps
    } else {
        let delta = (start - angle).rem_euclid(two_pi);
        delta <= -sweep + eps || two_pi - delta <= eps
    }
}

/// Bulge arc approximation helper: the crossing points of an arc segment whose
/// bulge is `bulge` with the target line. The arc's center/radius follow the
/// standard bulge formula (`center = mid + perp(chord) * (1 - b²)/(4b)`).
fn bulge_arc_crossing(p0: Point3, p1: Point3, bulge: f64, line: &TargetLine) -> Vec<(f64, f64)> {
    let cx = p1.x - p0.x;
    let cy = p1.y - p0.y;
    let chord = (cx * cx + cy * cy).sqrt();
    if chord <= 1e-12 || !bulge.is_finite() {
        return Vec::new();
    }
    let theta = 4.0 * bulge.atan();
    let half_sin = (theta * 0.5).sin();
    if half_sin.abs() <= 1e-12 {
        return Vec::new();
    }
    let radius = chord / (2.0 * half_sin.abs());
    let mx = (p0.x + p1.x) * 0.5;
    let my = (p0.y + p1.y) * 0.5;
    // perp(chord) = (-cy, cx)
    let offset = (1.0 - bulge * bulge) / (4.0 * bulge);
    let center = Point3 {
        x: mx + (-cy) * offset,
        y: my + cx * offset,
        z: p0.z,
    };
    let start_angle = (p0.y - center.y).atan2(p0.x - center.x);
    let mut out = Vec::new();
    for (x, y) in circle_crossing(center, radius, line) {
        let angle = (y - center.y).atan2(x - center.x);
        if angle_on_arc(angle, start_angle, theta) {
            out.push((x, y));
        }
    }
    out
}
