//! `CONSTRUCTION`: toggle sketch construction geometry on the selected curves.
//!
//! The command writes **display/sketch metadata only**: each selected top-level
//! model-space 2D sketch curve or point entity gets
//! `render_attributes.construction = true|false`. Construction entities are
//! drawn dashed by the representation and skipped by feature profile/profile-path
//! builders; geometry, type, layer and the exact B-rep are untouched.
//!
//! The write is one `update_entity_display` batch, one revision and one undo
//! step; the history patches carry the whole before/after display state, so undo
//! restores the previous flags exactly.
//!
//! Toggle semantics: if **every** selected entity is currently construction, all
//! become ordinary (`false`); otherwise all become construction (`true`). A
//! mixed selection therefore becomes uniformly construction, and selecting it
//! again turns every member back to ordinary.
//!
//! Allowed geometry (the `SemanticGeometry` variants this build models as 2D
//! sketch curves/points): `Line`, `Circle`, `Arc`, `Ellipse`, `Spline`,
//! `Polyline` (both LWPOLYLINE and POLYLINE) and `Point`. Everything else
//! (`Insert`, `Text`, `Body3d`, dimensions, hatches, tables, …) is refused.
//!
//! Refusals: `construction.selection_required` (empty selection),
//! `construction.selection_changed` (stale/missing entity or a ref that belongs
//! to another document), `construction.not_addressable` (a block-instance member
//! or sub-element), `construction.unsupported_entity` (a non-model-space row or
//! a geometry type this command does not toggle).

use super::*;
use cad_db::EntityRenderAttributes;

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

/// Whether a geometry is one of the 2D sketch curves/points `CONSTRUCTION` toggles.
fn is_construction_geometry(geometry: &SemanticGeometry) -> bool {
    matches!(
        geometry,
        SemanticGeometry::Line { .. }
            | SemanticGeometry::Circle { .. }
            | SemanticGeometry::Arc { .. }
            | SemanticGeometry::Ellipse { .. }
            | SemanticGeometry::Spline { .. }
            | SemanticGeometry::Polyline { .. }
            | SemanticGeometry::Point(_)
    )
}

impl Application {
    /// `CONSTRUCTION`: toggle the construction flag on the selected sketch rows.
    pub(crate) fn construction_selected(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        if !matches!(&command.payload, CommandPayload::None) {
            return Err(invalid(
                "construction.requires_payload",
                "CONSTRUCTION takes no argument",
            ));
        }
        let references = session.selection.refs().to_vec();
        if references.is_empty() {
            return Err(invalid(
                "construction.selection_required",
                "select at least one sketch curve or point to toggle",
            ));
        }
        let document_id = command.document;
        let drawing = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .clone();

        // Preflight every ref: one bad ref refuses the whole command and writes
        // nothing. Duplicate refs are de-duplicated so a selection listing an
        // entity twice toggles it once.
        let mut selected: Vec<EntityId> = Vec::new();
        for reference in &references {
            if reference.document != document_id {
                return Err(invalid(
                    "construction.selection_changed",
                    format!(
                        "selection ref for entity {} belongs to another document",
                        reference.entity.0
                    ),
                ));
            }
            if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
                return Err(invalid(
                    "construction.not_addressable",
                    format!(
                        "block-instance members and sub-elements have no directly addressable \
                         entity identity (entity {})",
                        reference.entity.0
                    ),
                ));
            }
            if selected.contains(&reference.entity) {
                continue;
            }
            let entity = drawing.entity(reference.entity).ok_or_else(|| {
                invalid(
                    "construction.selection_changed",
                    format!(
                        "entity {} does not exist in this drawing",
                        reference.entity.0
                    ),
                )
            })?;
            if entity.space != SpaceId::Model {
                return Err(invalid(
                    "construction.unsupported_entity",
                    format!("entity {} is not in top-level model space", entity.id.0),
                ));
            }
            if !is_construction_geometry(&entity.geometry) {
                return Err(invalid(
                    "construction.unsupported_entity",
                    format!(
                        "entity {} is {}; CONSTRUCTION only toggles LINE/CIRCLE/ARC/ELLIPSE/\
                         SPLINE/LWPOLYLINE/POLYLINE/POINT entities",
                        entity.id.0, entity.object.type_key
                    ),
                ));
            }
            selected.push(reference.entity);
        }

        // Standard toggle: all-construction clears, anything else sets all.
        let target = !selected
            .iter()
            .all(|id| drawing.entity_render_attributes(*id).construction);

        let changed: Vec<EntityId> = selected
            .iter()
            .copied()
            .filter(|id| drawing.entity_render_attributes(*id).construction != target)
            .collect();
        if changed.is_empty() {
            return Ok(CommandOutcome {
                objects: Vec::new(),
                changes: None,
                diagnostics: vec![Diagnostic {
                    object: None,
                    code: "construction.unchanged".into(),
                    message: "CONSTRUCTION: the selected entities already hold this state".into(),
                }],
                measurement: None,
                point_report: None,
            });
        }

        let transaction = next_transaction_id();
        let mut candidate = drawing.as_ref().clone();
        let next: Vec<(EntityId, EntityRenderAttributes)> = changed
            .iter()
            .map(|id| {
                let mut attributes = candidate.entity_render_attributes(*id);
                attributes.construction = target;
                (*id, attributes)
            })
            .collect();
        let change_set = {
            let mut staged =
                candidate.begin_drawing_transaction("construction geometry", transaction)?;
            for (id, attributes) in next {
                staged.update_entity_display(id, attributes)?;
            }
            staged.commit()?
        };

        let patches: Vec<DrawingPatch> = changed
            .iter()
            .map(|id| DrawingPatch {
                id: *id,
                before: drawing.entity(*id).cloned(),
                after: candidate.entity(*id).cloned(),
                before_state: Some(drawing.entity_display_state(*id)),
                after_state: Some(candidate.entity_display_state(*id)),
            })
            .collect();
        let objects: Vec<ObjectId> = changed.iter().map(|id| ObjectId(id.0)).collect();
        let count = objects.len();
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: if target {
                    "mark construction geometry".into()
                } else {
                    "clear construction geometry".into()
                },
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
            objects,
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "construction.toggled".into(),
                message: if target {
                    format!("CONSTRUCTION: marked {count} entity/entities as construction geometry")
                } else {
                    format!(
                        "CONSTRUCTION: cleared the construction marker on {count} entity/entities"
                    )
                },
            }],
            measurement: None,
            point_report: None,
        })
    }
}
