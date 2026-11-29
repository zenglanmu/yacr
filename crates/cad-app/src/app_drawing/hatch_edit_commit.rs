//! The commit half of `HATCHEDIT`.
//!
//! Split out of `hatch_edit.rs`: it applies the planned changes in exactly one
//! transaction / undo step and returns the command outcome.

use super::*;

impl Application {
    /// Apply the planned hatch changes in one transaction / one undo step.
    pub(in crate::app_drawing) fn commit_hatch_edits(
        &mut self,
        command: &Command,
        before_drawing: &DrawingDatabase,
        mut candidate: DrawingDatabase,
        changes: Vec<Change>,
        inserts: Vec<NewEntity>,
        option: &HatchEditOption,
    ) -> CadResult<CommandOutcome> {
        let document_id = command.document;
        let transaction = next_transaction_id();
        let change_set = {
            let mut staged = candidate.begin_drawing_transaction("hatchedit", transaction)?;
            for new in &inserts {
                staged.insert_entity(new.entity.clone())?;
                if let Some(attributes) = &new.display {
                    staged.update_entity_display(new.entity.id, attributes.clone())?;
                }
            }
            for change in &changes {
                if change.after != change.before {
                    staged.update_entity(change.after.clone())?;
                }
                if let Some(attributes) = &change.display {
                    staged.update_entity_display(change.after.id, attributes.clone())?;
                }
            }
            staged.commit()?
        };
        let mut patches = Vec::with_capacity(changes.len() + inserts.len());
        let mut objects = Vec::with_capacity(changes.len() + inserts.len());
        for change in &changes {
            let stored = candidate.entity(change.before.id).cloned().ok_or_else(|| {
                CadError::Invariant("HATCHEDIT: an updated hatch vanished after commit".into())
            })?;
            patches.push(DrawingPatch {
                id: change.before.id,
                before: Some(change.before.clone()),
                after: Some(stored),
                before_state: Some(before_drawing.entity_display_state(change.before.id)),
                after_state: Some(candidate.entity_display_state(change.before.id)),
            });
            objects.push(ObjectId(change.before.id.0));
        }
        for new in &inserts {
            let stored = candidate.entity(new.entity.id).cloned().ok_or_else(|| {
                CadError::Invariant("HATCHEDIT: a created entity vanished after commit".into())
            })?;
            patches.push(DrawingPatch {
                id: new.entity.id,
                before: None,
                after: Some(stored),
                before_state: None,
                after_state: new
                    .display
                    .as_ref()
                    .map(|_| candidate.entity_display_state(new.entity.id)),
            });
            objects.push(ObjectId(new.entity.id.0));
        }
        let count = objects.len();
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: "hatchedit".to_string(),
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
                code: "hatchedit.applied".into(),
                message: format!(
                    "HATCHEDIT {}: applied to {count} object(s) in one transaction",
                    option_label(option)
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
