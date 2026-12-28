//! `FEATUREREORDER <order> <new_order>`: swap two applied feature orders.
//!
//! Both rows must belong to the same target and neither may be the base
//! `EXTRUDE`/`REVOLVE`/`LOFT`/`SWEEP` (the base is the chain's anchor). The swapped history is replayed
//! from the base, the recomputed body replaces the target in one transaction,
//! and the remaining row values follow the rebuild. Reordering a row onto
//! itself is a named no-op with no revision or undo entry.
//!
//! The rows are session metadata: undo restores the rebuilt body geometry, but
//! the swapped order values stay swapped. Every refusal happens before a
//! transaction, so a missing row, a cross-target pair, a base row or a missing
//! solid modeler leaves the document, revision and undo stack unchanged.

use crate::app_drawing::next_transaction_id;
use crate::*;

use cad_domain::{ObjectId, SemanticGeometry};
use cad_history::{drawing_patch, DrawingUndoRecord};

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

impl Application {
    pub(crate) fn feature_reorder(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::FeatureReorder(input) => *input,
            _ => {
                return Err(invalid(
                    "feature.reorder_payload",
                    "FEATUREREORDER takes a FeatureReorderInput { order, new_order } payload",
                ))
            }
        };
        let Some(row) = session
            .feature_history
            .iter()
            .find(|row| row.order == input.order)
            .cloned()
        else {
            return Err(invalid(
                "feature.reorder_missing",
                format!("there is no applied feature at order {}", input.order),
            ));
        };
        let Some(other) = session
            .feature_history
            .iter()
            .find(|row| row.order == input.new_order)
            .cloned()
        else {
            return Err(invalid(
                "feature.reorder_missing",
                format!("there is no applied feature at order {}", input.new_order),
            ));
        };
        if input.order == input.new_order {
            return Ok(crate::app_layout::paper_writes::unchanged_outcome(
                "feature.reorder_unchanged",
                format!(
                    "FEATUREREORDER: order {} is already at position {}",
                    input.order, input.new_order
                ),
            ));
        }
        if row.target != other.target {
            return Err(invalid(
                "feature.reorder_target",
                format!(
                    "orders {} and {} belong to different targets ({} and {})",
                    input.order, input.new_order, row.target.0, other.target.0
                ),
            ));
        }
        if matches!(
            row.operation,
            cad_db::FeatureOperation::Extrude
                | cad_db::FeatureOperation::Revolve
                | cad_db::FeatureOperation::Loft
                | cad_db::FeatureOperation::Sweep
        ) || matches!(
            other.operation,
            cad_db::FeatureOperation::Extrude
                | cad_db::FeatureOperation::Revolve
                | cad_db::FeatureOperation::Loft
                | cad_db::FeatureOperation::Sweep
        ) {
            return Err(invalid(
                "feature.reorder_base",
                "the base extrude, revolve, loft or sweep row is the chain anchor and cannot be \
                 reordered",
            ));
        }
        let target_id = row.target;
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        let target = drawing.entity(target_id).cloned().ok_or_else(|| {
            invalid(
                "feature.reorder_missing",
                format!("the target body {} no longer exists", target_id.0),
            )
        })?;
        if !matches!(target.geometry, SemanticGeometry::Body3d(_)) {
            return Err(invalid(
                "feature.reorder_not_body",
                format!("the target {} is not a body", target_id.0),
            ));
        }
        let index = session
            .feature_history
            .iter()
            .position(|stored| stored.order == input.order)
            .expect("the row was found above");
        let other_index = session
            .feature_history
            .iter()
            .position(|stored| stored.order == input.new_order)
            .expect("the row was found above");
        let mut modified = session.feature_history.clone();
        modified[index].order = input.new_order;
        modified[other_index].order = input.order;
        modified.sort_by_key(|stored| stored.order);
        let rebuilt = self.rebuild_feature_chain(
            document_id,
            target_id,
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
            .entity(target_id)
            .cloned()
            .ok_or_else(|| invalid("feature.reorder_missing", "the target body vanished"))?;
        let id = before.id;
        let mut after = before.clone();
        after.geometry = SemanticGeometry::Body3d(Box::new(body));
        let transaction = next_transaction_id();
        let change_set = {
            let mut staged = candidate.begin_drawing_transaction("feature reorder", transaction)?;
            staged.update_entity(after.clone())?;
            staged.commit()?
        };
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord::entity_only(
                transaction,
                "feature reorder",
                vec![drawing_patch(id, Some(before), Some(after))],
            ),
        )?;
        // The geometry is committed; now move the rows. The swap is applied
        // before the value refresh so each rebuilt value lands on its row.
        session.feature_history[index].order = input.new_order;
        session.feature_history[other_index].order = input.order;
        for (order, value) in rebuilt.values {
            if let Some(stored) = session
                .feature_history
                .iter_mut()
                .find(|stored| stored.order == order && stored.target == target_id)
            {
                stored.value = value;
            }
        }
        Ok(CommandOutcome {
            objects: vec![ObjectId(id.0)],
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: Some(ObjectId(id.0)),
                code: "feature.reordered".into(),
                message: format!(
                    "FEATUREREORDER: swapped orders {} and {} on target {} and rebuilt the chain",
                    input.order, input.new_order, target_id.0
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
