//! `MIRRORCOMPONENT <X|Y|Z> [<offset>]`: copy-type mirror of the selected
//! top-level model-space INSERT components across the world plane
//! `x`/`y`/`z = offset` (offset default `0`, the plane through the origin).
//!
//! Every selected component keeps its source row and gets one fresh model-space
//! INSERT copy with the same block definition and attribute values. The copy's
//! placement is `M · source.transform`, where `M = T(2k · axis) · R(axis)` is
//! the reflection across `axis = k` (a normal 4x4 matrix with determinant < 0).
//! All copies commit in one transaction / one undo step. This build creates no
//! derived part file or feature-history row; rendering and mating behavior of a
//! reflected component placement beyond the stored INSERT transform is not
//! verified here.

use crate::*;
use cad_domain::{Point3, SemanticGeometry, SpaceId, Transform3};
use cad_history::{drawing_patch, DrawingUndoRecord};

impl Application {
    fn mirror_component_sources(
        &self,
        document_id: DocumentId,
        session: &SessionState,
    ) -> CadResult<Vec<cad_db::DbEntity>> {
        let refs = session.selection.refs().to_vec();
        if refs.is_empty() {
            return Err(CadError::InvalidInput(
                "mirrorcomponent.selection: MIRRORCOMPONENT mirrors the selected components; \
                 select at least one component"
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
                    "mirrorcomponent.foreign_document: the selected component belongs to \
                     another document"
                        .into(),
                ));
            }
            if reference.sub_element.is_some() || !reference.instance.0.is_empty() {
                return Err(CadError::InvalidInput(
                    "mirrorcomponent.not_addressable: MIRRORCOMPONENT reads whole top-level \
                     components"
                        .into(),
                ));
            }
            if sources.iter().any(|source| source.id == reference.entity) {
                continue;
            }
            let entity = document.drawing.entity(reference.entity).ok_or_else(|| {
                CadError::InvalidInput(format!(
                    "mirrorcomponent.missing: entity {} does not exist",
                    reference.entity.0
                ))
            })?;
            if entity.space != SpaceId::Model
                || !matches!(entity.geometry, SemanticGeometry::Insert { .. })
            {
                return Err(CadError::InvalidInput(format!(
                    "mirrorcomponent.not_component: entity {} is not a component",
                    entity.id.0
                )));
            }
            sources.push(entity.clone());
        }
        Ok(sources)
    }

    /// `MIRRORCOMPONENT <X|Y|Z> [<offset>]`: reflect every selected top-level
    /// model-space INSERT component across the world plane `axis = offset`,
    /// keeping the sources and adding one mirrored copy of each in one
    /// transaction / one undo step.
    ///
    /// The reflection is `M = T(2k · axis) · R(axis)` for offset `k` (0 when
    /// omitted): a point `(x, y, z)` becomes `(2k - x, y, z)` for X,
    /// `(x, 2k - y, z)` for Y and `(x, y, 2k - z)` for Z. Each copy keeps the
    /// source block and attribute values and stores `M · source.transform` as
    /// its INSERT placement (an ordinary 4x4 matrix with determinant < 0).
    pub(crate) fn mirror_components(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::MirrorComponent(input) = &command.payload else {
            return Err(CadError::InvalidInput(
                "mirrorcomponent.argument: MIRRORCOMPONENT takes X, Y or Z and an optional \
                 plane offset"
                    .into(),
            ));
        };
        let offset = input.offset.unwrap_or(0.0);
        if !offset.is_finite() {
            return Err(CadError::InvalidInput(
                "mirrorcomponent.offset: the mirror plane offset must be finite".into(),
            ));
        }
        let document_id = command.document;
        let sources = self.mirror_component_sources(document_id, session)?;

        // The plane is `axis = offset`: reflect first, then translate by
        // `2 * offset` along the axis so every point of the plane stays fixed.
        let reflection = Transform3::reflection_axis(input.plane);
        let plane_transform = if offset == 0.0 {
            reflection
        } else {
            let mut shift = [0.0_f64; 3];
            shift[input.plane.component()] = 2.0 * offset;
            if !shift.iter().all(|value| value.is_finite()) {
                return Err(CadError::InvalidInput(
                    "mirrorcomponent.offset: the mirror plane offset must be finite".into(),
                ));
            }
            Transform3::translation(Point3 {
                x: shift[0],
                y: shift[1],
                z: shift[2],
            })
            .matrix_mul(&reflection)
        };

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
        let mut copies: Vec<(EntityId, cad_db::DbEntity)> = Vec::with_capacity(sources.len());
        for (index, source) in sources.iter().enumerate() {
            let SemanticGeometry::Insert {
                block,
                transform,
                attributes,
            } = &source.geometry
            else {
                return Err(CadError::Invariant(
                    "mirrorcomponent: validated source is not an INSERT".into(),
                ));
            };
            let placed = plane_transform.matrix_mul(transform);
            if !placed
                .matrix
                .iter()
                .flatten()
                .all(|value| value.is_finite())
            {
                return Err(CadError::InvalidInput(format!(
                    "mirrorcomponent.transform: the mirrored placement for entity {} is not \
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
        }

        let label = "mirror components";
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

        Ok(CommandOutcome {
            objects: copies.iter().map(|(id, _)| ObjectId(id.0)).collect(),
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "mirrorcomponent.applied".into(),
                message: format!(
                    "MIRRORCOMPONENT {}: mirrored {} component(s) across the world plane {} = {} \
                     (copies kept)",
                    input.plane.token(),
                    copies.len(),
                    input.plane.token(),
                    offset
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
