//! `FEATUREDELETE <order>`: remove one applied feature from the history.
//!
//! Deleting the target's base `EXTRUDE`, `REVOLVE`, `LOFT` or `SWEEP` removes the body
//! entity and every applied row for that target in one transaction. Deleting a downstream
//! `EXTRUDECUT`/`SHELL` row rebuilds the remaining chain on the same body and
//! replaces it in place, so the geometry matches a history that never ran the
//! deleted row.
//!
//! The history rows are session metadata (like `FEATURESUPPRESS`/`ROLLBACK`):
//! the entity half is one undo step, but undo restores only the body geometry —
//! the removed rows stay removed. Every refusal (missing row/target, a non-body
//! target, an unknown operation, or a missing solid modeler) happens before a
//! transaction, leaving the document, revision and undo stack unchanged.

use crate::app_drawing::next_transaction_id;
use crate::*;

use cad_db::DbEntity;
use cad_domain::{EntityId, ObjectId, SemanticGeometry};
use cad_history::{drawing_patch, drawing_patch_deleted, DrawingUndoRecord};

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

impl Application {
    pub(crate) fn feature_delete(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::FeatureDelete(input) => *input,
            _ => {
                return Err(invalid(
                    "feature.delete_payload",
                    "FEATUREDELETE takes a FeatureOrderInput { order } payload",
                ))
            }
        };
        let row = session
            .feature_history
            .iter()
            .find(|row| row.order == input.order)
            .cloned()
            .ok_or_else(|| {
                invalid(
                    "feature.delete_missing",
                    format!("there is no applied feature at order {}", input.order),
                )
            })?;
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        let target = drawing.entity(row.target).cloned().ok_or_else(|| {
            invalid(
                "feature.delete_missing",
                format!("the target body {} no longer exists", row.target.0),
            )
        })?;
        if !matches!(target.geometry, SemanticGeometry::Body3d(_)) {
            return Err(invalid(
                "feature.delete_not_body",
                format!(
                    "the target {} of order {} is not a body",
                    row.target.0, input.order
                ),
            ));
        }
        if matches!(
            row.operation,
            cad_db::FeatureOperation::Extrude
                | cad_db::FeatureOperation::Revolve
                | cad_db::FeatureOperation::Loft
                | cad_db::FeatureOperation::Sweep
        ) {
            return self.feature_delete_base(session, command, &drawing, &target, row.target);
        }
        if !matches!(
            row.operation,
            cad_db::FeatureOperation::BooleanSubtract | cad_db::FeatureOperation::Shell
        ) {
            return Err(CadError::Unsupported(format!(
                "feature.delete_unsupported: {} has no rebuild evaluator",
                row.operation.as_token()
            )));
        }
        let mut modified: Vec<crate::FeatureHistoryRow> = session
            .feature_history
            .iter()
            .filter(|stored| stored.order != input.order)
            .cloned()
            .collect();
        modified.sort_by_key(|stored| stored.order);
        let rebuilt = self.rebuild_feature_chain(
            document_id,
            row.target,
            &modified,
            None,
            None,
            session.generation,
        )?;
        let body = crate::app_drawing::solids::solid_body(
            rebuilt.brep,
            self.solid_tessellator.as_deref(),
        )?;
        let mut candidate = drawing;
        let before = candidate
            .entity(row.target)
            .cloned()
            .ok_or_else(|| invalid("feature.delete_missing", "the target body vanished"))?;
        let id = before.id;
        let mut after = before.clone();
        after.geometry = SemanticGeometry::Body3d(Box::new(body));
        let transaction = next_transaction_id();
        let change_set = {
            let mut staged = candidate.begin_drawing_transaction("feature delete", transaction)?;
            staged.update_entity(after.clone())?;
            staged.commit()?
        };
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord::entity_only(
                transaction,
                "feature delete",
                vec![drawing_patch(id, Some(before), Some(after))],
            ),
        )?;
        for (order, value) in rebuilt.values {
            if let Some(stored) = session
                .feature_history
                .iter_mut()
                .find(|stored| stored.order == order && stored.target == row.target)
            {
                stored.value = value;
            }
        }
        session
            .feature_history
            .retain(|stored| stored.order != input.order);
        Ok(CommandOutcome {
            objects: vec![ObjectId(id.0)],
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: Some(ObjectId(id.0)),
                code: "feature.deleted".into(),
                message: format!(
                    "FEATUREDELETE: removed {} order {} on target {} and rebuilt the remaining \
                     chain",
                    row.operation.as_token(),
                    row.order,
                    row.target.0
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// Delete the target's base extrude/revolve/loft/sweep: drop the body and every row
    /// for it.
    fn feature_delete_base(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        drawing: &cad_db::DrawingDatabase,
        target: &DbEntity,
        target_id: EntityId,
    ) -> CadResult<CommandOutcome> {
        let removed = session
            .feature_history
            .iter()
            .filter(|row| row.target == target_id)
            .count();
        let before_state = drawing.entity_display_state(target_id);
        let mut candidate = drawing.clone();
        let transaction = next_transaction_id();
        let change_set = {
            let mut staged = candidate.begin_drawing_transaction("feature delete", transaction)?;
            staged.delete_entity(target_id)?;
            staged.commit()?
        };
        self.publish_candidate(
            command.document,
            candidate,
            DrawingUndoRecord::entity_only(
                transaction,
                "feature delete",
                vec![drawing_patch_deleted(
                    target_id,
                    target.clone(),
                    before_state,
                )],
            ),
        )?;
        session
            .feature_history
            .retain(|row| row.target != target_id);
        Ok(CommandOutcome {
            objects: vec![ObjectId(target_id.0)],
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: Some(ObjectId(target_id.0)),
                code: "feature.deleted".into(),
                message: format!(
                    "FEATUREDELETE: removed body {} and {removed} applied history row(s); undo \
                     restores the body, not the rows",
                    target_id.0
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
