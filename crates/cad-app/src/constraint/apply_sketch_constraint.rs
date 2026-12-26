#![allow(unused_imports, unused_macros)]
use super::*;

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
                     PERPENDICULAR/EQUAL/LENGTH/CONCENTRIC/TANGENT/MIDPOINT/SYMMETRIC/FIX/\
                     PIERCE \
                     argument",
                ))
            }
        };
        if matches!(kind, SketchConstraint::Radius | SketchConstraint::Diameter) {
            return Err(invalid(
                "constraint.radius_requires_value",
                "RADIUS/DIAMETER is a driving dimension: use DIMCONSTRAINT",
            ));
        }
        if kind == SketchConstraint::Distance {
            return Err(invalid(
                "constraint.distance_requires_value",
                "DISTANCE is a driving dimension: use DIMCONSTRAINT ALIGNED|DISTANCE <value>",
            ));
        }
        if kind == SketchConstraint::Concentric {
            return self.apply_concentric_constraint(session, command);
        }
        if kind == SketchConstraint::Tangent {
            return self.apply_tangent_constraint(session, command);
        }
        if kind == SketchConstraint::Midpoint {
            return self.apply_midpoint_constraint(session, command);
        }
        if kind == SketchConstraint::Symmetric {
            return self.apply_symmetric_constraint(session, command);
        }
        if kind == SketchConstraint::Fix {
            return self.apply_fix_constraint(session, command);
        }
        if kind == SketchConstraint::Pierce {
            return self.apply_pierce_constraint(session, command);
        }
        self.apply_sketch_constraint_with_value(session, command, kind, None, kind.token())
    }

    /// `GEOMCONSTRAINT CONCENTRIC` on exactly two CIRCLE/ARC rows.
    ///
    /// One persisted relation; the solver pins the two center points with the
    /// existing `Coincident` primitive, so no solver change is involved.
    fn apply_concentric_constraint(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let refs = session.selection.refs().to_vec();
        if refs.is_empty() {
            return Err(invalid(
                "constraint.selection_required",
                "CONCENTRIC needs two selected CIRCLE/ARC entities",
            ));
        }
        let selected = self.selection_radials(command.document, &refs)?;
        if selected.len() != 2 {
            return Err(invalid(
                "constraint.needs_two_circles",
                format!(
                    "CONCENTRIC needs exactly two CIRCLE/ARC entities, got {}",
                    selected.len()
                ),
            ));
        }
        let relation = ConstraintRelation {
            kind: SketchConstraint::Concentric,
            entities: vec![selected[0].id, selected[1].id],
            value: None,
            fixed: Vec::new(),
        };
        let mut relations = session.constraint_relations.clone();
        if !relations.contains(&relation) {
            relations.push(relation);
        }
        self.solve_relations(session, command, relations, "CONCENTRIC")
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
            CommandPayload::SketchDimension(crate::SketchDimensionKind::Distance, value) => (
                SketchConstraint::Distance,
                Some(*value),
                "DIMCONSTRAINT DISTANCE",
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
        if kind == SketchConstraint::Distance {
            return self.apply_point_distance_dimension(session, command, kind, requested, label);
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
            fixed: Vec::new(),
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
            fixed: Vec::new(),
        });
        self.solve_relations(session, command, relations, label)
    }

    /// `DIMCONSTRAINT ALIGNED|DISTANCE <value>`: the nearest endpoints of two
    /// LINEs (the COINCIDENT selection rule) or two POINT entities, driven to
    /// the requested distance.
    fn apply_point_distance_dimension(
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
                format!("{} needs a finite driving distance", kind.token()),
            )
        })?;
        if !(value.is_finite() && value > 0.0) {
            return Err(invalid(
                "constraint.value_invalid",
                format!("a driving distance must be finite and positive, got {value}"),
            ));
        }
        let refs = session.selection.refs().to_vec();
        if refs.is_empty() {
            return Err(invalid(
                "constraint.selection_required",
                format!("{} needs two selected LINE or POINT entities", kind.token()),
            ));
        }
        let selected = self.selection_line_or_point_entities(command.document, &refs)?;
        if selected.len() != 2 {
            return Err(invalid(
                "constraint.needs_two_entities",
                format!(
                    "{} needs exactly two LINE or POINT entities, got {}",
                    kind.token(),
                    selected.len()
                ),
            ));
        }
        let all_lines = selected
            .iter()
            .all(|entity| matches!(entity.geometry, SemanticGeometry::Line { .. }));
        let all_points = selected
            .iter()
            .all(|entity| matches!(entity.geometry, SemanticGeometry::Point(_)));
        // Two LINEs would need the driven endpoint pair persisted; a row names
        // only whole entities, so the nearest-endpoint choice is recomputed on
        // every solve (a coincidence is stable because the chosen pair stays at
        // distance 0, but a positive drive can hand "nearest" to another pair).
        // That needs a row-schema change, so LINE input is refused by name
        // instead of persisting a relation that drifts on reload.
        if all_lines {
            return Err(invalid(
                "constraint.aligned_line_endpoints_unsupported",
                format!(
                    "{} between two LINEs would need the chosen endpoint pair persisted; this \
                     relation row names whole entities only, so select two POINTs instead",
                    kind.token()
                ),
            ));
        }
        if !all_points {
            return Err(invalid(
                "constraint.needs_two_points",
                format!(
                    "{} needs exactly two POINT entities (mixed or non-POINT geometry is refused)",
                    kind.token()
                ),
            ));
        }
        let first = selected[0].id;
        let second = selected[1].id;
        let mut relations = session.constraint_relations.clone();
        // One aligned distance per unordered entity pair: re-dimensioning the
        // same pair replaces the value instead of adding a conflicting row.
        relations.retain(|relation| {
            !(relation.kind == SketchConstraint::Distance
                && relation.entities.len() == 2
                && relation.entities.contains(&first)
                && relation.entities.contains(&second))
        });
        relations.push(ConstraintRelation {
            kind,
            entities: vec![first, second],
            value: Some(value),
            fixed: Vec::new(),
        });
        self.solve_relations(session, command, relations, label)
    }

    /// Resolve selected refs into distinct model-space LINE/POINT rows.
    fn selection_line_or_point_entities(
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
        let mut entities: Vec<DbEntity> = Vec::new();
        for reference in refs {
            if reference.document != document {
                return Err(invalid(
                    "constraint.foreign_document",
                    "a constraint reference belongs to another document",
                ));
            }
            if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
                return Err(invalid(
                    "constraint.not_addressable",
                    "an aligned distance reads whole top-level LINE/POINT rows, not block members \
                     or sub-elements",
                ));
            }
            if entities.iter().any(|entity| entity.id == reference.entity) {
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
                SemanticGeometry::Line { .. } | SemanticGeometry::Point(_) => {
                    entities.push(entity.clone())
                }
                _ => {
                    return Err(invalid(
                        "constraint.not_a_line_or_point",
                        format!(
                            "entity {} is {}; an aligned distance needs a LINE or POINT",
                            entity.id.0,
                            crate::app_extrude::geometry_name(&entity.geometry)
                        ),
                    ))
                }
            }
        }
        Ok(entities)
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
            fixed: Vec::new(),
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
}
