#![allow(unused_imports, unused_macros)]
use super::super::dimension_rebind::refusal_reason;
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

    /// `DIMREGEN`: rebuild every associated dimension in the current document
    /// from its current source CIRCLE/ARC (R59 real write).
    ///
    /// Payload-free; the current document's dimensions are the whole input. Each
    /// dimension carrying an association record is rebuilt with the domain
    /// `rebound_to_source` (centre/radius/angles/chord anchor semantics kept) and
    /// written in **one transaction / one undo step**; a dimension whose source is
    /// missing or no longer yields a valid circle/arc frame loses only its record
    /// (stored geometry/text/style/layer kept verbatim). Diagnostics: per-dimension
    /// `dim.rebuilt` / `dim.association_lost`, plus the summary `dim.regen` with
    /// the rebuilt/lost/unchanged counts. No associated dimensions → the named
    /// `dimregen.none` no-op; all already current → `dimregen.unchanged`; neither
    /// opens a transaction, bumps a revision or records history.
    pub(crate) fn dim_regen(
        &mut self,
        _session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        if !matches!(command.payload, CommandPayload::None) {
            return Err(invalid(
                "dimregen.payload",
                "DIMREGEN takes no payload; the drawing's dimensions are the whole input",
            ));
        }
        let drawing = drawing_of(self, command)?;
        let mut changes: Vec<(DbEntity, DbEntity)> = Vec::new();
        let mut diagnostics: Vec<Diagnostic> = Vec::new();
        let mut associated = 0usize;
        let mut rebuilt_count = 0usize;
        let mut lost_count = 0usize;
        let mut unchanged_count = 0usize;
        for entity in drawing.entities() {
            let SemanticGeometry::Dimension(dimension) = &entity.geometry else {
                continue;
            };
            let Some(assoc) = dimension.assoc() else {
                continue;
            };
            associated += 1;
            let source_id = assoc.source();
            let outcome = match drawing.entity(source_id) {
                None => RegenOutcome::Lost("the source entity no longer exists".to_string()),
                Some(source) => match dimension.rebound_to_source(&source.geometry) {
                    Ok(rebuilt) if rebuilt == **dimension => RegenOutcome::Unchanged,
                    Ok(rebuilt) => RegenOutcome::Rebuilt(Box::new(rebuilt)),
                    Err(error) => RegenOutcome::Lost(refusal_reason(&error)),
                },
            };
            let mut after = entity.clone();
            match outcome {
                RegenOutcome::Unchanged => {
                    unchanged_count += 1;
                    continue;
                }
                RegenOutcome::Rebuilt(rebuilt) => {
                    rebuilt_count += 1;
                    after.geometry = SemanticGeometry::Dimension(rebuilt);
                    diagnostics.push(Diagnostic {
                        object: Some(ObjectId(entity.id.0)),
                        code: "dim.rebuilt".into(),
                        message: format!(
                            "DIMREGEN: dimension {} rebuilt from its current source entity {} \
                             and kept associated",
                            entity.id.0, source_id.0
                        ),
                    });
                }
                RegenOutcome::Lost(reason) => {
                    lost_count += 1;
                    let cleared = dimension.with_associativity(None).map_err(|error| {
                        CadError::Invariant(format!(
                            "dimregen: clearing the association of dimension {} failed: {error}",
                            entity.id.0
                        ))
                    })?;
                    after.geometry = SemanticGeometry::Dimension(Box::new(cleared));
                    diagnostics.push(Diagnostic {
                        object: Some(ObjectId(entity.id.0)),
                        code: "dim.association_lost".into(),
                        message: format!(
                            "DIMREGEN: dimension {}: association with source entity {} was \
                             cleared because {reason}; the existing dimension geometry and text \
                             were kept",
                            entity.id.0, source_id.0
                        ),
                    });
                }
            }
            changes.push((entity.clone(), after));
        }
        if associated == 0 {
            return Ok(report_outcome(vec![Diagnostic {
                object: None,
                code: "dimregen.none".into(),
                message: "DIMREGEN: this drawing has no associated dimensions; nothing was \
                          rebuilt or written (no transaction)"
                    .into(),
            }]));
        }
        if changes.is_empty() {
            return Ok(report_outcome(vec![Diagnostic {
                object: None,
                code: "dimregen.unchanged".into(),
                message: format!(
                    "DIMREGEN: all {unchanged_count} associated dimension(s) already match their \
                     current source; nothing was written (no transaction)"
                ),
            }]));
        }
        let mut outcome = self.commit_dimension_changes(
            command,
            changes,
            "dimregen",
            "dim.regen",
            &format!(
                "DIMREGEN: rebuilt {rebuilt_count} dimension(s), cleared {lost_count} lost \
                 association(s), {unchanged_count} already matched their source"
            ),
        )?;
        outcome.diagnostics.extend(diagnostics);
        Ok(outcome)
    }

    /// `DIMDISASSOCIATE`: clear the association record of every selected
    /// dimension that carries one (R59 real write).
    ///
    /// Payload-free; the current selection is the input. Geometry, text, style,
    /// layer and display stay exactly as stored — only the record is dropped,
    /// in one transaction / one undo step. A selected dimension without a record
    /// is skipped and reported as `dimdisassociate.not_associative`. No selection
    /// is the named `dimdisassociate.selection` refusal; nothing found to clear
    /// is the named `dimdisassociate.unchanged` no-op (no transaction, no
    /// revision bump, no history).
    pub(crate) fn dim_disassociate(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        if !matches!(command.payload, CommandPayload::None) {
            return Err(invalid(
                "dimdisassociate.payload",
                "DIMDISASSOCIATE takes no payload; the pre-selection names the dimensions whose \
                 association is cleared",
            ));
        }
        let drawing = drawing_of(self, command)?;
        let references = session.selection.refs().to_vec();
        if references.is_empty() {
            return Err(invalid(
                "dimdisassociate.selection",
                "DIMDISASSOCIATE needs at least one selected dimension; nothing was written",
            ));
        }
        let selected =
            resolve_selected_dimensions(&drawing, command, &references, "dimdisassociate")?;
        let mut changes: Vec<(DbEntity, DbEntity)> = Vec::new();
        let mut cleared_ids: Vec<EntityId> = Vec::new();
        let mut skipped_ids: Vec<EntityId> = Vec::new();
        for target in selected {
            if target.dimension.assoc().is_none() {
                skipped_ids.push(target.entity.id);
                continue;
            }
            let cleared = target.dimension.with_associativity(None).map_err(|error| {
                CadError::Invariant(format!(
                    "dimdisassociate: clearing the association of dimension {} failed: \
                         {error}",
                    target.entity.id.0
                ))
            })?;
            let mut after = target.entity.clone();
            after.geometry = SemanticGeometry::Dimension(Box::new(cleared));
            cleared_ids.push(target.entity.id);
            changes.push((target.entity, after));
        }
        if changes.is_empty() {
            let mut diagnostics = vec![Diagnostic {
                object: None,
                code: "dimdisassociate.unchanged".into(),
                message: format!(
                    "DIMDISASSOCIATE: none of the {} selected dimension(s) carries an association \
                     record; nothing was written (no transaction)",
                    skipped_ids.len()
                ),
            }];
            diagnostics.extend(skipped_ids.into_iter().map(|id| Diagnostic {
                object: Some(ObjectId(id.0)),
                code: "dimdisassociate.not_associative".into(),
                message: format!(
                    "DIMDISASSOCIATE: dimension {} is not associative; it was skipped",
                    id.0
                ),
            }));
            return Ok(report_outcome(diagnostics));
        }
        let cleared_count = changes.len();
        let mut outcome = self.commit_dimension_changes(
            command,
            changes,
            "dimdisassociate",
            "dimdisassociate.applied",
            &format!(
                "DIMDISASSOCIATE: cleared the association record of {cleared_count} dimension(s); \
                 geometry, text, style and layer are unchanged"
            ),
        )?;
        outcome
            .diagnostics
            .extend(cleared_ids.into_iter().map(|id| Diagnostic {
                object: Some(ObjectId(id.0)),
                code: "dimdisassociate.cleared".into(),
                message: format!(
                    "DIMDISASSOCIATE: dimension {} is no longer associated; its stored geometry, \
                     text, style and layer were kept",
                    id.0
                ),
            }));
        outcome
            .diagnostics
            .extend(skipped_ids.into_iter().map(|id| Diagnostic {
                object: Some(ObjectId(id.0)),
                code: "dimdisassociate.not_associative".into(),
                message: format!(
                    "DIMDISASSOCIATE: dimension {} is not associative; it was skipped",
                    id.0
                ),
            }));
        Ok(outcome)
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
/// The outcome of rebuilding one associated dimension from its current source.
enum RegenOutcome {
    Rebuilt(Box<DimensionGeometry>),
    Lost(String),
    Unchanged,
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
