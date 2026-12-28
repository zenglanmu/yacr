//! `ROLLBACK <order>` / `ROLLFORWARD`: per-target applied-history markers.
//!
//! Rolling back re-runs **every live target body's** chain only up to the marker:
//! each body's base extrude/revolve/loft/sweep and its rows at or below `order` are rebuilt,
//! downstream rows stay in the history but are not evaluated, so every body
//! really shows the rolled-back state. `ROLLFORWARD` clears all markers and
//! rebuilds the full chains. Both are one transaction / one undo step.
//!
//! Bounded: the marker must be at or after every target's base row and strictly
//! before the last applied row; a target with no downstream rows is left as-is
//! but still carries the marker. Markers are session metadata persisted as
//! `tables/feature-rollback.json` (minor 52); an undo of the geometry does not
//! clear them, exactly like the BOM/mate session tables.

use crate::app_drawing::next_transaction_id;
use crate::*;

use cad_db::DbEntity;
use cad_domain::{EntityId, ObjectId, SemanticGeometry};
use cad_history::{drawing_patch, DrawingPatch, DrawingUndoRecord};

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

/// One live target with its rows sorted by order.
fn target_rows(
    history: &[crate::FeatureHistoryRow],
    drawing: &cad_db::DrawingDatabase,
) -> Vec<(EntityId, Vec<crate::FeatureHistoryRow>)> {
    let mut targets: std::collections::BTreeMap<EntityId, Vec<crate::FeatureHistoryRow>> =
        Default::default();
    for row in history {
        if drawing.entity(row.target).is_some() {
            targets.entry(row.target).or_default().push(row.clone());
        }
    }
    let mut ordered: Vec<(EntityId, Vec<crate::FeatureHistoryRow>)> = targets.into_iter().collect();
    for (_, rows) in &mut ordered {
        rows.sort_by_key(|row| row.order);
    }
    ordered
}

impl Application {
    /// `ROLLBACK <order>`: rebuild every target up to `order`, store the markers.
    pub(crate) fn feature_rollback(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let marker = match &command.payload {
            CommandPayload::Rollback(order) => *order,
            _ => {
                return Err(invalid(
                    "feature.rollback_payload",
                    "ROLLBACK takes an applied feature order payload",
                ))
            }
        };
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        let live = crate::live_feature_history(session, &drawing);
        if live.is_empty() {
            return Err(invalid(
                "feature.rollback_empty",
                "there is no applied feature history to roll back",
            ));
        }
        if !live.iter().any(|row| row.order == marker) {
            return Err(invalid(
                "feature.rollback_missing",
                format!("there is no applied feature at order {marker}"),
            ));
        }
        let targets = target_rows(&live, &drawing);
        for (target, rows) in &targets {
            let base = rows
                .iter()
                .find(|row| {
                    matches!(
                        row.operation,
                        cad_db::FeatureOperation::Extrude
                            | cad_db::FeatureOperation::Revolve
                            | cad_db::FeatureOperation::Loft
                            | cad_db::FeatureOperation::Sweep
                    )
                })
                .map(|row| row.order)
                .unwrap_or(0);
            if marker < base {
                return Err(invalid(
                    "feature.rollback_before_base",
                    format!(
                        "body {} starts at order {base}, after the marker {marker}",
                        target.0
                    ),
                ));
            }
        }
        let last = live.iter().map(|row| row.order).max().unwrap_or(0);
        if marker >= last {
            return Err(invalid(
                "feature.rollback_tail",
                "the rollback marker must be before the last applied feature; use ROLLFORWARD",
            ));
        }
        let mut rebuilt: Vec<(EntityId, crate::feature_rebuild::RebuildOutcome)> = Vec::new();
        for (target, rows) in &targets {
            if !rows.iter().any(|row| row.order > marker) {
                continue;
            }
            let outcome = self.rebuild_feature_chain(
                document_id,
                *target,
                &session.feature_history,
                None,
                Some(marker),
                session.generation,
            )?;
            rebuilt.push((*target, outcome));
        }
        let mut candidate = drawing;
        let transaction = next_transaction_id();
        let mut changes: Vec<(EntityId, Option<DbEntity>)> = Vec::new();
        let mut patches: Vec<DrawingPatch> = Vec::new();
        let mut applied: Vec<EntityId> = Vec::new();
        for (target, outcome) in rebuilt {
            let body = crate::app_drawing::solids::solid_body(
                outcome.brep,
                self.solid_tessellator.as_deref(),
            )?;
            let before = candidate
                .entity(target)
                .cloned()
                .ok_or_else(|| invalid("feature.rollback_missing", "the target body vanished"))?;
            let mut after = before.clone();
            after.geometry = SemanticGeometry::Body3d(Box::new(body));
            changes.push((target, Some(after.clone())));
            patches.push(drawing_patch(target, Some(before), Some(after)));
            applied.push(target);
        }
        let mut change_set = candidate
            .apply_drawing_changes_with_blocks_display_layers_and_layouts(
                "feature rollback",
                transaction,
                &[],
                changes,
                &[],
                &[],
                &[],
            )?;
        change_set.scope.header();
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord::entity_only(transaction, "feature rollback", patches),
        )?;
        session.feature_rollback = targets
            .iter()
            .map(|(target, _)| crate::FeatureRollbackMark {
                target: *target,
                order: marker,
            })
            .collect();
        Ok(CommandOutcome {
            objects: applied.iter().map(|target| ObjectId(target.0)).collect(),
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "feature.rolled_back".into(),
                message: format!(
                    "ROLLBACK: rebuilt {} of {} body chain(s) up to order {marker}; later features \
                     stay in the history but are not evaluated",
                    applied.len(),
                    targets.len()
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// `ROLLFORWARD`: clear every marker and rebuild the full chains.
    pub(crate) fn feature_rollforward(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        crate::app_utility::require_none_payload(command, "ROLLFORWARD")?;
        if session.feature_rollback.is_empty() {
            return Err(invalid(
                "feature.rollback_not_rolled",
                "the applied history is not rolled back",
            ));
        }
        let marks = session.feature_rollback.clone();
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        let live = crate::live_feature_history(session, &drawing);
        let targets = target_rows(&live, &drawing);
        let mut rebuilt: Vec<(EntityId, crate::feature_rebuild::RebuildOutcome)> = Vec::new();
        for (target, rows) in &targets {
            let Some(mark) = marks.iter().find(|mark| mark.target == *target) else {
                continue;
            };
            if !rows.iter().any(|row| row.order > mark.order) {
                continue;
            }
            let outcome = self.rebuild_feature_chain(
                document_id,
                *target,
                &session.feature_history,
                None,
                None,
                session.generation,
            )?;
            rebuilt.push((*target, outcome));
        }
        let mut candidate = drawing;
        let transaction = next_transaction_id();
        let mut changes: Vec<(EntityId, Option<DbEntity>)> = Vec::new();
        let mut patches: Vec<DrawingPatch> = Vec::new();
        let mut applied: Vec<EntityId> = Vec::new();
        for (target, outcome) in rebuilt {
            let body = crate::app_drawing::solids::solid_body(
                outcome.brep,
                self.solid_tessellator.as_deref(),
            )?;
            let before = candidate.entity(target).cloned().ok_or_else(|| {
                invalid("feature.rollforward_missing", "the target body vanished")
            })?;
            let mut after = before.clone();
            after.geometry = SemanticGeometry::Body3d(Box::new(body));
            changes.push((target, Some(after.clone())));
            patches.push(drawing_patch(target, Some(before), Some(after)));
            applied.push(target);
        }
        let mut change_set = candidate
            .apply_drawing_changes_with_blocks_display_layers_and_layouts(
                "feature rollforward",
                transaction,
                &[],
                changes,
                &[],
                &[],
                &[],
            )?;
        change_set.scope.header();
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord::entity_only(transaction, "feature rollforward", patches),
        )?;
        session.feature_rollback.clear();
        Ok(CommandOutcome {
            objects: applied.iter().map(|target| ObjectId(target.0)).collect(),
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "feature.rolled_forward".into(),
                message: format!(
                    "ROLLFORWARD: rebuilt {} body chain(s) through their last applied feature",
                    applied.len()
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
