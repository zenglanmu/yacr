//! `COMPONENTPATTERN`: linear and circular component patterns of the selected
//! model-space INSERT components (split out of `app_assembly.rs` for the code
//! size gate).

use crate::*;
use cad_domain::{Point3, SemanticGeometry, SpaceId, Transform3, WorldAxis};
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
}
