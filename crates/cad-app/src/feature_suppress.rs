//! Feature suppression: hide one applied feature's target body and filter its
//! downstream history rows.
//!
//! The history row keeps a `suppressed` flag (persisted in
//! `tables/feature-history.json`) and the target body's display state is set to
//! fully transparent, which is the undoable half: an undo/redo restores the
//! display state and the flag is re-synced from it in
//! [`crate::feature_history::reconcile_suppression`]. The tree keeps the
//! suppressed row as `suppressed`, hides the body and filters later rows on the
//! same target (a rolled-back feature takes its dependents with it).

use crate::*;
use cad_domain::{EntityTransparency, SemanticGeometry};
use cad_history::{DrawingPatch, DrawingUndoRecord};

impl Application {
    /// `FEATURESUPPRESS <order>` / `FEATUREUNSUPPRESS <order>`.
    pub(crate) fn feature_suppress(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        suppress: bool,
    ) -> CadResult<CommandOutcome> {
        let (order, label) = match &command.payload {
            CommandPayload::FeatureToggle { order, suppressed } if *suppressed == suppress => {
                (*order, if suppress { "suppress" } else { "unsuppress" })
            }
            CommandPayload::FeatureToggle { .. } => {
                return Err(CadError::InvalidInput(
                    "feature.suppress_payload: the payload disagrees with the command".into(),
                ))
            }
            _ => {
                return Err(CadError::InvalidInput(
                    "feature.suppress_payload: FEATURESUPPRESS takes a FeatureToggle payload"
                        .into(),
                ))
            }
        };
        let row = session
            .feature_history
            .iter()
            .find(|row| row.order == order)
            .cloned()
            .ok_or_else(|| {
                CadError::InvalidInput(format!(
                    "feature.suppress_missing: there is no applied feature at order {order}"
                ))
            })?;
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        let target = drawing.entity(row.target).cloned().ok_or_else(|| {
            CadError::InvalidInput(format!(
                "feature.suppress_missing: target body {} no longer exists",
                row.target.0
            ))
        })?;
        if !matches!(target.geometry, SemanticGeometry::Body3d(_)) {
            return Err(CadError::InvalidInput(
                "feature.suppress_not_body: only a body-producing applied feature can be suppressed"
                    .into(),
            ));
        }
        if row.suppressed == suppress {
            return Ok(CommandOutcome {
                objects: Vec::new(),
                changes: None,
                diagnostics: vec![Diagnostic {
                    object: Some(ObjectId(row.target.0)),
                    code: "feature.suppress_unchanged".into(),
                    message: format!(
                        "FEATURE{}: order {order} is already {}",
                        label.to_ascii_uppercase(),
                        if suppress { "suppressed" } else { "active" }
                    ),
                }],
                measurement: None,
                point_report: None,
            });
        }
        let before_state = drawing.entity_display_state(row.target);
        let mut after_state = before_state.clone();
        after_state.attributes.transparency = if suppress {
            EntityTransparency::Explicit(0.0)
        } else {
            EntityTransparency::ByLayer
        };
        let transaction = crate::app_drawing::next_transaction_id();
        let mut candidate = drawing;
        let change_set = {
            let mut staged = candidate.begin_drawing_transaction(label, transaction)?;
            staged.update_entity_display_state(row.target, &after_state)?;
            staged.commit()?
        };
        let patch = DrawingPatch {
            id: row.target,
            before: Some(target.clone()),
            after: Some(target),
            before_state: Some(before_state),
            after_state: Some(after_state),
        };
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord::entity_only(transaction, label, vec![patch]),
        )?;
        if let Some(stored) = session
            .feature_history
            .iter_mut()
            .find(|stored| stored.order == order)
        {
            stored.suppressed = suppress;
        }
        Ok(CommandOutcome {
            objects: vec![ObjectId(row.target.0)],
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: Some(ObjectId(row.target.0)),
                code: if suppress {
                    "feature.suppressed".into()
                } else {
                    "feature.unsuppressed".into()
                },
                message: format!(
                    "FEATURE{}: order {order} target body {} is now {}; downstream rows on the \
                     same target are filtered from the tree",
                    label.to_ascii_uppercase(),
                    row.target.0,
                    if suppress { "hidden" } else { "visible" }
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
