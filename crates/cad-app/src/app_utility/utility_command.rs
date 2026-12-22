#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// Dispatch the write/session half of the utility batch.
    pub(crate) fn utility_command(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        match command.id {
            CommandId::Purge => self.purge(session, command),
            CommandId::Rename => self.rename(session, command),
            CommandId::MRedo => self.mredo(session, command),
            CommandId::Multiple => self.multiple(session, command),
            other => Err(CadError::Invariant(format!(
                "not a utility command: {other:?}"
            ))),
        }
    }

    /// Dispatch the read-only half of the utility batch.
    pub(crate) fn utility_report(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        match command.id {
            CommandId::SetVar => match &command.payload {
                CommandPayload::MaxActiveViewports(value) => {
                    self.set_max_active_viewports_command(session, command, *value)
                }
                CommandPayload::LayerSettings(write) => {
                    self.write_layer_setting_command(session, command, write)
                }
                _ => self.setvar_report(session, command),
            },
            CommandId::Time => self.time_report(command),
            CommandId::DbList => self.dblist_report(command),
            CommandId::TreeStat => self.treestat_report(command),
            other => Err(CadError::Invariant(format!(
                "not a utility report: {other:?}"
            ))),
        }
    }

    /// `RENAME LAYER` reuses the ordinary `RENAMELAYER` command (same database
    /// write, same refusals for unknown, duplicate and illegal names). The three
    /// style tables use the shared style-table batch and `BLOCK` the block-row
    /// patch; `LINETYPE` renames the table row and cascades every stored name
    /// reference in the same revision.
    fn rename(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::Rename(rename) = &command.payload else {
            return Err(CadError::InvalidInput(
                "RENAME needs `RENAME <kind> <old> <new>`".into(),
            ));
        };
        match rename.kind {
            NamedObjectKind::Layer => {
                let inner = with_payload(
                    command,
                    CommandId::RenameLayer,
                    CommandPayload::RenameLayer {
                        layer: rename.old.clone(),
                        name: rename.new.clone(),
                    },
                );
                self.layer_command(session, &inner)
            }
            // The three style tables now have a post-import write API, so their
            // rename is the same one-transaction/one-undo path the commands use.
            NamedObjectKind::Style => self.apply_style_table_op(
                session,
                command,
                crate::command_payload::StyleTableKind::TextStyle,
                crate::command_payload::StyleTableOp::Rename {
                    old: rename.old.clone(),
                    new: rename.new.clone(),
                },
            ),
            NamedObjectKind::DimStyle => self.apply_style_table_op(
                session,
                command,
                crate::command_payload::StyleTableKind::DimStyle,
                crate::command_payload::StyleTableOp::Rename {
                    old: rename.old.clone(),
                    new: rename.new.clone(),
                },
            ),
            NamedObjectKind::MLeaderStyle => self.apply_style_table_op(
                session,
                command,
                crate::command_payload::StyleTableKind::MLeaderStyle,
                crate::command_payload::StyleTableOp::Rename {
                    old: rename.old.clone(),
                    new: rename.new.clone(),
                },
            ),
            NamedObjectKind::Block => {
                self.rename_block_command(session, command, &rename.old, &rename.new)
            }
            NamedObjectKind::Linetype => {
                self.rename_linetype_command(session, command, &rename.old, &rename.new)
            }
        }
    }

    /// `RENAME LINETYPE <old> <new>`: rename one linetype table row.
    ///
    /// The table write and its cascade are one [`cad_db`] batch
    /// ([`cad_db::DrawingDatabase::apply_linetype_rename`]): the row's name, every
    /// layer attribute that names the old linetype and every entity whose
    /// explicit linetype keeps the name are retargeted in the same revision, so a
    /// later save/export can never contain a dangling linetype name.
    ///
    /// Refusals (nothing written, no revision, no history): unknown and ambiguous
    /// names (`linetype.unknown`/`linetype.ambiguous`), an empty/illegal new name
    /// (`linetype.name_empty`/`linetype.name_illegal_char`), a duplicate
    /// (`linetype.duplicate_name`), the drawing default `Continuous`
    /// (`linetype.continuous_unrenameable` — it is the implicit value of every
    /// layer row without stored attributes) and Viewer mode
    /// ([`CadError::PermissionDenied`]). Renaming to the stored spelling is an
    /// authoritative no-op (`rename.unchanged`) that records nothing.
    fn rename_linetype_command(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        old: &str,
        new: &str,
    ) -> CadResult<CommandOutcome> {
        use crate::app_reports_ext::{diagnostic, report_outcome};

        if session.app_mode() == AppMode::Viewer {
            return Err(CadError::PermissionDenied);
        }
        let drawing = document_drawing(self, command)?;
        let id = crate::app_drawing::resolve_unique(
            "linetype",
            "linetype",
            old,
            drawing
                .linetypes()
                .map(|row| (row.id, row.name.clone()))
                .collect(),
        )?;
        let before = drawing.linetype(id).cloned().ok_or_else(|| {
            CadError::InvalidInput(format!(
                "linetype.unknown: this drawing has no linetype named '{}'",
                old.trim()
            ))
        })?;
        let trimmed = new.trim();
        if before.name == trimmed {
            return Ok(report_outcome(vec![diagnostic(
                "rename.unchanged",
                format!(
                    "RENAME LINETYPE: '{}' already has that name; nothing changed",
                    before.name
                ),
            )]));
        }
        // Count the cascade from the current state so the report describes what
        // the batch really retargeted, never a guess.
        let layer_refs = drawing
            .layers()
            .filter(|layer| {
                drawing
                    .layer_attributes(layer.id)
                    .linetype
                    .eq_ignore_ascii_case(&before.name)
            })
            .count();
        let entity_refs = drawing
            .entities()
            .filter(|entity| {
                matches!(
                    &drawing.entity_render_attributes(entity.id).linetype,
                    cad_db::EntityLineType::Explicit { name, .. }
                        if name.eq_ignore_ascii_case(&before.name)
                )
            })
            .count();

        let mut after = before.clone();
        after.name = trimmed.to_string();
        let transaction = next_transaction_id();
        let mut candidate = drawing.as_ref().clone();
        let change_set = candidate.apply_linetype_rename("rename linetype", transaction, &after)?;
        let stored = candidate.linetype(id).cloned().ok_or_else(|| {
            CadError::Invariant("the renamed linetype row vanished after the write".into())
        })?;
        self.publish_candidate_with_linetypes(
            command.document,
            candidate,
            cad_history::DrawingUndoRecord {
                transaction,
                label: "rename linetype".to_string(),
                patches: Vec::new(),
                block_patches: Vec::new(),
                layer_patches: Vec::new(),
                layout_patches: Vec::new(),
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                merge_key: None,
            },
            vec![cad_history::linetype_patch(
                id,
                Some(before.clone()),
                Some(stored.clone()),
            )],
        )?;
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![diagnostic(
                "rename.linetype",
                format!(
                    "RENAME LINETYPE: renamed '{}' to '{}' and retargeted {layer_refs} layer \
                     row(s) and {entity_refs} entity attribute reference(s) in the same \
                     transaction (one undo step)",
                    before.name, stored.name
                ),
            )],
            measurement: None,
            point_report: None,
        })
    }

    /// `MREDO [n]`: apply up to `n` existing redo records.
    fn mredo(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let requested = match &command.payload {
            CommandPayload::None => 1,
            CommandPayload::MRedo(count) => *count,
            _ => {
                return Err(CadError::InvalidInput(
                    "MREDO takes one positive integer or no argument".into(),
                ))
            }
        };
        if requested == 0 {
            return Err(CadError::InvalidInput(
                "mredo.count: MREDO needs a positive number of steps".into(),
            ));
        }
        if !self.can_redo(&command.document) {
            return Err(CadError::InvalidInput(
                "mredo.empty: there is no redo record to apply in this document".into(),
            ));
        }

        let mut done = 0u32;
        let mut changes = None;
        while done < requested && self.can_redo(&command.document) {
            let outcome = self.redo(command)?;
            self.reconcile_selection(session);
            changes = outcome.changes;
            done += 1;
        }
        let code = if done == requested {
            "mredo.applied"
        } else {
            "mredo.partial"
        };
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes,
            diagnostics: vec![Diagnostic {
                object: None,
                code: code.into(),
                message: format!(
                    "MREDO: applied {done} existing redo record(s) of {requested} requested; \
                     each step is one ordinary redo history move"
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// `MULTIPLE [command]`: record the session repeat flag.
    ///
    /// The flag is real session state, but this host has no command repeat loop.
    /// The command therefore reports both the arming and the named boundary; it
    /// never claims that anything was repeated.
    /// `MULTIPLE [command]`: arm the bounded capture repeat loop.
    ///
    /// The armed command repeats through the one capture-confirm funnel
    /// ([`crate::host::HostController::confirm_draw`]) until `Esc`/`CANCEL`, a
    /// failed re-start or [`crate::MULTIPLE_MAX_REPEATS`]. Only an interactive
    /// draw/edit capture command can repeat; a one-shot command is refused by
    /// name **without arming** (the previous arm, if any, is unchanged).
    fn multiple(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let target = match &command.payload {
            CommandPayload::None => None,
            CommandPayload::Multiple(target) => target.clone(),
            _ => {
                return Err(CadError::InvalidInput(
                    "MULTIPLE takes one command name or no argument".into(),
                ))
            }
        };
        if let Some(target) = &target {
            if !crate::DrawToolKind::is_capture_command(target.command) {
                return Err(CadError::Unsupported(format!(
                    "multiple.not_repeatable: '{}' does not start an interactive draw/edit \
                     capture, so this build cannot repeat it until canceled; nothing was armed",
                    target.selector
                )));
            }
            session.arm_multiple(Some(target.command));
        } else {
            session.arm_multiple(None);
        }
        let label = target
            .as_ref()
            .map(|target| target.selector.as_str())
            .unwrap_or("the next draw/edit capture command");
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes: None,
            diagnostics: vec![Diagnostic {
                object: None,
                code: "multiple.armed".into(),
                message: format!(
                    "MULTIPLE: {label} repeats after each successful confirm until CANCEL/Esc (or \
                     the {limit}-repetition guard); session state only, nothing was written",
                    limit = crate::MULTIPLE_MAX_REPEATS
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
