#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// `DIMTEDIT`: move/justify/rotate/home the text of exactly one selected
    /// dimension.
    ///
    /// The documented set is `MOVE <x> <y>`, `LEFT`, `RIGHT`, `CENTER`, `HOME`
    /// and `ANGLE <degrees>`, plus `OBLIQUE <degrees>` as a named capability
    /// refusal. Justification applies to every dimension kind: linear/aligned
    /// along the dimension line, radius/diameter along the radial leader,
    /// angular along the dimension arc and ordinate along the leader.
    /// `LEFT`/`RIGHT`/`CENTER` move the anchor and set the glyph-level
    /// horizontal alignment; `MOVE`/`HOME`/`ANGLE` preserve the alignment.
    /// `ANGLE` follows AutoCAD's UCS-X-axis convention and keeps the text centre
    /// fixed; `0` restores the derived orientation. `HOME` restores the derived
    /// position only.
    pub(crate) fn dim_text_edit(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let request = match batch_payload(command, "dimtedit")? {
            DimensionBatchPayload::TextEdit(request) => *request,
            _ => {
                return Err(invalid(
                    "dimtedit.payload",
                    "DIMTEDIT takes MOVE <x> <y>, LEFT, RIGHT, CENTER, HOME or ANGLE <degrees>",
                ))
            }
        };
        let references = session.selection.refs();
        if references.len() != 1 {
            return Err(invalid(
                "dimtedit.selection",
                format!(
                    "DIMTEDIT needs exactly one selected dimension, got {}",
                    references.len()
                ),
            ));
        }
        let drawing = drawing_of(self, command)?;
        let selected = resolve_selected_dimensions(&drawing, command, references, "dimtedit")?;
        let target = &selected[0];
        let mut definition = target.dimension.definition().clone();
        match request {
            DimTextEditCommand::Move { x, y } => {
                if !x.is_finite() || !y.is_finite() {
                    return Err(invalid(
                        "dimtedit.bad_position",
                        "the text position must be finite",
                    ));
                }
                definition.text_middle = Point3 {
                    x,
                    y,
                    z: plane_z(&definition.points),
                };
            }
            DimTextEditCommand::Left | DimTextEditCommand::Right | DimTextEditCommand::Center => {
                definition.text_middle = justify_text_anchor(&target.dimension, request)?;
            }
            DimTextEditCommand::Home => {
                definition.text_middle = Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                };
            }
            DimTextEditCommand::Angle { degrees } => {
                if !degrees.is_finite() {
                    return Err(invalid(
                        "dimtedit.bad_rotation",
                        "the text rotation must be finite",
                    ));
                }
                // Group 53 stores radians from the UCS X axis; `0` is the
                // "derive from the dimension line" sentinel.
                definition.text_rotation = degrees.to_radians();
            }
            DimTextEditCommand::Oblique { .. } => {
                return Err(unsupported(
                    "dimtedit.oblique_unsupported",
                    "DIMTEDIT OBLIQUE needs a glyph-level oblique (slant) angle, and this build's \
                     text model stores none for any text (cad_domain::SemanticGeometry::Text has \
                     no oblique field); nothing was changed",
                ))
            }
        }
        let after = rebuild_dimension(
            &target.dimension,
            definition,
            None,
            target.dimension.text_override().map(str::to_string),
            dimtedit_alignment(&target.dimension, request),
        )
        .map_err(|error| {
            invalid(
                "dimtedit.degenerate",
                format!("the mutated dimension has no synthesizable display: {error}"),
            )
        })?;
        let mut entity = target.entity.clone();
        entity.geometry = SemanticGeometry::Dimension(Box::new(after));
        if entity.geometry == target.entity.geometry {
            return Ok(unchanged_outcome(
                "dimtedit.unchanged",
                "DIMTEDIT: the text is already at the requested placement/rotation \
                 (no transaction)",
            ));
        }
        self.commit_dimension_changes(
            command,
            vec![(target.entity.clone(), entity)],
            "dimtedit",
            "dimtedit.applied",
            "DIMTEDIT: updated the text placement/rotation of one dimension",
        )
    }

    /// `DIMEDIT`: set/reset the text override, restore the derived text
    /// placement, or set the text rotation of every selected dimension.
    ///
    /// The documented options are `TEXT <override>`, `RESET`, `HOME`,
    /// `ROTATE <degrees>` and `OBLIQUE <degrees>`. `TEXT`/`RESET` write group 1;
    /// `HOME` restores the group-11 sentinel (the derived position) and `ROTATE`
    /// writes group 53 (radians from the UCS X axis, `0` = derive). `OBLIQUE`
    /// (the extension-line oblique angle) is a named capability refusal: the
    /// dimension entity stores no oblique angle, so nothing is written.
    pub(crate) fn dim_edit(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let request = match batch_payload(command, "dimedit")? {
            DimensionBatchPayload::Edit(request) => request.clone(),
            _ => {
                return Err(invalid(
                    "dimedit.payload",
                    "DIMEDIT takes TEXT <override>, RESET, HOME, ROTATE <degrees> or OBLIQUE \
                     <degrees>",
                ))
            }
        };
        let references = session.selection.refs();
        if references.is_empty() {
            return Err(invalid(
                "dimedit.selection",
                "DIMEDIT needs at least one selected dimension",
            ));
        }
        if let DimEditCommand::Text(text) = &request {
            if text.trim().is_empty() {
                return Err(invalid(
                    "dimedit.bad_text",
                    "the dimension text override must be non-empty; use DIMEDIT RESET to drop it",
                ));
            }
            let characters = text.chars().count();
            if characters > MAX_TOOL_TEXT_CHARS {
                return Err(invalid(
                    "dimedit.bad_text",
                    format!(
                        "the text override allows at most {MAX_TOOL_TEXT_CHARS} characters, got \
                         {characters}"
                    ),
                ));
            }
        }
        match &request {
            DimEditCommand::Oblique { .. } => {
                return Err(unsupported(
                    "dimedit.oblique_unsupported",
                    "DIMEDIT OBLIQUE needs an extension-line oblique angle, and \
                     cad_domain::DimensionGeometry stores none (the synthesis draws every \
                     extension line perpendicular to the dimension line); nothing was changed",
                ))
            }
            DimEditCommand::Rotate { degrees } if !degrees.is_finite() => {
                return Err(invalid(
                    "dimedit.bad_rotation",
                    "the text rotation must be finite",
                ))
            }
            _ => {}
        }
        let drawing = drawing_of(self, command)?;
        let selected = resolve_selected_dimensions(&drawing, command, references, "dimedit")?;
        let override_text = match &request {
            DimEditCommand::Text(text) => Some(text.clone()),
            DimEditCommand::Reset => None,
            // HOME/ROTATE keep the stored override.
            _ => None,
        };
        let mut changes = Vec::new();
        for target in selected {
            let mut definition = target.dimension.definition().clone();
            match &request {
                DimEditCommand::Home => {
                    definition.text_middle = Point3 {
                        x: 0.0,
                        y: 0.0,
                        z: 0.0,
                    };
                }
                DimEditCommand::Rotate { degrees } => {
                    definition.text_rotation = degrees.to_radians();
                }
                _ => {}
            }
            let text_override = match &request {
                DimEditCommand::Text(_) | DimEditCommand::Reset => override_text.clone(),
                _ => target.dimension.text_override().map(str::to_string),
            };
            let after = rebuild_dimension(
                &target.dimension,
                definition,
                None,
                text_override,
                target.dimension.text_h_align(),
            )
            .map_err(|error| {
                invalid(
                    "dimedit.degenerate",
                    format!("the dimension has no synthesizable display: {error}"),
                )
            })?;
            let mut entity = target.entity.clone();
            entity.geometry = SemanticGeometry::Dimension(Box::new(after));
            if entity.geometry != target.entity.geometry {
                changes.push((target.entity, entity));
            }
        }
        if changes.is_empty() {
            return Ok(unchanged_outcome(
                "dimedit.unchanged",
                "DIMEDIT: every selected dimension already has the requested text override/\
                 placement (no transaction)",
            ));
        }
        let count = changes.len();
        self.commit_dimension_changes(
            command,
            changes,
            "dimedit",
            "dimedit.applied",
            &format!("DIMEDIT: updated {count} dimension(s)"),
        )
    }

    /// `DIMREGEN`: explicit non-associative no-op.
    pub(crate) fn dim_regen(&self, command: &Command) -> CadResult<CommandOutcome> {
        if !matches!(command.payload, CommandPayload::None) {
            return Err(invalid(
                "dimregen.payload",
                "DIMREGEN takes no payload; the drawing's dimensions are the whole input",
            ));
        }
        drawing_of(self, command)?;
        Ok(report_outcome(vec![Diagnostic {
            object: None,
            code: "dimregen.non_associative".into(),
            message: "DIMREGEN: this build records bounded associative dimensions only for \
                      radial, diameter, arc-length and jogged large-radius subtypes and \
                      regenerates them in the same transaction when their source CIRCLE/ARC \
                      changes; DIMREGEN itself is a declared no-op and does not re-run the \
                      rebuild; nothing changed"
                .into(),
        }]))
    }

    /// `DIMDISASSOCIATE`: explicit already-non-associative no-op.
    pub(crate) fn dim_disassociate(&self, command: &Command) -> CadResult<CommandOutcome> {
        if !matches!(command.payload, CommandPayload::None) {
            return Err(invalid(
                "dimdisassociate.payload",
                "DIMDISASSOCIATE takes no payload; the selection is not its input in this build",
            ));
        }
        drawing_of(self, command)?;
        Ok(report_outcome(vec![Diagnostic {
            object: None,
            code: "dimdisassociate.already_non_associative".into(),
            message: "DIMDISASSOCIATE: this build records bounded associative dimensions but \
                      DIMDISASSOCIATE is a declared no-op here and does not clear an \
                      association record; nothing changed"
                .into(),
        }]))
    }

    /// `DIMJOGLINE`: unconditional capability refusal.
    pub(crate) fn dim_jogline(&mut self, command: &Command) -> CadResult<CommandOutcome> {
        match batch_payload(command, "dimjogline")? {
            DimensionBatchPayload::JogLine(_) => {}
            _ => {
                return Err(invalid(
                    "dimjogline.payload",
                    "DIMJOGLINE takes ADD <x> <y> or REMOVE",
                ))
            }
        }
        Err(unsupported(
            "dimjogline.unsupported",
            "cad_domain::DimensionDefinition has no jog field and DimensionGeometry cannot store \
             a jog, so DIMJOGLINE changes nothing",
        ))
    }

    /// `DIMBREAK`: unconditional capability refusal; never touches the entity.
    pub(crate) fn dim_break(&mut self, command: &Command) -> CadResult<CommandOutcome> {
        if !matches!(command.payload, CommandPayload::None) {
            return Err(invalid(
                "dimbreak.payload",
                "DIMBREAK takes no payload; the selected dimension and crossing objects are the \
                 input",
            ));
        }
        Err(unsupported(
            "dimbreak.unsupported",
            "cad_domain::DimensionGeometry stores no dimension-line break and this build has no \
             break record, so DIMBREAK changes nothing (the dimension is never deleted or trimmed)",
        ))
    }

    /// Commit a batch of dimension entity replacements in one transaction / one
    /// undo step and read every stored value back for the undo patches.
    pub(crate) fn commit_dimension_changes(
        &mut self,
        command: &Command,
        changes: Vec<(DbEntity, DbEntity)>,
        label: &str,
        code: &str,
        message: &str,
    ) -> CadResult<CommandOutcome> {
        let document_id = command.document;
        let document = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        let mut candidate = document.drawing.as_ref().clone();
        let transaction = next_transaction_id();
        let change_set = {
            let mut staged = candidate.begin_drawing_transaction(label, transaction)?;
            for (_, after) in &changes {
                staged.update_entity(after.clone())?;
            }
            staged.commit()?
        };
        let mut patches = Vec::with_capacity(changes.len());
        let mut objects = Vec::with_capacity(changes.len());
        for (before, _) in &changes {
            let stored = candidate.entity(before.id).cloned().ok_or_else(|| {
                CadError::Invariant(format!(
                    "{label}: an updated dimension vanished after commit"
                ))
            })?;
            patches.push(drawing_patch(before.id, Some(before.clone()), Some(stored)));
            objects.push(ObjectId(before.id.0));
        }
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: label.to_string(),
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
                code: code.into(),
                message: message.to_string(),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
/// A read-only report outcome (no ChangeSet, no history).
pub(crate) fn report_outcome(diagnostics: Vec<Diagnostic>) -> CommandOutcome {
    CommandOutcome {
        objects: Vec::new(),
        changes: None,
        diagnostics,
        measurement: None,
        point_report: None,
    }
}
/// A no-op outcome with one named diagnostic.
pub(crate) fn unchanged_outcome(code: &str, message: &str) -> CommandOutcome {
    report_outcome(vec![Diagnostic {
        object: None,
        code: code.into(),
        message: message.into(),
    }])
}
