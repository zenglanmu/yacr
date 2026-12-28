//! Feature suppression: rebuild one applied feature's target body up to the
//! first suppressed row and hide it.
//!
//! The history row keeps a `suppressed` flag (persisted in
//! `tables/feature-history.json`), and the target body's display state is set to
//! fully transparent. That display half is the undoable channel: an undo/redo
//! restores the target entity (geometry **and** display state, both carried by
//! one [`DrawingPatch`]) and the flags are re-synced from the opacity in
//! [`crate::feature_history::reconcile_suppression`]. The tree keeps the
//! suppressed row as `suppressed`, hides the body and filters later rows on the
//! same target (a rolled-back feature takes its dependents with it).
//!
//! Suppression is a real chain edit. With `first_suppressed` the smallest
//! `order` among the suppressed rows of the target, the body is rebuilt from its
//! base `EXTRUDE`, `REVOLVE`, `LOFT` or `SWEEP` through the rows strictly before
//! `first_suppressed` (`Application::rebuild_feature_chain`), so the suppressed
//! row and every downstream row are skipped. The body display state follows "any suppressed
//! row for the target hides it" (explicit zero transparency) and returns to
//! `ByLayer` once no suppressed row remains. Releasing a non-base row rebuilds
//! the remaining prefix, or the full chain once no suppressed row is left.
//!
//! The **base** `EXTRUDE`/`REVOLVE`/`LOFT`/`SWEEP` row keeps a display-only fallback:
//! suppressing the base leaves the geometry as-is (there is no base-left prefix
//! to rebuild), and
//! releasing it on a target that has no downstream rows restores only the
//! display state. A target with downstream rows rebuilds its full chain on any
//! release that leaves no suppressed row, so a base release can never leave
//! stale geometry from an earlier downstream suppression. A target without an
//! `EXTRUDE`/`REVOLVE`/`LOFT`/`SWEEP` base is display-only as well. A rebuild needs
//! the injected solid modeler and refuses with the existing
//! `unsupported-runtime: solid-modeler` (`CadError::Unsupported`) before any
//! write; a row the chain cannot replay propagates its existing
//! `feature.rebuild_*` refusal, also with zero writes.
//!
//! Warning: `reconcile_suppression` syncs **every** row of a target to the
//! target's opacity, so after a redo of a suppression the base row also reads
//! `suppressed` (the target is hidden). This is the pre-existing whole-target
//! sync; this command only writes the toggled row's flag.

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

        // The post-toggle view of the history: only the toggled row's flag moves.
        let mut rows_after = session.feature_history.clone();
        for stored in &mut rows_after {
            if stored.order == order {
                stored.suppressed = suppress;
            }
        }
        let base_order = rows_after
            .iter()
            .filter(|stored| {
                stored.target == row.target
                    && matches!(
                        stored.operation,
                        cad_db::FeatureOperation::Extrude
                            | cad_db::FeatureOperation::Revolve
                            | cad_db::FeatureOperation::Loft
                            | cad_db::FeatureOperation::Sweep
                    )
            })
            .map(|stored| stored.order)
            .min();
        let first_suppressed = rows_after
            .iter()
            .filter(|stored| stored.target == row.target && stored.suppressed)
            .map(|stored| stored.order)
            .min();
        // A target whose chain is only the base row can restore its display
        // without a kernel rebuild (its geometry was never rebuilt by a
        // downstream suppression). A chain with downstream rows always replays
        // the full chain on a release so an earlier downstream suppression can
        // never leave stale geometry behind.
        let has_downstream_rows = base_order.is_some_and(|base| {
            rows_after
                .iter()
                .any(|stored| stored.target == row.target && stored.order != base)
        });
        // Which rows to replay, or `None` for the display-only fallback.
        let rebuild_rows: Option<Vec<FeatureHistoryRow>> = match (base_order, first_suppressed) {
            // No rebuildable base extrude/revolve/loft/sweep: display-only.
            (None, _) => None,
            // The base row itself (or a row before it) is suppressed: no base
            // is left to rebuild from, so hiding stays display-only.
            (Some(base), Some(first)) if first <= base => None,
            // A downstream row is the first suppressed one: replay the rows
            // strictly before it (the suppressed row and its dependents skip).
            (Some(_), Some(first)) => Some(
                rows_after
                    .iter()
                    .filter(|stored| stored.target == row.target && stored.order < first)
                    .cloned()
                    .collect(),
            ),
            // Nothing remains suppressed: issuing a suppression always leaves
            // `first_suppressed = Some`, so this is a release. Restore the
            // full chain; only a base-only target stays display-only.
            (Some(_), None) if has_downstream_rows => Some(
                rows_after
                    .iter()
                    .filter(|stored| stored.target == row.target)
                    .cloned()
                    .collect(),
            ),
            (Some(_), None) => None,
        };
        let rebuilt = match rebuild_rows {
            Some(rows) => {
                let outcome = self.rebuild_feature_chain(
                    document_id,
                    row.target,
                    &rows,
                    None,
                    None,
                    session.generation,
                )?;
                let brep = outcome.brep;
                let values = outcome.values;
                let body = crate::app_drawing::solids::solid_body(
                    brep,
                    self.solid_tessellator.as_deref(),
                )?;
                Some((body, values))
            }
            None => None,
        };

        let before_state = drawing.entity_display_state(row.target);
        let mut after_state = before_state.clone();
        after_state.attributes.transparency = if first_suppressed.is_some() {
            EntityTransparency::Explicit(0.0)
        } else {
            EntityTransparency::ByLayer
        };
        let transaction = crate::app_drawing::next_transaction_id();
        let mut candidate = drawing;
        let before = candidate.entity(row.target).cloned().ok_or_else(|| {
            CadError::InvalidInput(format!(
                "feature.suppress_missing: target body {} no longer exists",
                row.target.0
            ))
        })?;
        let mut after = before.clone();
        let mut rebuilt_values = Vec::new();
        let mut rebuilt_geometry = false;
        if let Some((body, values)) = rebuilt {
            after.geometry = SemanticGeometry::Body3d(Box::new(body));
            rebuilt_values = values;
            rebuilt_geometry = true;
        }
        let change_set = {
            let mut staged = candidate.begin_drawing_transaction(label, transaction)?;
            if rebuilt_geometry {
                staged.update_entity(after.clone())?;
            }
            staged.update_entity_display_state(row.target, &after_state)?;
            staged.commit()?
        };
        let patch = DrawingPatch {
            id: row.target,
            before: Some(before),
            after: Some(after),
            before_state: Some(before_state),
            after_state: Some(after_state),
        };
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord::entity_only(transaction, label, vec![patch]),
        )?;
        for (order, value) in rebuilt_values {
            if let Some(stored) = session
                .feature_history
                .iter_mut()
                .find(|stored| stored.order == order && stored.target == row.target)
            {
                stored.value = value;
            }
        }
        if let Some(stored) = session
            .feature_history
            .iter_mut()
            .find(|stored| stored.order == order)
        {
            stored.suppressed = suppress;
        }
        let geometry_note = if rebuilt_geometry {
            if first_suppressed.is_some() {
                "the body geometry was rebuilt through the rows before the first suppressed feature"
            } else {
                "the body geometry was rebuilt through the full applied chain"
            }
        } else {
            "downstream rows on the same target are filtered from the tree"
        };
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
                    "FEATURE{}: order {order} target body {} is now {}; {geometry_note}",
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
