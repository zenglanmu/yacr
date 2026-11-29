#![allow(unused_imports, unused_macros)]
use super::*;

/// Whether `id` belongs to this batch (the dispatch arm in `Application::execute`).
pub(crate) fn batch(id: CommandId) -> bool {
    matches!(
        id,
        CommandId::QSelect
            | CommandId::FilterSelect
            | CommandId::GetSelection
            | CommandId::SelectMatchingProperties
            | CommandId::SelectCount
            | CommandId::FindReport
            | CommandId::FindReplace
            | CommandId::HideObjects
            | CommandId::IsolateObjects
            | CommandId::UnisolateObjects
            | CommandId::ShowObjects
    )
}
impl Application {
    /// Dispatch one command of this batch to its own handler.
    ///
    /// The caller has already matched the id with [`batch`], so the final arm is
    /// an invariant refusal rather than a fallback that silently succeeds.
    pub(crate) fn dispatch_batch(
        &mut self,
        session: &mut SessionState,
        id: CommandId,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        match id {
            CommandId::QSelect | CommandId::FilterSelect | CommandId::GetSelection => {
                self.select_filter(session, command)
            }
            CommandId::SelectMatchingProperties => {
                self.select_matching_properties(session, command)
            }
            CommandId::SelectCount => self.select_count(session, command),
            CommandId::HideObjects => self.hide_objects(session, command),
            CommandId::IsolateObjects => self.isolate_objects(session, command),
            CommandId::UnisolateObjects => self.unisolate_objects(session, command),
            CommandId::ShowObjects => self.show_objects(session, command),
            CommandId::FindReport => self.find_report(session, command),
            CommandId::FindReplace => self.find_replace(session, command),
            other => Err(CadError::Invariant(format!(
                "{other:?} is not part of the select/filter batch"
            ))),
        }
    }

    /// `QSELECT` / `FILTER` / `GETSEL`: declare a selection query.
    ///
    /// Two payload forms are accepted:
    ///
    /// * the legacy [`CommandPayload::SelectFilter`] `PROPERTY VALUE` one-shot
    ///   line (GETSEL supports only this form), and
    /// * the structured [`SelectionToolPayload::QSelect`] /
    ///   [`SelectionToolPayload::Filter`] form that carries the dialog
    ///   semantics (operators, scope, apply mode and a FILTER expression tree).
    ///
    /// Both forms run the same read-only engine: only
    /// `SessionState::selection` changes, no transaction/revision/history entry
    /// is opened.
    pub(crate) fn select_filter(
        &self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        match &command.payload {
            CommandPayload::SelectFilter {
                property,
                value,
                mode,
            } => {
                if is_named_filter_query(property) {
                    return Err(named_filter_refusal(value));
                }
                let apply = legacy_apply(command.id, *mode)?;
                let predicate = legacy_predicate(command.id, property, value)?;
                self.run_selection_query(
                    session,
                    command,
                    SelectionQuery::Predicate {
                        object_type: None,
                        predicate,
                    },
                    SelectionScope::EntireDrawing,
                    apply,
                )
            }
            CommandPayload::SelectionTool(payload) => match payload.as_ref() {
                SelectionToolPayload::QSelect(request) if command.id == CommandId::QSelect => {
                    validate_predicate(prefix(command.id), &request.predicate)?;
                    if let Some(object_type) = &request.object_type {
                        if object_type.trim().is_empty() {
                            return Err(CadError::InvalidInput(format!(
                                "{}.empty_object_type: the object-type restriction must not be \
                                 empty",
                                prefix(command.id)
                            )));
                        }
                    }
                    self.run_selection_query(
                        session,
                        command,
                        SelectionQuery::Predicate {
                            object_type: request.object_type.clone(),
                            predicate: request.predicate.clone(),
                        },
                        request.scope,
                        request.apply,
                    )
                }
                SelectionToolPayload::Filter(request) if command.id == CommandId::FilterSelect => {
                    validate_expression(prefix(command.id), &request.expression)?;
                    self.run_selection_query(
                        session,
                        command,
                        SelectionQuery::Expression(request.expression.clone()),
                        request.scope,
                        request.apply,
                    )
                }
                _ => Err(CadError::InvalidInput(format!(
                    "{}.invalid_payload: {} accepts only its own query payload",
                    prefix(command.id),
                    command_name(command.id)
                ))),
            },
            _ => Err(CadError::InvalidInput(format!(
                "{} needs a SelectFilter {{ property, value, mode }} payload or its \
                 structured query payload",
                command_name(command.id)
            ))),
        }
    }

    /// Run one read-only selection query over the current space (or the current
    /// selection) and report exactly what changed.
    fn run_selection_query(
        &self,
        session: &mut SessionState,
        command: &Command,
        query: SelectionQuery,
        scope: SelectionScope,
        apply: SelectionApply,
    ) -> CadResult<CommandOutcome> {
        let document = self.document(command)?;
        let database = &document.drawing;
        let candidates = query_candidates(database, session, command.document, scope)?;
        let evaluated: Vec<(SelectionRef, bool)> = candidates
            .iter()
            .map(|candidate| {
                (
                    model_ref(command.document, candidate.id),
                    query.matches(database, candidate),
                )
            })
            .collect();
        let matched_count = evaluated.iter().filter(|(_, hit)| *hit).count();
        let reported = match apply {
            SelectionApply::IncludeNew => {
                let mut set = SelectionSet::new();
                for (reference, hit) in &evaluated {
                    if *hit {
                        set.insert(reference.clone());
                    }
                }
                let count = set.len();
                session.selection = set;
                if count == 0 {
                    no_match_message(command.id, &session.active_space)
                } else {
                    format!(
                        "{}: replaced the selection with {count} matching object(s)",
                        command_name(command.id)
                    )
                }
            }
            SelectionApply::ExcludeNew => {
                let mut set = SelectionSet::new();
                for (reference, hit) in &evaluated {
                    if !*hit {
                        set.insert(reference.clone());
                    }
                }
                let count = set.len();
                session.selection = set;
                if matched_count == 0 {
                    no_match_message(command.id, &session.active_space)
                } else {
                    format!(
                        "{}: excluded {matched_count} matching object(s); the new selection has \
                         {count} object(s)",
                        command_name(command.id)
                    )
                }
            }
            SelectionApply::Append => {
                let before = session.selection.len();
                for (reference, hit) in &evaluated {
                    if *hit {
                        session.selection.insert(reference.clone());
                    }
                }
                let added = session.selection.len() - before;
                if added == 0 && matched_count == 0 {
                    no_match_message(command.id, &session.active_space)
                } else {
                    format!(
                        "{}: added {added} matching object(s) to the selection",
                        command_name(command.id)
                    )
                }
            }
        };
        session.begin_selecting();
        Ok(selection_outcome(
            format!("{}.result", prefix(command.id)),
            reported,
        ))
    }

    /// `SELECTCOUNT`: report how many model-space entities match the first
    /// selection's five properties. Read-only: the selection is untouched.
    /// (`SSX` itself lives in [`crate::ssx`]; it is a separate Express-Tool
    /// criteria builder and is **not** this template-signature count.)
    pub(crate) fn select_count(
        &self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        require_none_payload(command)?;
        let document = self.document(command)?;
        if session.active_space != SpaceId::Model {
            return Err(CadError::Unsupported(
                "selectcount.model_space_only: SELECTCOUNT currently supports model space only"
                    .into(),
            ));
        }
        let template = template_signature(&document.drawing, session, "selectcount")?;
        let database = &document.drawing;
        let count = database
            .model_space()
            .into_iter()
            .filter(|entity| template.matches(database, entity))
            .count();
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes: None,
            diagnostics: vec![Diagnostic {
                object: None,
                code: "selectcount.result".into(),
                message: format!("SELECTCOUNT: {count} model-space object(s) match the selection"),
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// `HIDEOBJECTS`: hide the current selection (session only) and clear it.
    pub(crate) fn hide_objects(
        &self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        require_none_payload(command)?;
        let _ = self.document(command)?;
        if session.selection.is_empty() {
            return Err(CadError::InvalidInput(
                "hideobjects.selection_required: select at least one object to hide".into(),
            ));
        }
        let hidden: Vec<SelectionRef> = session.selection.refs().to_vec();
        let count = hidden.len();
        for reference in hidden {
            session.hidden_entities.insert(reference);
        }
        session.selection.clear();
        session.begin_selecting();
        Ok(selection_outcome(
            "hideobjects.result".into(),
            format!("HIDEOBJECTS: hid {count} object(s) for this session"),
        ))
    }

    /// `ISOLATEOBJECTS`: hide every model-space entity except the selection.
    pub(crate) fn isolate_objects(
        &self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        require_none_payload(command)?;
        let document = self.document(command)?;
        if session.active_space != SpaceId::Model {
            return Err(CadError::Unsupported(
                "isolateobjects.model_space_only: ISOLATEOBJECTS currently supports model space \
                 only"
                    .into(),
            ));
        }
        if session.selection.is_empty() {
            return Err(CadError::InvalidInput(
                "isolateobjects.selection_required: select the objects to keep first".into(),
            ));
        }
        let database = &document.drawing;
        let mut hidden = SelectionSet::new();
        for entity in database.model_space() {
            let reference = model_ref(command.document, entity.id);
            if !session.selection.contains(&reference) {
                hidden.insert(reference);
            }
        }
        let count = hidden.len();
        session.hidden_entities = hidden;
        session.begin_selecting();
        Ok(selection_outcome(
            "isolateobjects.result".into(),
            format!("ISOLATEOBJECTS: hid {count} other object(s) for this session"),
        ))
    }

    /// `SHOWOBJECTS`: reveal the current selection (session-only).
    ///
    /// Removes every selected ref from `hidden_entities`; objects that were not
    /// hidden are ignored. No document write, revision or history entry, so it is
    /// Viewer-legal like the other session visibility commands.
    fn show_objects(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        require_none_payload(command)?;
        let refs = session.selection.refs().to_vec();
        if refs.is_empty() {
            return Err(CadError::InvalidInput(
                "showobjects.selection_required: select the hidden object(s) to reveal".into(),
            ));
        }
        let mut shown = 0_usize;
        for reference in refs {
            if session.hidden_entities.remove(&reference) {
                shown += 1;
            }
        }
        if shown == 0 {
            return Ok(selection_outcome(
                "showobjects.unchanged".into(),
                "SHOWOBJECTS: the selection is not hidden; nothing changed".into(),
            ));
        }
        Ok(selection_outcome(
            "showobjects.shown".into(),
            format!("SHOWOBJECTS: revealed {shown} hidden object(s)"),
        ))
    }

    /// `UNISOLATEOBJECTS`: clear the session hidden set.
    pub(crate) fn unisolate_objects(
        &self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        require_none_payload(command)?;
        let _ = self.document(command)?;
        let cleared = session.hidden_entities.len();
        session.hidden_entities.clear();
        session.begin_selecting();
        Ok(selection_outcome(
            "unisolateobjects.result".into(),
            format!("UNISOLATEOBJECTS: restored {cleared} hidden object(s)"),
        ))
    }

    fn document(&self, command: &Command) -> CadResult<&crate::Document> {
        let document = self
            .workspace
            .documents
            .get(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        if document.id != command.document {
            return Err(CadError::StaleResult);
        }
        Ok(document)
    }
}
