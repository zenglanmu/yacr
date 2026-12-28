#![allow(unused_imports, unused_macros)]
use super::*;

/// The display-mesh bounds of one stored body, or `None` when it has no vertices.
pub(crate) fn body_display_bounds(entity: &DbEntity) -> Option<(Point3, Point3)> {
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        return None;
    };
    let vertices = &body.display.mesh.vertices;
    let first = *vertices.first()?;
    let mut min = first;
    let mut max = first;
    for vertex in vertices {
        min.x = min.x.min(vertex.x);
        min.y = min.y.min(vertex.y);
        min.z = min.z.min(vertex.z);
        max.x = max.x.max(vertex.x);
        max.y = max.y.max(vertex.y);
        max.z = max.z.max(vertex.z);
    }
    Some((min, max))
}
/// The Z plane of a validated XY-parallel profile.
pub(crate) fn profile_plane_z(profile: &ExtrudeProfile) -> Option<f64> {
    match profile.curves.first()? {
        BrepCurve::Line { start, .. } => Some(start.z),
        BrepCurve::Circle { center, .. } => Some(center.z),
        _ => None,
    }
}
/// The `FEATUREEDIT` value rule for a `BooleanSubtract` row: the edited value
/// is the blind depth (one-sided) or the mid-plane total width (symmetric) and
/// obeys the same finite/positive/upper bound as the `EXTRUDECUT` depth.
fn validate_cut_edit_value(value: f64) -> CadResult<f64> {
    if value.is_finite() && value > 0.0 && value <= MAX_EXTRUDE_DISTANCE {
        return Ok(value);
    }
    Err(invalid(
        "feature.edit_value",
        format!(
            "the cut depth or symmetric width must be finite, positive and at most \
             {MAX_EXTRUDE_DISTANCE}, got {value}"
        ),
    ))
}
/// The `FEATUREEDIT` value rule for a `Shell` row: the edited wall is a length
/// and obeys the same finite/positive/upper bound as the extrude and cut
/// edits.
fn validate_shell_edit_value(value: f64) -> CadResult<f64> {
    if value.is_finite() && value > 0.0 && value <= MAX_EXTRUDE_DISTANCE {
        return Ok(value);
    }
    Err(invalid(
        "feature.edit_value",
        format!(
            "the shell wall must be finite, positive and at most \
             {MAX_EXTRUDE_DISTANCE}, got {value}"
        ),
    ))
}
impl Application {
    /// `FEATUREEDIT <order> <value>`: rebuild one applied chain row.
    ///
    /// The target body's applied history is replayed from its base EXTRUDE with
    /// the edited value, then every downstream EXTRUDECUT/SHELL row is re-run
    /// (cut reach recomputed from the current body, shell wall from the row). One
    /// revision, one undo step; the row values are updated from the rebuild.
    /// An edited cut row's value is its blind depth (or mid-plane total width
    /// for a symmetric row) and must be finite, positive and at most the same
    /// bound `EXTRUDECUT` enforces; an edited shell wall is a length with the
    /// same finite/positive/upper bound. All validation runs before the kernel
    /// or any write.
    pub(crate) fn feature_edit(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::FeatureEdit(input) => *input,
            _ => {
                return Err(invalid(
                    "feature.edit_payload",
                    "FEATUREEDIT takes a FeatureEdit { order, value } payload",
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
                    "feature.edit_missing",
                    format!("there is no applied feature at order {}", input.order),
                )
            })?;
        let value = match row.operation {
            cad_db::FeatureOperation::Extrude => validate_extrude_distance(input.value)?,
            cad_db::FeatureOperation::Revolve => {
                crate::app_revolve::validate_revolve_angle(input.value)?
            }
            cad_db::FeatureOperation::BooleanSubtract => validate_cut_edit_value(input.value)?,
            cad_db::FeatureOperation::Shell => validate_shell_edit_value(input.value)?,
            // A loft has no distance or angle to edit: the chain edit commands
            // replay its recorded profiles/closed flag, but FEATUREEDIT has no
            // scalar to replace and refuses without touching the chain.
            cad_db::FeatureOperation::Loft => {
                return Err(CadError::Unsupported(
                    "feature.edit_unsupported: loft has no editable distance or angle".into(),
                ))
            }
            // A sweep has no distance or angle to edit either: the chain edit
            // commands replay it from its recorded inputs and twist settings,
            // but FEATUREEDIT has no scalar to replace and refuses without
            // touching the chain.
            cad_db::FeatureOperation::Sweep => {
                return Err(CadError::Unsupported(
                    "feature.edit_unsupported: sweep has no editable distance or angle".into(),
                ))
            }
            other => {
                return Err(CadError::Unsupported(format!(
                    "feature.edit_unsupported: {} has no rebuild evaluator",
                    other.as_token()
                )))
            }
        };
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        if drawing.entity(row.target).is_none() {
            return Err(invalid(
                "feature.edit_missing",
                format!("the target body {} no longer exists", row.target.0),
            ));
        }
        let rebuilt = self.rebuild_feature_chain(
            document_id,
            row.target,
            &session.feature_history,
            Some((row.order, value)),
            None,
            session.generation,
        )?;
        let body = crate::app_drawing::solids::solid_body(
            rebuilt.brep,
            self.solid_tessellator.as_deref(),
        )?;
        let mut candidate = drawing;
        let (before, id) = {
            let before = candidate
                .entity(row.target)
                .cloned()
                .ok_or_else(|| invalid("feature.edit_missing", "the target body vanished"))?;
            let id = before.id;
            (before, id)
        };
        let mut after = before.clone();
        after.geometry = SemanticGeometry::Body3d(Box::new(body));
        let transaction = crate::app_drawing::next_transaction_id();
        let change_set = {
            let mut staged = candidate.begin_drawing_transaction("feature edit", transaction)?;
            staged.update_entity(after.clone())?;
            staged.commit()?
        };
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction,
                label: "feature edit".into(),
                patches: vec![drawing_patch(id, Some(before), Some(after))],
                block_patches: Vec::new(),
                layer_patches: Vec::new(),
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches: Vec::new(),
                merge_key: None,
            },
        )?;
        for (order, new_value) in rebuilt.values {
            if let Some(stored) = session
                .feature_history
                .iter_mut()
                .find(|stored| stored.order == order)
            {
                stored.value = new_value;
            }
        }
        Ok(CommandOutcome {
            objects: vec![ObjectId(id.0)],
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: Some(ObjectId(id.0)),
                code: "feature.edited".into(),
                message: format!(
                    "FEATUREEDIT: rebuilt {} order {} at {value} and re-ran downstream rows                      (one revision)",
                    row.operation.as_token(),
                    row.order
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
