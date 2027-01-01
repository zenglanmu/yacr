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
//!   records a gap of fixed width (`DIMBREAK_GAP_WIDTH`, 1.0) centred on each
//!   crossing; the display line children are literally split at the gaps. A new
//!   gap that overlaps an existing one on the same target replaces it; disjoint
//!   existing gaps are kept. No intersection is `dimbreak.no_intersection`, an
//!   unsupported crossing type is `dimbreak.unsupported_object`, a crossing in
//!   another space is `dimbreak.space`; every refusal writes nothing. With the
//!   dimension alone selected, all break records are removed (`dimbreak.removed`;
//!   none to remove is the named no-op `dimbreak.unchanged`).
//!
//! Each gap records the crossing entity ids it was computed from (R62): the
//! shared drawing write path recomputes an associative gap when a crossing
//! source is edited/moved/erased, in the same transaction / ChangeSet as the
//! source edit (see `cad_db::drawing::dimension_rebind`). A gap recorded
//! before R62 (or authored without sources) is static and is not recomputed;
//! a MOVE/ROTATE/SCALE of the dimension transforms the records with the
//! geometry. One transaction / one undo step per successful command; nothing
//! here deletes, trims or shortens the dimension entity.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_domain::{break_gaps_for_crossings, merge_breaks, DimensionBreak, DimensionJog, EntityId};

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

/// Compute the gap records for the selected crossing objects. Each gap records
/// the crossing entity ids it came from (the associative source list). Refuses
/// `dimbreak.no_intersection` when nothing crosses the drawn dimension lines.
fn collect_breaks(
    dimension: &DimensionGeometry,
    crossings: &[DbEntity],
) -> CadResult<Vec<DimensionBreak>> {
    let pairs: Vec<(EntityId, &SemanticGeometry)> = crossings
        .iter()
        .map(|crossing| (crossing.id, &crossing.geometry))
        .collect();
    let gaps = break_gaps_for_crossings(dimension, &pairs)
        .map_err(|error| invalid("dimbreak.degenerate", error))?;
    if gaps.is_empty() {
        return Err(invalid(
            "dimbreak.no_intersection",
            "the selected crossing objects do not cross the dimension line or its drawn \
             extension lines; nothing was written",
        ));
    }
    Ok(gaps)
}
