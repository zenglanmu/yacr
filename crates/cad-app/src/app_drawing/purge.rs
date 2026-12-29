impl Application {
    /// `PURGE` / `-PURGE` / `PURGE <KIND> [<name>...]`: remove unused named
    /// objects through the sanctioned delete paths.
    ///
    /// Layer rows go through [`Self::layer_command_without_history`] with the
    /// ordinary `DELETELAYER` payload, so the active-layer fallback and override
    /// cleanup are the existing ones while PURGE keeps its documented
    /// non-undoable layer behaviour (it is out of scope for the one-step layer
    /// lane). Each non-default layer is reported as removed or refused (an in-use
    /// layer is refused by the database).
    ///
    /// Block definitions, text styles, linetypes, dimension styles and
    /// multileader styles are removed through the database's validated delete
    /// batches, staged as **one batch** so a single invocation is one transaction
    /// / **one undo step** (undo restores the rows and every purged block
    /// member). Material rows use the document material document's own write
    /// lane, one transaction / one undo step of their own; empty groups use the
    /// group table's own commit lane, one transaction / one undo step of their
    /// own. A row that is in use, a protected default or the session's current
    /// style is a named per-object refusal that removes nothing:
    ///
    /// | kind | refusal |
    /// | --- | --- |
    /// | block | `block.in_use` — an `INSERT` outside the definition |
    /// | style | `style.in_use` (entity / DIMSTYLE / MLEADERSTYLE), `style.standard_undeletable` or `style.current_undeletable` |
    /// | linetype | `linetype.in_use` (layer row / entity name) or `linetype.continuous_undeletable` |
    /// | dimstyle | `dimstyle.in_use` (dimension), `dimstyle.standard_undeletable` or `dimstyle.current_undeletable` |
    /// | mleaderstyle | `mleaderstyle.in_use` (multileader), `mleaderstyle.standard_undeletable` or `mleaderstyle.current_undeletable` |
    /// | material | `material.in_use` (entity or face assignment) |
    /// | group | `group.in_use` (the group still holds members) |
    ///
    /// The named form resolves each name against the drawing's own table with
    /// the same exact-then-unique case-insensitive rule `RENAME` uses, so an
    /// unknown (`<kind>.unknown`), ambiguous (`<kind>.ambiguous`) or empty
    /// (`<kind>.name_empty`) name is a stable refusal rather than a silent skip.
    /// Duplicate names in one line are applied once.
    pub(crate) fn purge(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let (target, requested_names): (PurgeTarget, Option<&[String]>) = match &command.payload {
            CommandPayload::None => (PurgeTarget::All, None),
            CommandPayload::Purge(target) => (*target, None),
            CommandPayload::PurgeNamed(target, names) => {
                if matches!(*target, PurgeTarget::All) {
                    return Err(CadError::InvalidInput(
                        "PURGE named form needs LAYER, BLOCK, STYLE, LINETYPE, DIMSTYLE, \
                         MLEADERSTYLE, MATERIAL or GROUP"
                            .into(),
                    ));
                }
                if names.is_empty() {
                    return Err(CadError::InvalidInput(
                        "PURGE <KIND> <name>... needs at least one object name".into(),
                    ));
                }
                (*target, Some(names.as_slice()))
            }
            _ => {
                return Err(CadError::InvalidInput(
                    "PURGE takes no payload or one named kind".into(),
                ))
            }
        };
        let mut diagnostics = Vec::new();
        let mut changes: Option<Arc<ChangeSet>> = None;

        // 1. Layer rows: unchanged (the `DELETELAYER` path, no history).
        let mut layers_removed = 0usize;
        if matches!(target, PurgeTarget::All | PurgeTarget::Layer) {
            let drawing = document_drawing(self, command)?;
            let names: Vec<String> = match requested_names {
                Some(names) => unique_names(names),
                None => drawing
                    .layers()
                    .filter(|layer| layer.name != DEFAULT_LAYER_NAME)
                    .map(|layer| layer.name.clone())
                    .collect(),
            };
            for name in names {
                let inner = with_payload(
                    command,
                    CommandId::DeleteLayer,
                    CommandPayload::DeleteLayer {
                        layer: name.clone(),
                    },
                );
                match self.layer_command_without_history(session, &inner) {
                    Ok(outcome) => {
                        layers_removed += 1;
                        changes = merge_changes(changes, outcome.changes);
                        diagnostics.extend(outcome.diagnostics);
                        diagnostics.push(Diagnostic {
                            object: None,
                            code: "purge.layer_removed".into(),
                            message: format!("PURGE: removed unused layer '{name}'"),
                        });
                    }
                    Err(error) => diagnostics.push(Diagnostic {
                        object: None,
                        code: "purge.layer_refused".into(),
                        message: format!(
                            "PURGE: layer '{name}' was not removed: {}",
                            refusal_text(&error)
                        ),
                    }),
                }
            }
        }

        // 2. Block / style / linetype tables: one batch, one undo step.
        let kinds = purge_table_kinds(target);
        let mut tables_removed = 0usize;
        if !kinds.is_empty() {
            let (removed, table_changes, table_diagnostics) =
                self.purge_named_tables(session, command, &kinds, requested_names)?;
            tables_removed = removed;
            changes = merge_changes(changes, table_changes);
            diagnostics.extend(table_diagnostics);
        }

        // 3. Materials: the material table has its own commit lane, so this is
        // one transaction / one undo step of its own.
        let mut materials_removed = 0usize;
        if matches!(target, PurgeTarget::All | PurgeTarget::Material) {
            let (removed, material_changes, material_diagnostics) =
                self.purge_materials(command, requested_names)?;
            materials_removed = removed;
            changes = merge_changes(changes, material_changes);
            diagnostics.extend(material_diagnostics);
        }

        // 4. Empty groups: the group table has its own commit lane, so this is
        // one transaction / one undo step of its own.
        let mut groups_removed = 0usize;
        if matches!(target, PurgeTarget::All | PurgeTarget::Group) {
            let (removed, group_changes, group_diagnostics) =
                self.purge_groups(command, requested_names)?;
            groups_removed = removed;
            changes = merge_changes(changes, group_changes);
            diagnostics.extend(group_diagnostics);
        }

        let total_removed = layers_removed + tables_removed + materials_removed + groups_removed;
        diagnostics.push(Diagnostic {
            object: None,
            code: if total_removed == 0 {
                "purge.none".into()
            } else {
                "purge.summary".into()
            },
            message: format!(
                "PURGE: {layers_removed} unused layer row(s) removed (layer deletions are not \
                 undoable), {tables_removed} unused block/style/linetype/dimstyle/mleaderstyle \
                 row(s) removed in one undo step, {materials_removed} unused material row(s) \
                 removed in their own undo step, and {groups_removed} unused empty group row(s) \
                 removed in their own undo step"
            ),
        });
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes,
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }
}
