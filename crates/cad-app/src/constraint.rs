//! `GEOMCONSTRAINT`: project selected sketch lines with the shared
//! `cad-constraint` solver.
//!
//! First slice: straight `LINE` rows only. Each command adds a relation to
//! [`SessionState::constraint_relations`] and re-solves **all** relations over
//! the union of their lines, then writes every solved endpoint in one
//! transaction/revision/undo step. Re-solving the whole set is what keeps a later
//! constraint from silently breaking an earlier one; a conflicting set refuses and
//! leaves both the geometry and the relation list unchanged.
//!
//! The relation list persists with the document (`tables/constraints.json`,
//! format minor 33; axis/coordinate rows make it 34): `snapshot_document` writes it, `install_snapshot` decodes
//! and re-solves it before installing the session, and deleting a constrained
//! line prunes the relation at the shared reconciliation point so an orphan row
//! is never saved. Undo/redo of a deleting edit restores the geometry but not the
//! relation (the relation list is not part of the drawing undo record).

use super::*;
use cad_constraint::{Constraint, SolveOptions, SolveStatus};
use cad_db::DbEntity;
use cad_history::{drawing_patch, DrawingUndoRecord};

/// One command-level constraint kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SketchConstraint {
    Coincident,
    Horizontal,
    Vertical,
    Parallel,
    Perpendicular,
    Equal,
    /// One driving length, fixed at the length current when the relation was
    /// created.
    Length,
    /// The driving angle between two LINEs (degrees, `(0, 180)`).
    Angle,
    /// A driving circle/arc radius.
    Radius,
    /// A driving circle/arc diameter.
    Diameter,
    /// The horizontal span of one LINE.
    HorizontalDistance,
    /// The vertical span of one LINE.
    VerticalDistance,
    /// The X coordinate of one LINE's start point.
    CoordinateX,
    /// The Y coordinate of one LINE's start point.
    CoordinateY,
    /// The X coordinate of one LINE's end point.
    CoordinateXEnd,
    /// The Y coordinate of one LINE's end point.
    CoordinateYEnd,
    /// The X coordinate of one POINT entity.
    CoordinateXPoint,
    /// The Y coordinate of one POINT entity.
    CoordinateYPoint,
}

impl SketchConstraint {
    pub fn token(self) -> &'static str {
        match self {
            Self::Coincident => "COINCIDENT",
            Self::Horizontal => "HORIZONTAL",
            Self::Vertical => "VERTICAL",
            Self::Parallel => "PARALLEL",
            Self::Perpendicular => "PERPENDICULAR",
            Self::Equal => "EQUAL",
            Self::Length => "LENGTH",
            Self::Angle => "ANGULAR",
            Self::Radius => "RADIUS",
            Self::Diameter => "DIAMETER",
            Self::HorizontalDistance => "HDIST",
            Self::VerticalDistance => "VDIST",
            Self::CoordinateX => "COORDX",
            Self::CoordinateY => "COORDY",
            Self::CoordinateXEnd => "COORDXEND",
            Self::CoordinateYEnd => "COORDYEND",
            Self::CoordinateXPoint => "COORDXPOINT",
            Self::CoordinateYPoint => "COORDYPOINT",
        }
    }

    fn needs_two(self) -> bool {
        matches!(
            self,
            Self::Coincident | Self::Parallel | Self::Perpendicular | Self::Equal | Self::Angle
        )
    }
}

/// One session-only relation, stored as entity ids so every later solve can
/// rebuild the point vector after the geometry has moved.
#[derive(Debug, Clone, PartialEq)]
pub struct ConstraintRelation {
    pub kind: SketchConstraint,
    pub entities: Vec<EntityId>,
    /// The driving value for `Length`.
    pub value: Option<f64>,
}

/// One line and its two point slots in the current solver vector.
struct SelectedLine {
    entity: DbEntity,
    start: usize,
    end: usize,
}

/// One CIRCLE/ARC and its center point / radius variable slots.
struct SelectedRadial {
    entity: DbEntity,
    center: usize,
    radius: usize,
}

/// One POINT entity and its point slot.
struct SelectedPoint {
    entity: DbEntity,
    point: usize,
}

/// The point/radius model one relation set is solved over.
struct SolveModel {
    points: Vec<[f64; 2]>,
    radii: Vec<f64>,
    lines: Vec<SelectedLine>,
    radials: Vec<SelectedRadial>,
    point_entities: Vec<SelectedPoint>,
}

impl Application {
    /// Apply one `GEOMCONSTRAINT <kind>` to the current line selection.
    pub(crate) fn apply_sketch_constraint(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let kind = match &command.payload {
            CommandPayload::SketchConstraint(kind) => *kind,
            _ => {
                return Err(invalid(
                    "constraint.requires_kind",
                    "GEOMCONSTRAINT takes a typed HORIZONTAL/VERTICAL/COINCIDENT/PARALLEL/\
                     PERPENDICULAR/EQUAL/LENGTH argument",
                ))
            }
        };
        if matches!(kind, SketchConstraint::Radius | SketchConstraint::Diameter) {
            return Err(invalid(
                "constraint.radius_requires_value",
                "RADIUS/DIAMETER is a driving dimension: use DIMCONSTRAINT",
            ));
        }
        self.apply_sketch_constraint_with_value(session, command, kind, None, kind.token())
    }

    /// `DIMCONSTRAINT` driving dimensions.
    ///
    /// A bare command pins one LINE at its current length (the ribbon's Smart
    /// Dimension button). The typed forms are `[LENGTH] <value>`, `ANGULAR
    /// <degrees>`, `RADIUS <value>` and `DIAMETER <value>`; each writes the same
    /// persisted relation row and re-solves the whole relation set.
    pub(crate) fn apply_sketch_dimension(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let (kind, requested, label) = match &command.payload {
            CommandPayload::SketchDimension(crate::SketchDimensionKind::Length, value) => {
                (SketchConstraint::Length, Some(*value), "DIMCONSTRAINT")
            }
            CommandPayload::SketchDimension(crate::SketchDimensionKind::Angular, value) => (
                SketchConstraint::Angle,
                Some(*value),
                "DIMCONSTRAINT ANGULAR",
            ),
            CommandPayload::SketchDimension(crate::SketchDimensionKind::Radius, value) => (
                SketchConstraint::Radius,
                Some(*value),
                "DIMCONSTRAINT RADIUS",
            ),
            CommandPayload::SketchDimension(crate::SketchDimensionKind::Diameter, value) => (
                SketchConstraint::Diameter,
                Some(*value),
                "DIMCONSTRAINT DIAMETER",
            ),
            CommandPayload::SketchDimension(
                crate::SketchDimensionKind::HorizontalDistance,
                value,
            ) => (
                SketchConstraint::HorizontalDistance,
                Some(*value),
                "DIMCONSTRAINT HDIST",
            ),
            CommandPayload::SketchDimension(
                crate::SketchDimensionKind::VerticalDistance,
                value,
            ) => (
                SketchConstraint::VerticalDistance,
                Some(*value),
                "DIMCONSTRAINT VDIST",
            ),
            CommandPayload::SketchDimension(crate::SketchDimensionKind::CoordinateX, value) => (
                SketchConstraint::CoordinateX,
                Some(*value),
                "DIMCONSTRAINT COORDX",
            ),
            CommandPayload::SketchDimension(crate::SketchDimensionKind::CoordinateY, value) => (
                SketchConstraint::CoordinateY,
                Some(*value),
                "DIMCONSTRAINT COORDY",
            ),
            CommandPayload::SketchDimension(crate::SketchDimensionKind::CoordinateXEnd, value) => (
                SketchConstraint::CoordinateXEnd,
                Some(*value),
                "DIMCONSTRAINT COORDXEND",
            ),
            CommandPayload::SketchDimension(crate::SketchDimensionKind::CoordinateYEnd, value) => (
                SketchConstraint::CoordinateYEnd,
                Some(*value),
                "DIMCONSTRAINT COORDYEND",
            ),
            CommandPayload::SketchDimension(
                crate::SketchDimensionKind::CoordinateXPoint,
                value,
            ) => (
                SketchConstraint::CoordinateXPoint,
                Some(*value),
                "DIMCONSTRAINT COORDXPOINT",
            ),
            CommandPayload::SketchDimension(
                crate::SketchDimensionKind::CoordinateYPoint,
                value,
            ) => (
                SketchConstraint::CoordinateYPoint,
                Some(*value),
                "DIMCONSTRAINT COORDYPOINT",
            ),
            CommandPayload::None => (SketchConstraint::Length, None, "DIMCONSTRAINT"),
            _ => {
                return Err(invalid(
                    "constraint.dimension_requires_value",
                    "DIMCONSTRAINT takes one length or ANGULAR <degrees>",
                ))
            }
        };
        if matches!(kind, SketchConstraint::Radius | SketchConstraint::Diameter) {
            return self.apply_radial_dimension(session, command, kind, requested, label);
        }
        if matches!(
            kind,
            SketchConstraint::CoordinateXPoint | SketchConstraint::CoordinateYPoint
        ) {
            return self.apply_point_coordinate_dimension(session, command, kind, requested, label);
        }
        if matches!(
            kind,
            SketchConstraint::HorizontalDistance
                | SketchConstraint::VerticalDistance
                | SketchConstraint::CoordinateX
                | SketchConstraint::CoordinateY
                | SketchConstraint::CoordinateXEnd
                | SketchConstraint::CoordinateYEnd
        ) {
            return self.apply_axis_dimension(session, command, kind, requested, label);
        }
        self.apply_sketch_constraint_with_value(session, command, kind, requested, label)
    }

    /// `DIMCONSTRAINT HDIST|VDIST|COORDX|COORDY <value>` on one LINE.
    fn apply_axis_dimension(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        kind: SketchConstraint,
        requested: Option<f64>,
        label: &str,
    ) -> CadResult<CommandOutcome> {
        let value = requested.ok_or_else(|| {
            invalid(
                "constraint.value_invalid",
                format!("{} needs a finite driving value", kind.token()),
            )
        })?;
        let distance = matches!(
            kind,
            SketchConstraint::HorizontalDistance | SketchConstraint::VerticalDistance
        );
        let endpoint = matches!(
            kind,
            SketchConstraint::CoordinateXEnd | SketchConstraint::CoordinateYEnd
        );
        if distance {
            if !(value.is_finite() && value > 0.0) {
                return Err(invalid(
                    "constraint.value_invalid",
                    format!("a driving distance must be finite and positive, got {value}"),
                ));
            }
        } else if !value.is_finite() {
            return Err(invalid(
                "constraint.coordinate_invalid",
                format!("a driving coordinate must be finite, got {value}"),
            ));
        }
        let refs = session.selection.refs().to_vec();
        let selected = self.selection_lines(command.document, &refs)?;
        if selected.len() != 1 {
            return Err(invalid(
                "constraint.needs_one_line",
                format!("{} needs exactly one selected LINE", kind.token()),
            ));
        }
        let id = selected[0].entity.id;
        let mut relations = session.constraint_relations.clone();
        relations.retain(|relation| !(relation.kind == kind && relation.entities == vec![id]));
        let _ = endpoint;
        relations.push(ConstraintRelation {
            kind,
            entities: vec![id],
            value: Some(value),
        });
        self.solve_relations(session, command, relations, label)
    }

    /// `DIMCONSTRAINT COORDXPOINT|COORDYPOINT <value>` on one POINT entity.
    fn apply_point_coordinate_dimension(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        kind: SketchConstraint,
        requested: Option<f64>,
        label: &str,
    ) -> CadResult<CommandOutcome> {
        let value = requested.ok_or_else(|| {
            invalid(
                "constraint.value_invalid",
                format!("{} needs a finite driving value", kind.token()),
            )
        })?;
        if !value.is_finite() {
            return Err(invalid(
                "constraint.coordinate_invalid",
                format!("a driving coordinate must be finite, got {value}"),
            ));
        }
        let refs = session.selection.refs().to_vec();
        let selected = self.selection_points(command.document, &refs)?;
        if selected.len() != 1 {
            return Err(invalid(
                "constraint.needs_one_point",
                format!("{} needs exactly one selected POINT", kind.token()),
            ));
        }
        let id = selected[0].id;
        let mut relations = session.constraint_relations.clone();
        relations.retain(|relation| !(relation.kind == kind && relation.entities == vec![id]));
        relations.push(ConstraintRelation {
            kind,
            entities: vec![id],
            value: Some(value),
        });
        self.solve_relations(session, command, relations, label)
    }

    /// Resolve selected refs into distinct model-space POINT rows.
    fn selection_points(
        &self,
        document: DocumentId,
        refs: &[SelectionRef],
    ) -> CadResult<Vec<DbEntity>> {
        let drawing = self
            .workspace
            .documents
            .get(&document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .as_ref();
        let mut points: Vec<DbEntity> = Vec::new();
        for reference in refs {
            if reference.document != document {
                return Err(invalid(
                    "constraint.foreign_document",
                    "a constraint reference belongs to another document",
                ));
            }
            if points.iter().any(|point| point.id == reference.entity) {
                continue;
            }
            let entity = drawing.entity(reference.entity).ok_or_else(|| {
                invalid(
                    "constraint.selection_changed",
                    format!("entity {} no longer exists", reference.entity.0),
                )
            })?;
            if entity.space != SpaceId::Model {
                return Err(invalid(
                    "constraint.not_model_space",
                    format!("entity {} is not in model space", entity.id.0),
                ));
            }
            match &entity.geometry {
                SemanticGeometry::Point(_) => points.push(entity.clone()),
                _ => {
                    return Err(invalid(
                        "constraint.not_a_point",
                        format!(
                            "entity {} is {}; COORDXPOINT/COORDYPOINT needs a POINT",
                            entity.id.0,
                            crate::app_extrude::geometry_name(&entity.geometry)
                        ),
                    ))
                }
            }
        }
        Ok(points)
    }

    /// `DIMCONSTRAINT RADIUS|DIAMETER <value>`: one CIRCLE/ARC radial dimension.
    fn apply_radial_dimension(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        kind: SketchConstraint,
        requested: Option<f64>,
        label: &str,
    ) -> CadResult<CommandOutcome> {
        let value = requested.ok_or_else(|| {
            invalid(
                "constraint.radius_requires_value",
                format!("{} needs a positive driving value", kind.token()),
            )
        })?;
        if !(value.is_finite() && value > 0.0) {
            return Err(invalid(
                "constraint.radius_invalid",
                format!("a driving radius/diameter must be finite and positive, got {value}"),
            ));
        }
        let refs = session.selection.refs().to_vec();
        if refs.is_empty() {
            return Err(invalid(
                "constraint.selection_required",
                format!("{} needs one selected CIRCLE/ARC", kind.token()),
            ));
        }
        let selected = self.selection_radials(command.document, &refs)?;
        if selected.len() != 1 {
            return Err(invalid(
                "constraint.needs_one_entity",
                format!(
                    "{} needs exactly one CIRCLE/ARC, got {}",
                    kind.token(),
                    selected.len()
                ),
            ));
        }
        let id = selected[0].id;
        let mut relations = session.constraint_relations.clone();
        // A circle has one radial dimension: radius and diameter are two
        // spellings of the same drive, so either replaces the other.
        relations.retain(|relation| {
            !(matches!(
                relation.kind,
                SketchConstraint::Radius | SketchConstraint::Diameter
            ) && relation.entities == vec![id])
        });
        relations.push(ConstraintRelation {
            kind,
            entities: vec![id],
            value: Some(value),
        });
        self.solve_relations(session, command, relations, label)
    }

    /// Resolve selected refs into distinct model-space CIRCLE/ARC rows.
    fn selection_radials(
        &self,
        document: DocumentId,
        refs: &[SelectionRef],
    ) -> CadResult<Vec<DbEntity>> {
        let drawing = self
            .workspace
            .documents
            .get(&document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .as_ref();
        let mut radials: Vec<DbEntity> = Vec::new();
        for reference in refs {
            if reference.document != document {
                return Err(invalid(
                    "constraint.foreign_document",
                    "a constraint reference belongs to another document",
                ));
            }
            if radials.iter().any(|radial| radial.id == reference.entity) {
                continue;
            }
            let entity = drawing.entity(reference.entity).ok_or_else(|| {
                invalid(
                    "constraint.selection_changed",
                    format!("entity {} no longer exists", reference.entity.0),
                )
            })?;
            if entity.space != SpaceId::Model {
                return Err(invalid(
                    "constraint.not_model_space",
                    format!("entity {} is not in model space", entity.id.0),
                ));
            }
            match &entity.geometry {
                SemanticGeometry::Circle { .. } | SemanticGeometry::Arc { .. } => {
                    radials.push(entity.clone());
                }
                _ => {
                    return Err(invalid(
                        "constraint.not_a_circle",
                        format!(
                            "entity {} is {}; RADIUS/DIAMETER needs a CIRCLE/ARC",
                            entity.id.0,
                            crate::app_extrude::geometry_name(&entity.geometry)
                        ),
                    ))
                }
            }
        }
        Ok(radials)
    }

    fn apply_sketch_constraint_with_value(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        kind: SketchConstraint,
        requested: Option<f64>,
        label: &str,
    ) -> CadResult<CommandOutcome> {
        if let Some(value) = requested {
            if kind == SketchConstraint::Angle {
                if !(value.is_finite() && value > 0.0 && value < 180.0) {
                    return Err(invalid(
                        "constraint.angle_invalid",
                        format!(
                            "a driving angle must be finite and in (0, 180) degrees, got {value}"
                        ),
                    ));
                }
            } else if !(value.is_finite() && value > 0.0) {
                return Err(invalid(
                    "constraint.value_invalid",
                    format!("a driving length must be finite and positive, got {value}"),
                ));
            }
        }
        let refs = session.selection.refs().to_vec();
        let selected = self.selection_lines(command.document, &refs)?;
        if selected.is_empty() {
            return Err(invalid(
                "constraint.selection_required",
                format!("{} needs at least one selected line", kind.token()),
            ));
        }
        if kind.needs_two() && selected.len() != 2 {
            return Err(invalid(
                "constraint.needs_two_lines",
                format!("{} needs exactly two selected lines", kind.token()),
            ));
        }
        if kind == SketchConstraint::Length && selected.len() != 1 {
            return Err(invalid(
                "constraint.needs_one_line",
                "LENGTH needs exactly one selected line",
            ));
        }

        let mut relations = session.constraint_relations.clone();
        let added: Vec<ConstraintRelation> = if kind == SketchConstraint::Angle {
            let value = requested.ok_or_else(|| {
                invalid(
                    "constraint.angle_requires_value",
                    "ANGULAR needs a driving angle in degrees",
                )
            })?;
            let first = selected[0].entity.id;
            let second = selected[1].entity.id;
            // One driving angle per unordered line pair: re-dimensioning the same
            // corner replaces the value instead of adding a conflicting row.
            relations.retain(|relation| {
                !(relation.kind == SketchConstraint::Angle
                    && relation.entities.len() == 2
                    && relation.entities.contains(&first)
                    && relation.entities.contains(&second))
            });
            vec![ConstraintRelation {
                kind,
                entities: vec![first, second],
                value: Some(value),
            }]
        } else if kind.needs_two() {
            vec![ConstraintRelation {
                kind,
                entities: vec![selected[0].entity.id, selected[1].entity.id],
                value: None,
            }]
        } else if kind == SketchConstraint::Length {
            let current = line_length(&selected[0].entity);
            let value = match (requested, current) {
                (Some(value), _) => value,
                (None, Some(value)) => value,
                (None, None) => {
                    return Err(invalid(
                        "constraint.degenerate_line",
                        "LENGTH cannot lock a degenerate line",
                    ))
                }
            };
            // One driving dimension per line: a second DIMCONSTRAINT replaces the
            // previous value instead of adding a conflicting duplicate row.
            relations.retain(|relation| {
                !(relation.kind == SketchConstraint::Length
                    && relation.entities == vec![selected[0].entity.id])
            });
            vec![ConstraintRelation {
                kind,
                entities: vec![selected[0].entity.id],
                value: Some(value),
            }]
        } else {
            selected
                .iter()
                .map(|line| ConstraintRelation {
                    kind,
                    entities: vec![line.entity.id],
                    value: None,
                })
                .collect()
        };
        for relation in added {
            if !relations.contains(&relation) {
                relations.push(relation);
            }
        }

        self.solve_relations(session, command, relations, label)
    }

    /// Solve every session relation over the union of its line/circle entities
    /// and publish the solved geometry in one transaction / one undo step.
    fn solve_relations(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        relations: Vec<ConstraintRelation>,
        label: &str,
    ) -> CadResult<CommandOutcome> {
        let mut ids: Vec<EntityId> = Vec::new();
        for relation in &relations {
            for id in &relation.entities {
                if !ids.contains(id) {
                    ids.push(*id);
                }
            }
        }
        let model = self.constraint_model(command.document, &ids)?;
        let constraints = relation_constraints(&relations, &model)?;
        let solution = cad_constraint::solve_with_radii(
            &model.points,
            &model.radii,
            &constraints,
            SolveOptions::default(),
        )
        .map_err(|error| invalid("constraint.solve_invalid", format!("{error:?}")))?;
        if !matches!(
            solution.status,
            SolveStatus::Solved | SolveStatus::UnderConstrained
        ) {
            return Err(invalid(
                "constraint.conflict",
                format!(
                    "{} did not converge (residual {:.3e}); neither the geometry nor the relation \
                     set was changed",
                    label, solution.residual
                ),
            ));
        }

        let document_id = command.document;
        let mut candidate = {
            let document = self
                .workspace
                .documents
                .get(&document_id)
                .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
            document.drawing.as_ref().clone()
        };
        let transaction = crate::app_drawing::next_transaction_id();
        let mut patches = Vec::with_capacity(model.lines.len() + model.radials.len());
        let mut objects = Vec::with_capacity(patches.capacity());
        {
            let drawing = &mut candidate;
            let mut staged = drawing.begin_drawing_transaction("constraint", transaction)?;
            for line in &model.lines {
                let before = line.entity.clone();
                let SemanticGeometry::Line { start, end } = &before.geometry else {
                    return Err(invalid(
                        "constraint.not_a_line",
                        format!("entity {} is no longer a line", before.id.0),
                    ));
                };
                let mut after = before.clone();
                after.geometry = SemanticGeometry::Line {
                    start: Point3 {
                        x: solution.points[line.start][0],
                        y: solution.points[line.start][1],
                        z: start.z,
                    },
                    end: Point3 {
                        x: solution.points[line.end][0],
                        y: solution.points[line.end][1],
                        z: end.z,
                    },
                };
                staged.update_entity(after)?;
                objects.push(ObjectId(before.id.0));
                patches.push((before.id, before));
            }
            for point in &model.point_entities {
                let before = point.entity.clone();
                let SemanticGeometry::Point(position) = &before.geometry else {
                    return Err(invalid(
                        "constraint.not_a_point",
                        format!("entity {} is no longer a POINT", before.id.0),
                    ));
                };
                let mut after = before.clone();
                after.geometry = SemanticGeometry::Point(Point3 {
                    x: solution.points[point.point][0],
                    y: solution.points[point.point][1],
                    z: position.z,
                });
                staged.update_entity(after)?;
                objects.push(ObjectId(before.id.0));
                patches.push((before.id, before));
            }
            for radial in &model.radials {
                let before = radial.entity.clone();
                let radius = solution.radii[radial.radius];
                if !(radius.is_finite() && radius > 0.0) {
                    return Err(invalid(
                        "constraint.radius_invalid",
                        format!(
                            "solved radius {radius} for entity {} is invalid",
                            before.id.0
                        ),
                    ));
                }
                let center = Point3 {
                    x: solution.points[radial.center][0],
                    y: solution.points[radial.center][1],
                    z: match &before.geometry {
                        SemanticGeometry::Circle { center, .. }
                        | SemanticGeometry::Arc { center, .. } => center.z,
                        _ => 0.0,
                    },
                };
                let mut after = before.clone();
                after.geometry = match &before.geometry {
                    SemanticGeometry::Circle { normal, .. } => SemanticGeometry::Circle {
                        center,
                        normal: *normal,
                        radius,
                    },
                    SemanticGeometry::Arc {
                        normal,
                        start,
                        sweep,
                        ..
                    } => SemanticGeometry::Arc {
                        center,
                        normal: *normal,
                        radius,
                        start: *start,
                        sweep: *sweep,
                    },
                    _ => {
                        return Err(invalid(
                            "constraint.not_a_line_or_circle",
                            format!("entity {} is not a CIRCLE/ARC", before.id.0),
                        ))
                    }
                };
                staged.update_entity(after)?;
                objects.push(ObjectId(before.id.0));
                patches.push((before.id, before));
            }
            let change_set = staged.commit()?;
            let mut undo_patches = Vec::with_capacity(patches.len());
            for (id, before) in &patches {
                let after = drawing.entity(*id).cloned().ok_or_else(|| {
                    CadError::Invariant(format!("constraint: entity {} vanished", id.0))
                })?;
                undo_patches.push(drawing_patch(*id, Some(before.clone()), Some(after)));
            }
            self.publish_candidate(
                document_id,
                candidate,
                DrawingUndoRecord {
                    transaction: change_set.transaction,
                    label: format!("constraint {}", label.to_lowercase()),
                    patches: undo_patches,
                    block_patches: Vec::new(),
                    layer_patches: Vec::new(),
                    style_patches: Vec::new(),
                    dim_style_patches: Vec::new(),
                    mleader_style_patches: Vec::new(),
                    layout_patches: Vec::new(),
                    merge_key: None,
                },
            )?;
            // Commit the relation list only after the geometry is durable.
            session.constraint_relations = relations;
            Ok(CommandOutcome {
                objects,
                changes: Some(Arc::new(change_set)),
                diagnostics: vec![Diagnostic {
                    object: None,
                    code: "constraint.applied".into(),
                    message: format!(
                        "{}: solved {} line(s) and {} radial(s) against {} relation(s), residual \
                         {:.3e}, {} remaining DOF; the relation set is saved with the document",
                        label,
                        model.lines.len(),
                        model.radials.len(),
                        session.constraint_relations.len(),
                        solution.residual,
                        solution.degrees_of_freedom()
                    ),
                }],
                measurement: None,
                point_report: None,
            })
        }
    }

    /// `DELCONSTRAINT`: drop every session relation naming a selected entity.
    ///
    /// Session state only: the solved geometry is untouched (removing a relation
    /// never moves a line back), no revision/ChangeSet/history entry is written,
    /// and the next save persists the shorter relation table. It is not an undo
    /// step; the relation list is not part of the drawing undo record.
    pub(crate) fn delete_sketch_constraints(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        if !matches!(command.payload, CommandPayload::None) {
            return Err(invalid(
                "constraint.delete_takes_no_argument",
                "DELCONSTRAINT deletes the relations of the current selection",
            ));
        }
        let refs = session.selection.refs().to_vec();
        if refs.is_empty() {
            return Err(invalid(
                "constraint.selection_required",
                "DELCONSTRAINT needs a non-empty selection",
            ));
        }
        let targets: Vec<EntityId> = refs
            .iter()
            .filter(|reference| reference.document == session.document)
            .map(|reference| reference.entity)
            .collect();
        let before = session.constraint_relations.len();
        session
            .constraint_relations
            .retain(|relation| !relation.entities.iter().any(|id| targets.contains(id)));
        let removed = before - session.constraint_relations.len();
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes: None,
            diagnostics: vec![Diagnostic {
                object: None,
                code: "constraint.deleted".into(),
                message: format!(
                    "DELCONSTRAINT removed {removed} relation(s); {} remain, saved with the document",
                    session.constraint_relations.len()
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// Resolve selected refs into distinct line rows.
    fn selection_lines(
        &self,
        document: DocumentId,
        refs: &[SelectionRef],
    ) -> CadResult<Vec<SelectedLine>> {
        let drawing = self
            .workspace
            .documents
            .get(&document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .as_ref();
        let mut lines: Vec<SelectedLine> = Vec::new();
        for reference in refs {
            if reference.document != document {
                return Err(invalid(
                    "constraint.selection_changed",
                    "the selected row belongs to another document",
                ));
            }
            if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
                return Err(invalid(
                    "constraint.not_addressable",
                    "GEOMCONSTRAINT reads whole top-level lines, not block members or sub-elements",
                ));
            }
            let entity = drawing.entity(reference.entity).ok_or_else(|| {
                invalid(
                    "constraint.selection_changed",
                    format!("entity {} does not exist any more", reference.entity.0),
                )
            })?;
            if entity.space != SpaceId::Model {
                return Err(invalid(
                    "constraint.not_model_space",
                    format!("entity {} is not in model space", entity.id.0),
                ));
            }
            if lines.iter().any(|line| line.entity.id == entity.id) {
                continue;
            }
            let SemanticGeometry::Line { .. } = &entity.geometry else {
                return Err(invalid(
                    "constraint.not_a_line",
                    format!(
                        "entity {} is {}; this constraint slice supports LINE rows only",
                        entity.id.0,
                        crate::app_extrude::geometry_name(&entity.geometry)
                    ),
                ));
            };
            lines.push(SelectedLine {
                entity: entity.clone(),
                start: 0,
                end: 0,
            });
        }
        Ok(lines)
    }

    /// Build the point/radius model for `ids`, in the same order as the
    /// relations see.
    fn constraint_model(&self, document: DocumentId, ids: &[EntityId]) -> CadResult<SolveModel> {
        let drawing = self
            .workspace
            .documents
            .get(&document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .as_ref();
        build_model(drawing, ids)
    }
}

/// Build the solver model for `ids` from the authoritative drawing.
fn build_model(drawing: &DrawingDatabase, ids: &[EntityId]) -> CadResult<SolveModel> {
    let mut model = SolveModel {
        points: Vec::with_capacity(ids.len() * 2),
        radii: Vec::with_capacity(ids.len()),
        lines: Vec::with_capacity(ids.len()),
        radials: Vec::with_capacity(ids.len()),
        point_entities: Vec::with_capacity(ids.len()),
    };
    for id in ids {
        let entity = drawing.entity(*id).ok_or_else(|| {
            invalid(
                "constraint.selection_changed",
                format!("constrained entity {} no longer exists", id.0),
            )
        })?;
        if entity.space != SpaceId::Model {
            return Err(invalid(
                "constraint.not_model_space",
                format!("entity {} is not in model space", id.0),
            ));
        }
        match &entity.geometry {
            SemanticGeometry::Line { start, end } => {
                let start_index = model.points.len();
                model.points.push([start.x, start.y]);
                let end_index = model.points.len();
                model.points.push([end.x, end.y]);
                model.lines.push(SelectedLine {
                    entity: entity.clone(),
                    start: start_index,
                    end: end_index,
                });
            }
            SemanticGeometry::Point(position) => {
                let index = model.points.len();
                model.points.push([position.x, position.y]);
                model.point_entities.push(SelectedPoint {
                    entity: entity.clone(),
                    point: index,
                });
            }
            SemanticGeometry::Circle { center, radius, .. }
            | SemanticGeometry::Arc { center, radius, .. } => {
                if !(radius.is_finite() && *radius > 0.0) {
                    return Err(invalid(
                        "constraint.degenerate_radius",
                        format!("entity {} has an invalid radius", id.0),
                    ));
                }
                let center_index = model.points.len();
                model.points.push([center.x, center.y]);
                let radius_index = model.radii.len();
                model.radii.push(*radius);
                model.radials.push(SelectedRadial {
                    entity: entity.clone(),
                    center: center_index,
                    radius: radius_index,
                });
            }
            _ => {
                return Err(invalid(
                    "constraint.not_a_line_or_circle",
                    format!(
                        "entity {} is {}; this constraint slice supports LINE/CIRCLE/ARC rows",
                        id.0,
                        crate::app_extrude::geometry_name(&entity.geometry)
                    ),
                ))
            }
        }
    }
    Ok(model)
}

/// Build the solver constraint list from the session relations.
fn relation_constraints(
    relations: &[ConstraintRelation],
    model: &SolveModel,
) -> CadResult<Vec<Constraint>> {
    let points = &model.points;
    let lines = &model.lines;
    let radials = &model.radials;
    let point_entities = &model.point_entities;
    let mut constraints = Vec::new();
    for relation in relations {
        let slots = |id: EntityId| -> CadResult<&SelectedLine> {
            lines
                .iter()
                .find(|line| line.entity.id == id)
                .ok_or_else(|| {
                    invalid(
                        "constraint.selection_changed",
                        format!("relation target {} is not a line in the solve set", id.0),
                    )
                })
        };
        let point_slots = |id: EntityId| -> CadResult<&SelectedPoint> {
            point_entities
                .iter()
                .find(|point| point.entity.id == id)
                .ok_or_else(|| {
                    invalid(
                        "constraint.selection_changed",
                        format!("relation target {} is not a POINT in the solve set", id.0),
                    )
                })
        };
        let radial_slots = |id: EntityId| -> CadResult<&SelectedRadial> {
            radials
                .iter()
                .find(|radial| radial.entity.id == id)
                .ok_or_else(|| {
                    invalid(
                        "constraint.selection_changed",
                        format!(
                            "relation target {} is not a circle/arc in the solve set",
                            id.0
                        ),
                    )
                })
        };
        match relation.kind {
            SketchConstraint::Horizontal => {
                let line = slots(relation.entities[0])?;
                constraints.push(Constraint::Horizontal {
                    a: line.start,
                    b: line.end,
                });
            }
            SketchConstraint::Vertical => {
                let line = slots(relation.entities[0])?;
                constraints.push(Constraint::Vertical {
                    a: line.start,
                    b: line.end,
                });
            }
            SketchConstraint::Coincident => {
                let first = slots(relation.entities[0])?;
                let second = slots(relation.entities[1])?;
                let (a, b) = nearest_endpoints(points, first, second);
                constraints.push(Constraint::Coincident { a, b });
            }
            SketchConstraint::Parallel
            | SketchConstraint::Perpendicular
            | SketchConstraint::Equal => {
                let first = slots(relation.entities[0])?;
                let second = slots(relation.entities[1])?;
                constraints.push(match relation.kind {
                    SketchConstraint::Parallel => Constraint::Parallel {
                        a1: first.start,
                        b1: first.end,
                        a2: second.start,
                        b2: second.end,
                    },
                    SketchConstraint::Perpendicular => Constraint::Perpendicular {
                        a1: first.start,
                        b1: first.end,
                        a2: second.start,
                        b2: second.end,
                    },
                    _ => Constraint::EqualLength {
                        a1: first.start,
                        b1: first.end,
                        a2: second.start,
                        b2: second.end,
                    },
                });
            }
            SketchConstraint::Length => {
                let line = slots(relation.entities[0])?;
                let value = relation
                    .value
                    .unwrap_or_else(|| distance(points[line.start], points[line.end]));
                constraints.push(Constraint::Distance {
                    a: line.start,
                    b: line.end,
                    value,
                });
            }
            SketchConstraint::Radius | SketchConstraint::Diameter => {
                let radial = radial_slots(relation.entities[0])?;
                let value = relation.value.ok_or_else(|| {
                    invalid(
                        "constraint.radius_missing",
                        "RADIUS/DIAMETER relation has no driving value",
                    )
                })?;
                if !(value.is_finite() && value > 0.0) {
                    return Err(invalid(
                        "constraint.radius_invalid",
                        format!("RADIUS/DIAMETER value must be positive, got {value}"),
                    ));
                }
                constraints.push(if relation.kind == SketchConstraint::Radius {
                    Constraint::Radius {
                        radius: radial.radius,
                        value,
                    }
                } else {
                    Constraint::Diameter {
                        radius: radial.radius,
                        value,
                    }
                });
            }
            SketchConstraint::HorizontalDistance | SketchConstraint::VerticalDistance => {
                let line = slots(relation.entities[0])?;
                let value = relation.value.ok_or_else(|| {
                    invalid(
                        "constraint.value_invalid",
                        "HDIST/VDIST relation has no driving value",
                    )
                })?;
                if !(value.is_finite() && value > 0.0) {
                    return Err(invalid(
                        "constraint.value_invalid",
                        format!("HDIST/VDIST value must be positive, got {value}"),
                    ));
                }
                let axis = usize::from(relation.kind == SketchConstraint::VerticalDistance);
                let current = points[line.end][axis] - points[line.start][axis];
                let signed = if current < 0.0 { -value } else { value };
                constraints.push(Constraint::AxisDistance {
                    a: line.start,
                    b: line.end,
                    axis,
                    value: signed,
                });
            }
            SketchConstraint::CoordinateXPoint | SketchConstraint::CoordinateYPoint => {
                let point = point_slots(relation.entities[0])?;
                let value = relation.value.ok_or_else(|| {
                    invalid(
                        "constraint.value_invalid",
                        "POINT COORD relation has no driving value",
                    )
                })?;
                if !value.is_finite() {
                    return Err(invalid(
                        "constraint.coordinate_invalid",
                        format!("COORD value must be finite, got {value}"),
                    ));
                }
                constraints.push(Constraint::Coordinate {
                    point: point.point,
                    axis: usize::from(relation.kind == SketchConstraint::CoordinateYPoint),
                    value,
                });
            }
            SketchConstraint::CoordinateX
            | SketchConstraint::CoordinateY
            | SketchConstraint::CoordinateXEnd
            | SketchConstraint::CoordinateYEnd => {
                let line = slots(relation.entities[0])?;
                let value = relation.value.ok_or_else(|| {
                    invalid(
                        "constraint.value_invalid",
                        "COORD relation has no driving value",
                    )
                })?;
                if !value.is_finite() {
                    return Err(invalid(
                        "constraint.coordinate_invalid",
                        format!("COORD value must be finite, got {value}"),
                    ));
                }
                let endpoint = matches!(
                    relation.kind,
                    SketchConstraint::CoordinateXEnd | SketchConstraint::CoordinateYEnd
                );
                let axis = usize::from(matches!(
                    relation.kind,
                    SketchConstraint::CoordinateY | SketchConstraint::CoordinateYEnd
                ));
                constraints.push(Constraint::Coordinate {
                    point: if endpoint { line.end } else { line.start },
                    axis,
                    value,
                });
            }
            SketchConstraint::Angle => {
                let first = slots(relation.entities[0])?;
                let second = slots(relation.entities[1])?;
                let degrees = relation.value.ok_or_else(|| {
                    invalid(
                        "constraint.angle_missing",
                        "ANGULAR relation has no driving angle",
                    )
                })?;
                if !(degrees.is_finite() && degrees > 0.0 && degrees < 180.0) {
                    return Err(invalid(
                        "constraint.angle_invalid",
                        format!("ANGULAR value must be in (0, 180) degrees, got {degrees}"),
                    ));
                }
                constraints.push(Constraint::Angle {
                    a1: first.start,
                    b1: first.end,
                    a2: second.start,
                    b2: second.end,
                    value: degrees.to_radians(),
                });
            }
        }
    }
    Ok(constraints)
}

fn line_length(entity: &DbEntity) -> Option<f64> {
    let SemanticGeometry::Line { start, end } = &entity.geometry else {
        return None;
    };
    let value = (end.x - start.x).hypot(end.y - start.y);
    (value.is_finite() && value > 0.0).then_some(value)
}

fn nearest_endpoints(
    points: &[[f64; 2]],
    first: &SelectedLine,
    second: &SelectedLine,
) -> (usize, usize) {
    let mut best = (first.start, second.start);
    let mut best_distance = distance(points[first.start], points[second.start]);
    for (left, right) in [
        (first.start, second.end),
        (first.end, second.start),
        (first.end, second.end),
    ] {
        let candidate = distance(points[left], points[right]);
        if candidate < best_distance {
            best_distance = candidate;
            best = (left, right);
        }
    }
    best
}

fn distance(a: [f64; 2], b: [f64; 2]) -> f64 {
    (b[0] - a[0]).hypot(b[1] - a[1])
}

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

/// Encode the session relation set for `tables/constraints.json`.
pub(crate) fn relations_to_table(
    relations: &[ConstraintRelation],
) -> Result<cad_domain::constraint::ConstraintTable, String> {
    let rows = relations
        .iter()
        .map(|relation| cad_domain::constraint::ConstraintRow {
            kind: match relation.kind {
                SketchConstraint::Coincident => cad_domain::constraint::ConstraintKind::Coincident,
                SketchConstraint::Horizontal => cad_domain::constraint::ConstraintKind::Horizontal,
                SketchConstraint::Vertical => cad_domain::constraint::ConstraintKind::Vertical,
                SketchConstraint::Parallel => cad_domain::constraint::ConstraintKind::Parallel,
                SketchConstraint::Perpendicular => {
                    cad_domain::constraint::ConstraintKind::Perpendicular
                }
                SketchConstraint::Equal => cad_domain::constraint::ConstraintKind::Equal,
                SketchConstraint::Length => cad_domain::constraint::ConstraintKind::Length,
                SketchConstraint::Angle => cad_domain::constraint::ConstraintKind::Angular,
                SketchConstraint::Radius => cad_domain::constraint::ConstraintKind::Radius,
                SketchConstraint::Diameter => cad_domain::constraint::ConstraintKind::Diameter,
                SketchConstraint::HorizontalDistance => {
                    cad_domain::constraint::ConstraintKind::HorizontalDistance
                }
                SketchConstraint::VerticalDistance => {
                    cad_domain::constraint::ConstraintKind::VerticalDistance
                }
                SketchConstraint::CoordinateX => {
                    cad_domain::constraint::ConstraintKind::CoordinateX
                }
                SketchConstraint::CoordinateY => {
                    cad_domain::constraint::ConstraintKind::CoordinateY
                }
                SketchConstraint::CoordinateXEnd => {
                    cad_domain::constraint::ConstraintKind::CoordinateXEnd
                }
                SketchConstraint::CoordinateYEnd => {
                    cad_domain::constraint::ConstraintKind::CoordinateYEnd
                }
                SketchConstraint::CoordinateXPoint => {
                    cad_domain::constraint::ConstraintKind::CoordinateXPoint
                }
                SketchConstraint::CoordinateYPoint => {
                    cad_domain::constraint::ConstraintKind::CoordinateYPoint
                }
            },
            entities: relation.entities.iter().map(|id| id.0).collect(),
            value: relation.value,
        })
        .collect();
    cad_domain::constraint::ConstraintTable::from_rows(rows)
}

/// Decode `tables/constraints.json` into session relations.
pub(crate) fn relations_from_table(
    table: &cad_domain::constraint::ConstraintTable,
) -> Vec<ConstraintRelation> {
    table
        .rows()
        .iter()
        .map(|row| ConstraintRelation {
            kind: match row.kind {
                cad_domain::constraint::ConstraintKind::Coincident => SketchConstraint::Coincident,
                cad_domain::constraint::ConstraintKind::Horizontal => SketchConstraint::Horizontal,
                cad_domain::constraint::ConstraintKind::Vertical => SketchConstraint::Vertical,
                cad_domain::constraint::ConstraintKind::Parallel => SketchConstraint::Parallel,
                cad_domain::constraint::ConstraintKind::Perpendicular => {
                    SketchConstraint::Perpendicular
                }
                cad_domain::constraint::ConstraintKind::Equal => SketchConstraint::Equal,
                cad_domain::constraint::ConstraintKind::Length => SketchConstraint::Length,
                cad_domain::constraint::ConstraintKind::Angular => SketchConstraint::Angle,
                cad_domain::constraint::ConstraintKind::Radius => SketchConstraint::Radius,
                cad_domain::constraint::ConstraintKind::Diameter => SketchConstraint::Diameter,
                cad_domain::constraint::ConstraintKind::HorizontalDistance => {
                    SketchConstraint::HorizontalDistance
                }
                cad_domain::constraint::ConstraintKind::VerticalDistance => {
                    SketchConstraint::VerticalDistance
                }
                cad_domain::constraint::ConstraintKind::CoordinateX => {
                    SketchConstraint::CoordinateX
                }
                cad_domain::constraint::ConstraintKind::CoordinateY => {
                    SketchConstraint::CoordinateY
                }
                cad_domain::constraint::ConstraintKind::CoordinateXEnd => {
                    SketchConstraint::CoordinateXEnd
                }
                cad_domain::constraint::ConstraintKind::CoordinateYEnd => {
                    SketchConstraint::CoordinateYEnd
                }
                cad_domain::constraint::ConstraintKind::CoordinateXPoint => {
                    SketchConstraint::CoordinateXPoint
                }
                cad_domain::constraint::ConstraintKind::CoordinateYPoint => {
                    SketchConstraint::CoordinateYPoint
                }
            },
            entities: row.entities.iter().map(|id| EntityId(*id)).collect(),
            value: row.value,
        })
        .collect()
}

/// Apply an imported constraint graph to a freshly built database.
///
/// The source geometry should already satisfy its driving constraints, but the
/// solver is authoritative: the returned database carries the re-solved lines
/// and radii. A conflict is a named refusal, so the caller can report it and
/// skip the graph instead of publishing geometry that disagrees with the saved
/// values.
pub(crate) fn solve_imported_relations(
    relations: &[ConstraintRelation],
    database: &DrawingDatabase,
) -> CadResult<DrawingDatabase> {
    let mut ids: Vec<EntityId> = Vec::new();
    for relation in relations {
        for id in &relation.entities {
            if !ids.contains(id) {
                ids.push(*id);
            }
        }
    }
    let model = build_model(database, &ids)?;
    let constraints = relation_constraints(relations, &model)?;
    let solution = cad_constraint::solve_with_radii(
        &model.points,
        &model.radii,
        &constraints,
        SolveOptions::default(),
    )
    .map_err(|error| invalid("constraint.solve_invalid", format!("{error:?}")))?;
    if !matches!(
        solution.status,
        SolveStatus::Solved | SolveStatus::UnderConstrained
    ) {
        return Err(invalid(
            "constraint.conflict",
            format!(
                "imported constraint graph did not converge (residual {:.3e})",
                solution.residual
            ),
        ));
    }
    let mut candidate = database.clone();
    let transaction = crate::app_drawing::next_transaction_id();
    let mut staged = candidate.begin_drawing_transaction("import constraints", transaction)?;
    for line in &model.lines {
        let before = line.entity.clone();
        let SemanticGeometry::Line { start, end } = &before.geometry else {
            return Err(invalid("constraint.not_a_line", "line row changed"));
        };
        let mut after = before.clone();
        after.geometry = SemanticGeometry::Line {
            start: Point3 {
                x: solution.points[line.start][0],
                y: solution.points[line.start][1],
                z: start.z,
            },
            end: Point3 {
                x: solution.points[line.end][0],
                y: solution.points[line.end][1],
                z: end.z,
            },
        };
        staged.update_entity(after)?;
    }
    for radial in &model.radials {
        let before = radial.entity.clone();
        let radius = solution.radii[radial.radius];
        if !(radius.is_finite() && radius > 0.0) {
            return Err(invalid(
                "constraint.radius_invalid",
                "solved radius is invalid",
            ));
        }
        let center = Point3 {
            x: solution.points[radial.center][0],
            y: solution.points[radial.center][1],
            z: match &before.geometry {
                SemanticGeometry::Circle { center, .. } | SemanticGeometry::Arc { center, .. } => {
                    center.z
                }
                _ => 0.0,
            },
        };
        let mut after = before.clone();
        after.geometry = match &before.geometry {
            SemanticGeometry::Circle { normal, .. } => SemanticGeometry::Circle {
                center,
                normal: *normal,
                radius,
            },
            SemanticGeometry::Arc {
                normal,
                start,
                sweep,
                ..
            } => SemanticGeometry::Arc {
                center,
                normal: *normal,
                radius,
                start: *start,
                sweep: *sweep,
            },
            _ => {
                return Err(invalid(
                    "constraint.not_a_line_or_circle",
                    "radial row changed",
                ))
            }
        };
        staged.update_entity(after)?;
    }
    staged.commit()?;
    Ok(candidate)
}

/// Solve the loaded graph and return the remaining RMS residual. A non-finite
/// or conflicting graph is a named load refusal, never a silently unsolved
/// document.
pub(crate) fn loaded_constraint_residual(
    relations: &[ConstraintRelation],
    drawing: &DrawingDatabase,
) -> CadResult<f64> {
    if relations.is_empty() {
        return Ok(0.0);
    }
    let mut ids: Vec<EntityId> = Vec::new();
    for relation in relations {
        for id in &relation.entities {
            if !ids.contains(id) {
                ids.push(*id);
            }
        }
    }
    let model = build_model(drawing, &ids)
        .map_err(|error| CadError::Unsupported(format!("constraint.orphan: {error}")))?;
    let constraints = relation_constraints(relations, &model)?;
    let solution = cad_constraint::solve_with_radii(
        &model.points,
        &model.radii,
        &constraints,
        SolveOptions::default(),
    )
    .map_err(|error| CadError::Unsupported(format!("constraint.load: {error:?}")))?;
    if matches!(
        solution.status,
        SolveStatus::Conflict | SolveStatus::NotConverged
    ) {
        return Err(CadError::Unsupported(format!(
            "constraint.conflict_on_load: residual {:.3e}",
            solution.residual
        )));
    }
    Ok(solution.residual)
}
