#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// Apply one scene's explicit soften snapshot as one transaction/undo step.
    pub(crate) fn apply_scene_soften(
        &mut self,
        document: DocumentId,
        changes: &[(EntityId, Option<f64>)],
        name: &str,
    ) -> CadResult<()> {
        let drawing = self.drawing(document)?.clone();
        let mut candidate = drawing.clone();
        let transaction = crate::app_drawing::next_transaction_id();
        let updates: Vec<(EntityId, cad_db::EntityRenderAttributes)> = changes
            .iter()
            .map(|(id, angle)| {
                let mut attributes = candidate.entity_render_attributes(*id);
                attributes.soften = *angle;
                (*id, attributes)
            })
            .collect();
        let change_set = {
            let mut staged = candidate.begin_drawing_transaction("scene soften", transaction)?;
            for (id, attributes) in updates {
                staged.update_entity_display(id, attributes)?;
            }
            staged.commit()?
        };
        let patches: Vec<cad_history::DrawingPatch> = changes
            .iter()
            .map(|(id, _)| cad_history::DrawingPatch {
                id: *id,
                before: drawing.entity(*id).cloned(),
                after: candidate.entity(*id).cloned(),
                before_state: Some(drawing.entity_display_state(*id)),
                after_state: Some(candidate.entity_display_state(*id)),
            })
            .collect();
        self.publish_candidate(
            document,
            candidate,
            cad_history::DrawingUndoRecord {
                transaction: change_set.transaction,
                label: format!("SCENE RESTORE {name} (soften)"),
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
        Ok(())
    }
}
pub(crate) fn checked_scene_name(name: &str) -> CadResult<String> {
    let name = name.trim();
    if name.is_empty() {
        return Err(CadError::InvalidInput(
            "scene.name_required: a scene needs a non-empty name".into(),
        ));
    }
    Ok(name.to_string())
}
pub(crate) fn unknown_scene(name: &str) -> CadError {
    CadError::InvalidInput(format!(
        "scene.unknown: there is no saved scene named `{name}` in this drawing"
    ))
}
pub(crate) fn scene_outcome(code: &str, message: String) -> CommandOutcome {
    CommandOutcome {
        objects: Vec::new(),
        changes: None,
        diagnostics: vec![Diagnostic {
            object: None,
            code: code.into(),
            message,
        }],
        measurement: None,
        point_report: None,
    }
}
