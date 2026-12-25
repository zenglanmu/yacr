//! Bounded assembly commands: component insert and component-origin mates.
//!
//! Components are ordinary block references, so INSERTCOMPONENT reuses the
//! existing block-table read and INSERT path. MATE solves the selected pair in
//! one transaction and then records the session mate (persisted at the snapshot
//! boundary).

use crate::assembly::{has_mate, AssemblyMate, AssemblyMateSpec};
use crate::*;
use cad_domain::assembly::MateKind;
use cad_domain::{Point3, SelectionRef, SemanticGeometry, SpaceId, Transform3, WorldAxis};
use cad_history::{drawing_patch, DrawingUndoRecord};

/// Validate the mode-specific arguments of one `COMPONENTPATTERN` payload.
///
/// Linear offsets must be finite and non-zero; circular sweeps must be finite,
/// non-zero and at most 360 degrees in magnitude, with a finite rotation
/// center. The command layer owns the selection and transaction rules.
fn validate_component_pattern_mode(mode: &ComponentPatternMode) -> CadResult<()> {
    match mode {
        ComponentPatternMode::Linear { offset } => {
            if !offset.x.is_finite() || !offset.y.is_finite() || !offset.z.is_finite() {
                return Err(CadError::InvalidInput(
                    "componentpattern.offset: the COMPONENTPATTERN offset must be finite".into(),
                ));
            }
            if offset.x == 0.0 && offset.y == 0.0 && offset.z == 0.0 {
                return Err(CadError::InvalidInput(
                    "componentpattern.offset: the COMPONENTPATTERN offset vector must be non-zero"
                        .into(),
                ));
            }
        }
        ComponentPatternMode::Circular { angle_deg, center } => {
            if !angle_deg.is_finite() || *angle_deg == 0.0 || angle_deg.abs() > 360.0 {
                return Err(CadError::InvalidInput(
                    "componentpattern.angle: the COMPONENTPATTERN angle must be finite, non-zero \
                     and at most 360 degrees in magnitude"
                        .into(),
                ));
            }
            if !center.x.is_finite() || !center.y.is_finite() || !center.z.is_finite() {
                return Err(CadError::InvalidInput(
                    "componentpattern.center: the COMPONENTPATTERN rotation center must be finite"
                        .into(),
                ));
            }
        }
    }
    Ok(())
}

/// SolidWorks equal spacing: a full turn divides by the instance count (the
/// source is one of the equally spaced instances); a partial sweep divides by
/// `count - 1` so the source and the last copy sit at the two sweep ends.
fn component_pattern_spacing_deg(count: usize, angle_deg: f64) -> f64 {
    if (angle_deg.abs() - 360.0).abs() <= 1e-9 {
        angle_deg / count as f64
    } else {
        angle_deg / (count - 1) as f64
    }
}

/// The world-space transform applied to copy `step` (`1..count`).
///
/// Linear steps translate by `step * offset`; circular steps rotate about the
/// world Z axis through the center by `step * spacing` degrees.
fn component_pattern_step_transform(
    count: usize,
    mode: &ComponentPatternMode,
    step: usize,
) -> CadResult<Transform3> {
    match mode {
        ComponentPatternMode::Linear { offset } => {
            let step_value = step as f64;
            let delta = Point3 {
                x: offset.x * step_value,
                y: offset.y * step_value,
                z: offset.z * step_value,
            };
            if !delta.x.is_finite() || !delta.y.is_finite() || !delta.z.is_finite() {
                return Err(CadError::InvalidInput(format!(
                    "componentpattern.offset: offset step {step} is not finite"
                )));
            }
            Ok(Transform3::translation(delta))
        }
        ComponentPatternMode::Circular { angle_deg, center } => {
            let degrees = component_pattern_spacing_deg(count, *angle_deg) * step as f64;
            if !degrees.is_finite() {
                return Err(CadError::InvalidInput(format!(
                    "componentpattern.angle: rotation step {step} is not finite"
                )));
            }
            Ok(Transform3::rotation_axis(
                WorldAxis::Z,
                degrees.to_radians(),
                *center,
            ))
        }
    }
}

impl Application {
    pub(crate) fn insert_component(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let (name, insertion) = match &command.payload {
            CommandPayload::InsertComponent(component) => {
                (component.name.clone(), component.insertion)
            }
            CommandPayload::None => (
                None,
                cad_domain::Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                },
            ),
            _ => {
                return Err(CadError::InvalidInput(
                    "INSERTCOMPONENT needs an InsertComponent { name, insertion } payload".into(),
                ))
            }
        };
        let document = self
            .workspace
            .documents
            .get(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        let block = match name.as_deref() {
            Some(name) => document.drawing.block_by_name(name),
            None => document.drawing.blocks().next(),
        }
        .ok_or_else(|| {
            CadError::InvalidInput(
                "insertcomponent.no_block: the document has no such component block".into(),
            )
        })?;
        let block_name = document
            .drawing
            .block_name(block.id)
            .filter(|name| !name.trim().is_empty())
            .ok_or_else(|| {
                CadError::InvalidInput(
                    "insertcomponent.unnamed_block: the component block has no name".into(),
                )
            })?
            .to_string();
        let inner = Command {
            schema_version: command.schema_version,
            id: CommandId::InsertBlock,
            document: command.document,
            viewport: command.viewport,
            payload: CommandPayload::InsertBlock {
                insertion,
                name: block_name,
                scale: [1.0, 1.0, 1.0],
                rotation_deg: 0.0,
            },
        };
        self.insert_block(session, &inner)
    }

    /// Validate and deduplicate the selection of one `COMPONENTPATTERN`
    /// command: every selected reference must be a whole top-level model-space
    /// `INSERT` of this document.
    fn component_pattern_sources(
        &self,
        document_id: DocumentId,
        session: &SessionState,
    ) -> CadResult<Vec<cad_db::DbEntity>> {
        let refs = session.selection.refs().to_vec();
        if refs.is_empty() {
            return Err(CadError::InvalidInput(
                "componentpattern.selection: COMPONENTPATTERN needs at least one selected \
                 model-space INSERT component"
                    .into(),
            ));
        }
        let document = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        let mut sources: Vec<cad_db::DbEntity> = Vec::new();
        for reference in &refs {
            if reference.document != document_id {
                return Err(CadError::InvalidInput(
                    "componentpattern.not_component: a pattern target belongs to another \
                     document"
                        .into(),
                ));
            }
            if reference.sub_element.is_some() || !reference.instance.0.is_empty() {
                return Err(CadError::InvalidInput(
                    "componentpattern.not_component: select whole model-space INSERT components \
                     only (no sub-element or block-instance member)"
                        .into(),
                ));
            }
            if sources.iter().any(|source| source.id == reference.entity) {
                continue;
            }
            let entity = document.drawing.entity(reference.entity).ok_or_else(|| {
                CadError::InvalidInput(format!(
                    "componentpattern.not_component: entity {} does not exist",
                    reference.entity.0
                ))
            })?;
            if entity.space != SpaceId::Model
                || !matches!(entity.geometry, SemanticGeometry::Insert { .. })
            {
                return Err(CadError::InvalidInput(
                    "componentpattern.not_component: select model-space INSERT components only"
                        .into(),
                ));
            }
            sources.push(entity.clone());
        }
        Ok(sources)
    }

    /// `COMPONENTPATTERN LINEAR <count> <dx> <dy> <dz>` or
    /// `COMPONENTPATTERN CIRCULAR <count> <angle_deg> <cx> <cy> <cz>`: insert
    /// patterned copies of every selected model-space `INSERT` component.
    ///
    /// `count` is the total instance count including the retained source
    /// (`2..=64`). Linear copy `i` (`1..count`) gets
    /// `source.transform * translation(i * offset)`; circular copy `i` gets
    /// `rotation_axis(Z, i * spacing, center) * source.transform` (the world
    /// rotation applies after the source placement). A full turn
    /// (`|angle_deg| == 360`) spaces copies by `angle_deg / count`, any other
    /// sweep by `angle_deg / (count - 1)`. Every copy is a fresh model-space
    /// entity with the source's layer, block definition and attribute values,
    /// appended after the current model-space draw order. The source rows are
    /// retained; all copies commit in one transaction / one undo step. A
    /// selection containing anything but top-level model-space INSERTs, an
    /// out-of-range count, a non-finite/zero offset, a non-finite/zero/over-360
    /// angle, a non-finite center, or a produced count above
    /// [`crate::app_drawing::MAX_ARRAY_ENTITIES`] refuses the whole command
    /// before any write.
    pub(crate) fn component_pattern(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::ComponentPattern(input) = &command.payload else {
            return Err(CadError::InvalidInput(
                "componentpattern.payload: COMPONENTPATTERN needs a ComponentPatternInput \
                 { count, mode } payload"
                    .into(),
            ));
        };
        if !(2..=64).contains(&input.count) {
            return Err(CadError::InvalidInput(format!(
                "componentpattern.count: COMPONENTPATTERN count must be an integer 2..=64, got {}",
                input.count
            )));
        }
        validate_component_pattern_mode(&input.mode)?;
        let document_id = command.document;
        let sources = self.component_pattern_sources(document_id, session)?;

        let copies_per_source = input.count - 1;
        let produced = copies_per_source.saturating_mul(sources.len());
        if produced > crate::app_drawing::MAX_ARRAY_ENTITIES {
            return Err(CadError::InvalidInput(format!(
                "componentpattern.cap: COMPONENTPATTERN would produce {produced} copies; the cap \
                 is {}",
                crate::app_drawing::MAX_ARRAY_ENTITIES
            )));
        }

        let document = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        let mut candidate = document.drawing.as_ref().clone();
        let base_order = candidate
            .model_space()
            .iter()
            .map(|entity| entity.draw_order)
            .max()
            .map(|max| max.saturating_add(1))
            .unwrap_or(0);
        let mut copies: Vec<(EntityId, cad_db::DbEntity)> = Vec::with_capacity(produced);
        let mut index = 0usize;
        for step in 1..input.count {
            let step_transform = component_pattern_step_transform(input.count, &input.mode, step)?;
            for source in &sources {
                let SemanticGeometry::Insert {
                    block,
                    transform,
                    attributes,
                } = &source.geometry
                else {
                    return Err(CadError::Invariant(
                        "componentpattern: validated source is not an INSERT".into(),
                    ));
                };
                // Declared rules: linear steps compose the translation on the
                // right of the source placement (`source * T(step * offset)`);
                // circular steps compose the world Z rotation on the left
                // (`R(step * spacing, center) * source`).
                let placed = match &input.mode {
                    ComponentPatternMode::Linear { .. } => transform.matrix_mul(&step_transform),
                    ComponentPatternMode::Circular { .. } => step_transform.matrix_mul(transform),
                };
                if !placed
                    .matrix
                    .iter()
                    .flatten()
                    .all(|value| value.is_finite())
                {
                    return Err(CadError::InvalidInput(format!(
                        "componentpattern.transform: the pattern placement for entity {} is not \
                         finite",
                        source.id.0
                    )));
                }
                let new_id = candidate.allocate_entity_id();
                let copy = cad_db::DbEntity {
                    object: cad_db::DbObject {
                        id: ObjectId(new_id.0),
                        type_key: source.object.type_key.clone(),
                        revision: Revision(0),
                        source_handle: None,
                    },
                    id: new_id,
                    layer: source.layer,
                    space: source.space.clone(),
                    geometry: SemanticGeometry::Insert {
                        block: *block,
                        transform: placed,
                        attributes: attributes.clone(),
                    },
                    draw_order: base_order + index as i64,
                };
                copies.push((new_id, copy));
                index += 1;
            }
        }

        let label = "component pattern";
        let transaction = crate::app_drawing::next_transaction_id();
        let change_set = {
            let mut staged = candidate.begin_drawing_transaction(label, transaction)?;
            for (_, copy) in &copies {
                staged.insert_entity(copy.clone())?;
            }
            staged.commit()?
        };
        let patches = copies
            .iter()
            .map(|(id, copy)| drawing_patch(*id, None, Some(copy.clone())))
            .collect();
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord::entity_only(change_set.transaction, label, patches),
        )?;

        let message = match &input.mode {
            ComponentPatternMode::Linear { offset } => format!(
                "COMPONENTPATTERN LINEAR: {} source(s) retained; {} copies placed at offset \
                 ({}, {}, {}) x i, i = 1..{}",
                sources.len(),
                copies.len(),
                offset.x,
                offset.y,
                offset.z,
                copies_per_source
            ),
            ComponentPatternMode::Circular { angle_deg, center } => format!(
                "COMPONENTPATTERN CIRCULAR: {} source(s) retained; {} copies placed about world \
                 Z through ({}, {}, {}) by {} deg x i, i = 1..{}",
                sources.len(),
                copies.len(),
                center.x,
                center.y,
                center.z,
                angle_deg,
                copies_per_source
            ),
        };
        Ok(CommandOutcome {
            objects: copies.iter().map(|(id, _)| ObjectId(id.0)).collect(),
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "componentpattern.applied".into(),
                message,
            }],
            measurement: None,
            point_report: None,
        })
    }

    pub(crate) fn apply_mate(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let spec = match &command.payload {
            CommandPayload::Mate(spec) => *spec,
            CommandPayload::None => AssemblyMateSpec {
                kind: MateKind::Coincident,
                value: None,
            },
            _ => {
                return Err(CadError::InvalidInput(
                    "MATE needs an AssemblyMateSpec { kind, value } payload".into(),
                ))
            }
        };
        let kind = spec.kind;
        let value = match (kind, spec.value) {
            (MateKind::Distance, Some(value)) if value.is_finite() && value >= 0.0 => Some(value),
            (MateKind::Distance, _) => {
                return Err(CadError::InvalidInput(
                    "assembly.mate.invalid_value: a distance mate needs a finite, non-negative value"
                        .into(),
                ));
            }
            (MateKind::Angle, Some(value))
                if value.is_finite() && (0.0..=180.0).contains(&value) =>
            {
                Some(value)
            }
            (MateKind::Angle, _) => {
                return Err(CadError::InvalidInput(
                    "assembly.mate.invalid_value: an angle mate needs a finite value in [0, 180] degrees"
                        .into(),
                ));
            }
            (_, Some(_)) => {
                return Err(CadError::InvalidInput(
                    "assembly.mate.value: only distance and angle mates take a value".into(),
                ));
            }
            (_, None) => None,
        };
        let refs = session.selection.refs().to_vec();
        let mut selected: Vec<(cad_db::DbEntity, SelectionRef, Option<String>)> = Vec::new();
        {
            let document = self
                .workspace
                .documents
                .get(&command.document)
                .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
            for reference in refs {
                if reference.document != command.document {
                    return Err(CadError::InvalidInput(
                        "assembly.mate.foreign_document: a mate needs two elements of this document"
                            .into(),
                    ));
                }
                let key = match (&reference.sub_element, &reference.entity) {
                    (Some(sub), _) => Some(sub.source_key.clone()),
                    _ => None,
                };
                if selected
                    .iter()
                    .any(|(entity, _, existing)| entity.id == reference.entity && existing == &key)
                {
                    continue;
                }
                let entity = document
                    .drawing
                    .entity(reference.entity)
                    .ok_or_else(|| {
                        CadError::InvalidInput(format!(
                            "assembly.mate.missing: element {} does not exist",
                            reference.entity.0
                        ))
                    })?
                    .clone();
                if entity.space != SpaceId::Model {
                    return Err(CadError::InvalidInput(
                        "assembly.mate.not_component: MATE needs model-space components or body faces/edges"
                            .into(),
                    ));
                }
                match (&entity.geometry, &key) {
                    (SemanticGeometry::Insert { .. }, None) => {}
                    (SemanticGeometry::Body3d(_), Some(sub)) => {
                        if crate::assembly::canonical_sub_element(&entity, sub).is_none() {
                            return Err(CadError::InvalidInput(
                                "assembly.mate.unsupported_reference: the sub-element is not a planar face, a cylindrical face (concentric mates only) or a linear mesh edge"
                                    .into(),
                            ));
                        }
                    }
                    (SemanticGeometry::Insert { .. }, Some(_)) => {
                        return Err(CadError::InvalidInput(
                            "assembly.mate.sub_element: a block component reference has no face/edge sub-element"
                                .into(),
                        ));
                    }
                    (SemanticGeometry::Body3d(_), None) => {
                        if kind == MateKind::Concentric {
                            return Err(CadError::InvalidInput(
                                "assembly.mate.concentric_reference: a concentric mate needs two cylindrical face references"
                                    .into(),
                            ));
                        }
                        return Err(CadError::InvalidInput(
                            "assembly.mate.sub_element: select a face or edge of the body, not the whole body"
                                .into(),
                        ));
                    }
                    _ => {
                        return Err(CadError::InvalidInput(
                            "assembly.mate.not_component: MATE needs two INSERT components or two body faces/edges"
                                .into(),
                        ));
                    }
                }
                let key = match key {
                    Some(key) => Some(
                        crate::assembly::canonical_sub_element(&entity, &key).ok_or_else(|| {
                            CadError::InvalidInput(
                                "assembly.mate.unsupported_reference: the sub-element is not a planar face, a cylindrical face (concentric mates only) or a linear mesh edge"
                                    .into(),
                            )
                        })?,
                    ),
                    None => None,
                };
                selected.push((entity, reference, key));
            }
        }
        if selected.len() != 2 {
            return Err(CadError::InvalidInput(
                "assembly.mate.needs_two_components: select exactly two components, faces or edges"
                    .into(),
            ));
        }
        let sub_mode = selected[0].2.is_some();
        if selected[1].2.is_some() != sub_mode {
            return Err(CadError::InvalidInput(
                "assembly.mate.reference_mix: select either two whole components or two faces/edges"
                    .into(),
            ));
        }
        if sub_mode && kind == MateKind::Lock {
            return Err(CadError::InvalidInput(
                "assembly.mate.lock_reference: a lock mate applies to whole components only".into(),
            ));
        }
        if sub_mode && kind == MateKind::LockRotation {
            return Err(CadError::InvalidInput(
                "assembly.mate.lockrotation_origin_only: a lock-rotation mate applies to whole components only"
                    .into(),
            ));
        }
        if kind == MateKind::Concentric && !sub_mode {
            return Err(CadError::InvalidInput(
                "assembly.mate.concentric_reference: a concentric mate needs two cylindrical face references"
                    .into(),
            ));
        }
        let sub_elements: Vec<Option<String>> = if sub_mode {
            selected.iter().map(|(_, _, key)| key.clone()).collect()
        } else {
            Vec::new()
        };
        if sub_mode {
            if kind == MateKind::Distance {
                return Err(CadError::InvalidInput(
                    "assembly.mate.distance_origin_only: a distance mate is defined on whole components"
                        .into(),
                ));
            }
            let first_ref = selected[0]
                .2
                .as_deref()
                .and_then(|key| crate::assembly::resolve_mate_ref(&selected[0].0, key));
            let second_ref = selected[1]
                .2
                .as_deref()
                .and_then(|key| crate::assembly::resolve_mate_ref(&selected[1].0, key));
            let first_axis = matches!(first_ref, Some(crate::assembly::MateRef::Axis { .. }));
            let second_axis = matches!(second_ref, Some(crate::assembly::MateRef::Axis { .. }));
            if kind == MateKind::Concentric {
                if !(first_axis && second_axis) {
                    return Err(CadError::InvalidInput(
                        "assembly.mate.concentric_reference: a concentric mate needs two cylindrical face references"
                            .into(),
                    ));
                }
            } else {
                if first_axis || second_axis {
                    return Err(CadError::InvalidInput(
                        "assembly.mate.concentric_reference: a cylindrical face reference is only accepted by a concentric mate"
                            .into(),
                    ));
                }
                let same_kind = matches!(
                    (first_ref, second_ref),
                    (
                        Some(crate::assembly::MateRef::Face { .. }),
                        Some(crate::assembly::MateRef::Face { .. })
                    ) | (
                        Some(crate::assembly::MateRef::Edge { .. }),
                        Some(crate::assembly::MateRef::Edge { .. })
                    )
                );
                if !same_kind {
                    return Err(CadError::InvalidInput(
                        "assembly.mate.reference_mix: a face mate needs two faces and an edge mate two edges"
                            .into(),
                    ));
                }
            }
        }
        let (first, _, _) = &selected[0];
        let (second, second_ref, _) = &selected[1];
        let value = if kind == MateKind::LockRotation {
            let Some(degrees) = crate::assembly::lock_rotation_angle(first, second) else {
                return Err(CadError::InvalidInput(
                    "assembly.mate.lockrotation_angle: the components have no rotation placement"
                        .into(),
                ));
            };
            Some(degrees)
        } else {
            value
        };
        let already = has_mate(session, kind, value, first.id, second.id, &sub_elements);
        let mut relations = session.assembly_mates.clone();
        if !already {
            relations.push(AssemblyMate {
                kind,
                components: vec![first.id, second.id],
                value,
                sub_elements: sub_elements.clone(),
                flipped: false,
            });
        }
        let document = self
            .workspace
            .documents
            .get(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        let updated = crate::assembly::solved_mate_entities(&document.drawing, &relations)?;
        let mut outcome = if updated.is_empty() {
            CommandOutcome::none()
        } else {
            let mut candidate = document.drawing.as_ref().clone();
            let transaction = crate::app_drawing::next_transaction_id();
            let mut patches = Vec::with_capacity(updated.len());
            let mut objects = Vec::with_capacity(updated.len());
            {
                let mut staged =
                    candidate.begin_drawing_transaction("assembly mate", transaction)?;
                for after in updated {
                    let before = document.drawing.entity(after.id).cloned().ok_or_else(|| {
                        CadError::Invariant(format!(
                            "assembly.mate: component {} vanished",
                            after.id.0
                        ))
                    })?;
                    staged.update_entity(after.clone())?;
                    patches.push(drawing_patch(after.id, Some(before), Some(after.clone())));
                    objects.push(ObjectId(after.id.0));
                }
                let change_set = staged.commit()?;
                self.publish_candidate(
                    command.document,
                    candidate,
                    DrawingUndoRecord::entity_only(transaction, "assembly mate", patches),
                )?;
                CommandOutcome {
                    objects,
                    changes: Some(Arc::new(change_set)),
                    diagnostics: Vec::new(),
                    measurement: None,
                    point_report: None,
                }
            }
        };
        session.assembly_mates = relations;
        let _ = second_ref;
        outcome.diagnostics.push(Diagnostic {
            object: None,
            code: "assembly.mate.applied".into(),
            message: format!(
                "{} mate recorded between components {} and {} ({} session mate(s))",
                kind.token().to_ascii_uppercase(),
                first.id.0,
                second.id.0,
                session.assembly_mates.len()
            ),
        });
        Ok(outcome)
    }
}

impl Application {
    /// `REPLACECOMPONENT <name>`: retarget every selected component `INSERT` to
    /// the named block definition.
    ///
    /// The selection must be whole model-space `INSERT` components (repeated refs
    /// are deduplicated); a sub-element, a non-`INSERT`, a non-model-space entity
    /// or an empty selection is refused by name before anything is staged. Each
    /// changed reference keeps its id, layer, space, draw-order, object metadata,
    /// transform and attribute values — only the block id changes. One
    /// transaction / one `ChangeSet` / one entity-only undo step covers every
    /// changed row; a selection whose components already use the block writes
    /// nothing.
    pub(crate) fn replace_component(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let name = match &command.payload {
            CommandPayload::ReplaceComponent(input) => input.name.trim().to_string(),
            CommandPayload::None => String::new(),
            _ => {
                return Err(CadError::InvalidInput(
                    "REPLACECOMPONENT needs a ReplaceComponent { name } payload".into(),
                ))
            }
        };
        if name.is_empty() || name.len() > 128 || name.chars().any(char::is_control) {
            return Err(CadError::InvalidInput(
                "assembly.replace.name: the block name must be non-empty, at most 128 bytes and free of control characters"
                    .into(),
            ));
        }
        let refs = session.selection.refs().to_vec();
        if refs.is_empty() {
            return Err(CadError::InvalidInput(
                "assembly.replace.selection: REPLACECOMPONENT needs at least one selected component"
                    .into(),
            ));
        }
        let document = self
            .workspace
            .documents
            .get(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        let resolved_id = document
            .drawing
            .block_by_name(&name)
            .ok_or_else(|| {
                CadError::InvalidInput(format!(
                    "assembly.replace.unknown_block: no block named `{name}`"
                ))
            })?
            .id;
        let stored_name = document
            .drawing
            .block_name(resolved_id)
            .filter(|stored| !stored.trim().is_empty())
            .ok_or_else(|| {
                CadError::InvalidInput(
                    "assembly.replace.unnamed_block: the resolved block has no name".into(),
                )
            })?
            .to_string();
        // Validate and deduplicate the selection before staging anything.
        let mut targets: Vec<EntityId> = Vec::new();
        for reference in &refs {
            if targets.contains(&reference.entity) {
                continue;
            }
            if reference.sub_element.is_some() {
                return Err(CadError::InvalidInput(
                    "assembly.replace.not_component: a component is a whole INSERT, not a face/edge sub-element"
                        .into(),
                ));
            }
            let entity = document.drawing.entity(reference.entity);
            let is_component = reference.document == command.document
                && entity.is_some_and(|entity| {
                    entity.space == SpaceId::Model
                        && matches!(entity.geometry, SemanticGeometry::Insert { .. })
                });
            if !is_component {
                return Err(CadError::InvalidInput(
                    "assembly.replace.not_component: select model-space INSERT components only"
                        .into(),
                ));
            }
            targets.push(reference.entity);
        }
        // Only references pointing at another block change; the rest are left
        // exactly as they are.
        let mut changed: Vec<(cad_db::DbEntity, cad_db::DbEntity)> = Vec::new();
        for id in &targets {
            let before = document
                .drawing
                .entity(*id)
                .cloned()
                .ok_or_else(|| CadError::Invariant(format!("component {} vanished", id.0)))?;
            let SemanticGeometry::Insert {
                block,
                transform,
                attributes,
            } = &before.geometry
            else {
                continue;
            };
            if *block == resolved_id {
                continue;
            }
            let after = cad_db::DbEntity {
                geometry: SemanticGeometry::Insert {
                    block: resolved_id,
                    transform: *transform,
                    attributes: attributes.clone(),
                },
                ..before.clone()
            };
            changed.push((before, after));
        }
        if changed.is_empty() {
            return Ok(crate::app_layout::paper_writes::unchanged_outcome(
                "assembly.replace.unchanged",
                format!("REPLACECOMPONENT: all selected components already use {stored_name}"),
            ));
        }
        let transaction = crate::app_drawing::next_transaction_id();
        let mut candidate = document.drawing.as_ref().clone();
        let change_set = {
            let mut staged =
                candidate.begin_drawing_transaction("replace component", transaction)?;
            for (_, after) in &changed {
                staged.update_entity(after.clone())?;
            }
            staged.commit()?
        };
        let mut patches = Vec::with_capacity(changed.len());
        let mut objects = Vec::with_capacity(changed.len());
        for (before, after) in &changed {
            patches.push(drawing_patch(
                after.id,
                Some(before.clone()),
                Some(after.clone()),
            ));
            objects.push(ObjectId(after.id.0));
        }
        self.publish_candidate(
            command.document,
            candidate,
            DrawingUndoRecord::entity_only(transaction, "replace component", patches),
        )?;
        Ok(CommandOutcome {
            objects,
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "assembly.replace.applied".into(),
                message: format!(
                    "REPLACECOMPONENT retargeted {} component(s) to block `{stored_name}`",
                    changed.len()
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}

impl Application {
    /// `MATEFLIP`: flip the alignment of the last flippable session mate.
    ///
    /// Payload-free. The last row of `session.assembly_mates` must be an
    /// origin or face/edge `PARALLEL`, a face/edge `COINCIDENT`, or a
    /// cylindrical-face `CONCENTRIC`; origin `COINCIDENT`, `DISTANCE`, `ANGLE`,
    /// `PERPENDICULAR`, `LOCK` and `LOCKROTATION` are refused by kind token
    /// (`mateflip.unsupported_kind`).
    /// The toggled `flipped` flag stays in the session mate table (the next
    /// save writes it); every mate is re-solved and the geometry change commits
    /// as one transaction / one undo step. Matching `MATE`/`DELMATE`, the
    /// session mate metadata is not part of the undo record: undo restores the
    /// geometry, not the mate list or its flag.
    pub(crate) fn flip_last_mate(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        if !matches!(command.payload, CommandPayload::None) {
            return Err(CadError::InvalidInput(
                "mateflip.takes_no_argument: MATEFLIP flips the last mate and takes no argument"
                    .into(),
            ));
        }
        let Some(last) = session.assembly_mates.last() else {
            return Err(CadError::InvalidInput(
                "mateflip.no_mate: there is no session mate to flip".into(),
            ));
        };
        let flippable = matches!(
            (last.kind, last.sub_elements.len()),
            (MateKind::Parallel, _) | (MateKind::Coincident, 2) | (MateKind::Concentric, 2)
        );
        if !flippable {
            return Err(CadError::InvalidInput(format!(
                "mateflip.unsupported_kind: {} has no flip alignment",
                last.kind.token()
            )));
        }
        let mut relations = session.assembly_mates.clone();
        let last_index = relations.len() - 1;
        relations[last_index].flipped = !relations[last_index].flipped;
        let flipped = relations[last_index].flipped;
        let kind = relations[last_index].kind;
        let first_id = relations[last_index]
            .components
            .first()
            .map(|id| id.0)
            .unwrap_or_default();
        let second_id = relations[last_index]
            .components
            .get(1)
            .map(|id| id.0)
            .unwrap_or_default();
        let document = self
            .workspace
            .documents
            .get(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        let updated = crate::assembly::solved_mate_entities(&document.drawing, &relations)?;
        let mut outcome = if updated.is_empty() {
            CommandOutcome::none()
        } else {
            let mut candidate = document.drawing.as_ref().clone();
            let transaction = crate::app_drawing::next_transaction_id();
            let mut patches = Vec::with_capacity(updated.len());
            let mut objects = Vec::with_capacity(updated.len());
            {
                let mut staged =
                    candidate.begin_drawing_transaction("flip mate alignment", transaction)?;
                for after in updated {
                    let before = document.drawing.entity(after.id).cloned().ok_or_else(|| {
                        CadError::Invariant(format!("mateflip: component {} vanished", after.id.0))
                    })?;
                    staged.update_entity(after.clone())?;
                    patches.push(drawing_patch(after.id, Some(before), Some(after.clone())));
                    objects.push(ObjectId(after.id.0));
                }
                let change_set = staged.commit()?;
                self.publish_candidate(
                    command.document,
                    candidate,
                    DrawingUndoRecord::entity_only(transaction, "flip mate alignment", patches),
                )?;
                CommandOutcome {
                    objects,
                    changes: Some(Arc::new(change_set)),
                    diagnostics: Vec::new(),
                    measurement: None,
                    point_report: None,
                }
            }
        };
        session.assembly_mates = relations;
        outcome.diagnostics.push(Diagnostic {
            object: None,
            code: "mateflip.applied".into(),
            message: format!(
                "MATEFLIP set the last mate ({} between components {} and {}) to flipped={} ({} session mate(s))",
                kind.token(),
                first_id,
                second_id,
                flipped,
                session.assembly_mates.len()
            ),
        });
        Ok(outcome)
    }

    /// `DELMATE`: drop every mate that names a selected component.
    ///
    /// Session metadata only: placements are not moved back, no revision or
    /// history entry is written, and the next save persists the shorter table.
    pub(crate) fn delete_mates(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        if !matches!(command.payload, CommandPayload::None) {
            return Err(CadError::InvalidInput(
                "assembly.mate.delete_takes_no_argument: DELMATE uses the current selection".into(),
            ));
        }
        let refs = session.selection.refs().to_vec();
        if refs.is_empty() {
            return Err(CadError::InvalidInput(
                "assembly.mate.selection_required: DELMATE needs selected components".into(),
            ));
        }
        let targets: Vec<EntityId> = refs.iter().map(|reference| reference.entity).collect();
        let before = session.assembly_mates.len();
        session.assembly_mates.retain(|mate| {
            !mate
                .components
                .iter()
                .any(|component| targets.contains(component))
        });
        let removed = before - session.assembly_mates.len();
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes: None,
            diagnostics: vec![Diagnostic {
                object: None,
                code: "assembly.mate.deleted".into(),
                message: format!(
                    "DELMATE removed {removed} mate(s); {} remain, saved with the document",
                    session.assembly_mates.len()
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
