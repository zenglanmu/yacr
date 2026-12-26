#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// Apply one `PARAM` op to the open document.
    ///
    /// The selection is read at apply time for `Bind`/`Unbind`, so a stale UI
    /// cannot retarget another element.
    pub(crate) fn param_command(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::Param(op) = &command.payload else {
            return Err(CadError::InvalidInput(
                "param.invalid_payload: PARAM needs a Param { op } payload".into(),
            ));
        };

        let document_id = command.document;
        let drawing = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .clone();

        let label = op.label();
        match op {
            crate::command_payload::ParamOp::Config { name } => {
                return self.param_config(document_id, drawing, name.clone());
            }
            crate::command_payload::ParamOp::ConfigCreate { .. }
            | crate::command_payload::ParamOp::ConfigRename { .. }
            | crate::command_payload::ParamOp::ConfigDelete { .. }
            | crate::command_payload::ParamOp::ConfigDesc { .. }
            | crate::command_payload::ParamOp::ConfigSet { .. }
            | crate::command_payload::ParamOp::ConfigUnset { .. }
            | crate::command_payload::ParamOp::ConfigSuppress { .. }
            | crate::command_payload::ParamOp::ConfigUnsuppress { .. }
            | crate::command_payload::ParamOp::ConfigParent { .. } => {
                return self.param_config_edit(document_id, drawing, op);
            }
            _ => {}
        }
        if matches!(
            op,
            crate::command_payload::ParamOp::Bind { .. }
                | crate::command_payload::ParamOp::Unbind { .. }
        ) && session.selection.refs().is_empty()
        {
            return Err(CadError::InvalidInput(
                "property.selection_empty: select at least one element to bind".into(),
            ));
        }
        let mut param_patches: Vec<ParamPatch> = Vec::new();
        let mut binding_patches: Vec<ParamBindingPatch> = Vec::new();
        op.plan(
            drawing.as_ref(),
            session,
            command,
            &mut param_patches,
            &mut binding_patches,
        )?;

        if param_patches.is_empty() && binding_patches.is_empty() {
            return Ok(unchanged_outcome(format!(
                "PARAM {label}: nothing to change"
            )));
        }

        let transaction = next_transaction_id();
        let reason = format!("param {label}");
        let mut candidate = drawing.as_ref().clone();
        let outcome = candidate.apply_parametric_update(
            &reason,
            transaction,
            &param_patches,
            &binding_patches,
        )?;

        // The revision is the honest no-op test: a batch whose sides are equal
        // (a rename to the same name) changes nothing and must not be recorded.
        // `ChangeSet::is_empty` only counts object changes, so it would also call
        // a table-only create unchanged.
        if outcome.changes.after == outcome.changes.before {
            return Ok(unchanged_outcome(format!(
                "PARAM {label}: nothing to change"
            )));
        }

        // Fill the `after` side of every binding patch from the committed
        // candidate. The forward bind stores the derived geometry; a forward
        // unbind stores the kept last-good geometry. Replay installs these
        // verbatim, so undoing a bind restores the pre-bind geometry without a
        // duplicate entity row in the history step.
        for patch in &mut binding_patches {
            patch.after_geometry = candidate
                .entity(patch.id)
                .map(|entity| entity.geometry.clone());
        }

        let ParametricOutcome {
            changes,
            updated,
            diagnostics,
            ..
        } = outcome;
        let objects: Vec<ObjectId> = updated.iter().map(|id| ObjectId(id.0)).collect();
        let diagnostics = diagnostics
            .into_iter()
            .map(|diagnostic| Diagnostic {
                object: diagnostic.entity.map(|id| ObjectId(id.0)),
                code: diagnostic.code.into(),
                message: diagnostic.detail,
            })
            .collect();
        self.publish_candidate_with_params(
            document_id,
            candidate,
            DrawingUndoRecord::entity_only(changes.transaction, reason, Vec::new()),
            param_patches,
            binding_patches,
        )?;

        Ok(CommandOutcome {
            objects,
            changes: Some(Arc::new(changes)),
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }
    /// `PARAM CONFIG`: switch the runtime evaluation overlay.
    ///
    /// **Not undoable.** No history patch type exists for "which configuration
    /// was active", so this path publishes the candidate directly and records no
    /// undo step. The derived geometry still lands in one revision and one
    /// `ChangeSet`; a later edit re-derives from the table in force at that time.
    /// A configuration is a runtime evaluation mode, not stored document data.
    fn param_config(
        &mut self,
        document_id: DocumentId,
        drawing: Arc<DrawingDatabase>,
        name: Option<String>,
    ) -> CadResult<CommandOutcome> {
        let reason = match name.as_deref() {
            Some(name) => format!("param config {name}"),
            None => "param config (base)".to_string(),
        };
        let transaction = next_transaction_id();
        let mut candidate = drawing.as_ref().clone();
        let outcome = candidate.set_active_configuration(name, &reason, transaction)?;
        if outcome.changes.after == outcome.changes.before {
            return Ok(unchanged_outcome(format!(
                "PARAM config: {reason} already applies"
            )));
        }
        let ParametricOutcome {
            changes,
            updated,
            diagnostics,
            ..
        } = outcome;
        let objects: Vec<ObjectId> = updated.iter().map(|id| ObjectId(id.0)).collect();
        let diagnostics = diagnostics
            .into_iter()
            .map(|diagnostic| Diagnostic {
                object: diagnostic.entity.map(|id| ObjectId(id.0)),
                code: diagnostic.code.into(),
                message: diagnostic.detail,
            })
            .collect();
        let document = self
            .workspace
            .documents
            .get_mut(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        document.drawing = Arc::new(candidate);
        Ok(CommandOutcome {
            objects,
            changes: Some(Arc::new(changes)),
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }
    /// `PARAM CONFIGNEW|CONFIGRENAME|CONFIGDELETE|CONFIGDESC|CONFIGSET|CONFIGUNSET|
    /// CONFIGSUPPRESS|CONFIGUNSUPPRESS|CONFIGPARENT`: stored configuration-table
    /// edits.
    ///
    /// The caller builds the next table from the current one; the database's
    /// [`DrawingDatabase::apply_param_config_table_with_rederive`] validates the
    /// whole table and the selection before anything mutates. Create/rename/
    /// non-active delete/description edits never change the effective table, so
    /// they keep the `ChangeSet` `TableKind::Configurations`-only with no object
    /// changes. Override edits (`CONFIGSET`/`CONFIGUNSET`), suppression edits
    /// (`CONFIGSUPPRESS`/`CONFIGUNSUPPRESS`) and parent-link edits
    /// (`CONFIGPARENT`) change the active effective table: the bound geometry
    /// is re-derived **in the same revision** as the table edit, the command
    /// outcome reports the rewritten entity ids as `objects` and carries the
    /// `param.blocked`/`param.suppressed` diagnostics. An edit that changes
    /// only a non-active configuration (or any edit while no configuration is
    /// active) does not move geometry. `CONFIGPARENT` validates that the new
    /// parent exists (`param.unknown_config`) and that the link would not close
    /// a parent cycle (`param.config_cycle`) before anything is committed.
    /// `CONFIGSET` validates the
    /// override against the base row's kind and the base table's references and
    /// cycles before the next table is committed. Suppression and unsuppression
    /// keep any override stored for the same sequence; suppression wins over a
    /// coexisting override inside one configuration, and unsuppressing returns
    /// to that override (or to the parent chain's value).
    ///
    /// **Not undoable.** There is no configuration-table history patch type yet,
    /// so the candidate is published directly and no history step is pushed, the
    /// same policy as [`Self::param_config`]. The table is stored data, so it is
    /// persisted by the next save; only the undo journal cannot replay it.
    fn param_config_edit(
        &mut self,
        document_id: DocumentId,
        drawing: Arc<DrawingDatabase>,
        op: &crate::command_payload::ParamOp,
    ) -> CadResult<CommandOutcome> {
        let current_active = drawing.active_configuration().map(str::to_string);
        let mut next = drawing.param_configs().clone();
        let mut new_active = current_active.clone();
        let label = op.label();
        match op {
            crate::command_payload::ParamOp::ConfigCreate { name, parent } => {
                let mut config = param::ParamConfig::new(name.clone()).map_err(to_cad)?;
                if let Some(parent) = parent {
                    config = config.with_parent(parent.clone()).map_err(to_cad)?;
                }
                next.insert(config).map_err(to_cad)?;
            }
            crate::command_payload::ParamOp::ConfigRename {
                name,
                next: next_name,
            } => {
                next.rename(name, next_name).map_err(to_cad)?;
                if current_active.as_deref() == Some(name.as_str()) {
                    new_active = Some(next_name.clone());
                }
            }
            crate::command_payload::ParamOp::ConfigDelete { name } => {
                if next.get(name).is_none() {
                    return Err(CadError::InvalidInput(format!(
                        "{}: configuration {name:?} does not exist",
                        param::PARAM_UNKNOWN_CONFIG
                    )));
                }
                if next
                    .rows()
                    .any(|row| row.parent.as_deref() == Some(name.as_str()))
                {
                    return Err(CadError::InvalidInput(format!(
                        "{}: configuration {name:?} is the parent of another configuration",
                        param::PARAM_CONFIG_HAS_CHILDREN
                    )));
                }
                if current_active.as_deref() == Some(name.as_str()) {
                    return Err(CadError::InvalidInput(format!(
                        "{}: configuration {name:?} is the active configuration",
                        param::PARAM_CONFIG_ACTIVE
                    )));
                }
                next.remove(name);
            }
            crate::command_payload::ParamOp::ConfigDesc { name, description } => {
                let config = next.get_mut(name).ok_or_else(|| {
                    CadError::InvalidInput(format!(
                        "{}: configuration {name:?} does not exist",
                        param::PARAM_UNKNOWN_CONFIG
                    ))
                })?;
                config.set_description(description).map_err(to_cad)?;
            }
            crate::command_payload::ParamOp::ConfigSet { name, seq, expr } => {
                let row = drawing.parameters().get(*seq).cloned().ok_or_else(|| {
                    CadError::InvalidInput(format!(
                        "{}: this document has no parameter {}",
                        param::PARAM_UNKNOWN_REFERENCE,
                        seq.0
                    ))
                })?;
                let config = next.get_mut(name).ok_or_else(|| {
                    CadError::InvalidInput(format!(
                        "{}: configuration {name:?} does not exist",
                        param::PARAM_UNKNOWN_CONFIG
                    ))
                })?;
                config.set_override(*seq, expr.clone()).map_err(to_cad)?;
                // `set_override` checks only the expression shape and
                // `apply_param_config_table` only confirms the sequence exists.
                // Probe the base table with the replacement row so a kind
                // mismatch, dangling reference or cycle is refused before the
                // table commits, with the domain's own `param.*` marker.
                let mut probe = drawing.parameters().clone();
                let mut replacement = row;
                replacement.expr = expr.clone();
                probe.insert(replacement).map_err(to_cad)?;
                param::evaluate_table(&probe).map_err(to_cad)?;
            }
            crate::command_payload::ParamOp::ConfigUnset { name, seq } => {
                if drawing.parameters().get(*seq).is_none() {
                    return Err(CadError::InvalidInput(format!(
                        "{}: this document has no parameter {}",
                        param::PARAM_UNKNOWN_REFERENCE,
                        seq.0
                    )));
                }
                let config = next.get_mut(name).ok_or_else(|| {
                    CadError::InvalidInput(format!(
                        "{}: configuration {name:?} does not exist",
                        param::PARAM_UNKNOWN_CONFIG
                    ))
                })?;
                config.clear_override(*seq);
            }
            crate::command_payload::ParamOp::ConfigSuppress { name, seq } => {
                if drawing.parameters().get(*seq).is_none() {
                    return Err(CadError::InvalidInput(format!(
                        "{}: this document has no parameter {}",
                        param::PARAM_UNKNOWN_REFERENCE,
                        seq.0
                    )));
                }
                let config = next.get_mut(name).ok_or_else(|| {
                    CadError::InvalidInput(format!(
                        "{}: configuration {name:?} does not exist",
                        param::PARAM_UNKNOWN_CONFIG
                    ))
                })?;
                // An existing override is deliberately kept: the two entries
                // coexist and `resolve_active` lets suppression win.
                config.suppress(*seq);
            }
            crate::command_payload::ParamOp::ConfigUnsuppress { name, seq } => {
                if drawing.parameters().get(*seq).is_none() {
                    return Err(CadError::InvalidInput(format!(
                        "{}: this document has no parameter {}",
                        param::PARAM_UNKNOWN_REFERENCE,
                        seq.0
                    )));
                }
                let config = next.get_mut(name).ok_or_else(|| {
                    CadError::InvalidInput(format!(
                        "{}: configuration {name:?} does not exist",
                        param::PARAM_UNKNOWN_CONFIG
                    ))
                })?;
                config.unsuppress(*seq);
            }
            crate::command_payload::ParamOp::ConfigParent { name, parent } => {
                if next.get(name).is_none() {
                    return Err(CadError::InvalidInput(format!(
                        "{}: configuration {name:?} does not exist",
                        param::PARAM_UNKNOWN_CONFIG
                    )));
                }
                if let Some(parent_name) = parent {
                    if next.get(parent_name).is_none() {
                        return Err(CadError::InvalidInput(format!(
                            "{}: configuration {name:?} names unknown parent {parent_name:?}",
                            param::PARAM_UNKNOWN_CONFIG
                        )));
                    }
                    // A new cycle must pass through the configuration being
                    // edited (the stored table is already acyclic): walk the
                    // new parent's own parent chain and refuse when it reaches
                    // `name`. The refusal carries the same marker and message
                    // shape as `ParamConfigTable::validate`, and nothing is
                    // written because the check runs before `set_parent`.
                    let mut cursor = Some(parent_name.as_str());
                    let mut seen = std::collections::BTreeSet::new();
                    while let Some(current) = cursor {
                        if current == name.as_str() {
                            return Err(CadError::InvalidInput(format!(
                                "{}: configuration {name:?} is part of a parent cycle",
                                param::PARAM_CONFIG_CYCLE
                            )));
                        }
                        if !seen.insert(current) {
                            break;
                        }
                        cursor = next
                            .get(current)
                            .and_then(|config| config.parent.as_deref());
                    }
                }
                let config = next.get_mut(name).ok_or_else(|| {
                    CadError::InvalidInput(format!(
                        "{}: configuration {name:?} does not exist",
                        param::PARAM_UNKNOWN_CONFIG
                    ))
                })?;
                config.set_parent(parent.clone()).map_err(to_cad)?;
            }
            _ => {
                return Err(CadError::Invariant(
                    "only configuration-table ops reach param_config_edit".into(),
                ));
            }
        }
        if next == *drawing.param_configs() && new_active == current_active {
            return Ok(unchanged_outcome(format!(
                "PARAM {label}: nothing to change"
            )));
        }
        let reason = format!("param {label}");
        let transaction = next_transaction_id();
        let mut candidate = drawing.as_ref().clone();
        let outcome = candidate.apply_param_config_table_with_rederive(
            next,
            new_active,
            transaction,
            &reason,
        )?;
        let ParametricOutcome {
            changes,
            updated,
            diagnostics,
            ..
        } = outcome;
        let objects: Vec<ObjectId> = updated.iter().map(|id| ObjectId(id.0)).collect();
        let diagnostics = diagnostics
            .into_iter()
            .map(|diagnostic| Diagnostic {
                object: diagnostic.entity.map(|id| ObjectId(id.0)),
                code: diagnostic.code.into(),
                message: diagnostic.detail,
            })
            .collect();
        let document = self
            .workspace
            .documents
            .get_mut(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        document.drawing = Arc::new(candidate);
        Ok(CommandOutcome {
            objects,
            changes: Some(Arc::new(changes)),
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }
    /// `-PARAMETERS`: the command-line Parameter Manager list.
    ///
    /// Read-only: it evaluates the table under the active configuration and
    /// reports one line per stored row plus the explicit "solver-driven
    /// constraint parameters are not modeled" boundary: this build implements no
    /// geometric/dimensional constraint solver, so the Parameters Manager owns
    /// the user-parameter table only. No transaction, revision bump or undo
    /// entry.
    ///
    /// A returned value is the **effective** one; a row the active configuration
    /// suppresses has no effective value, so it reports `n/a` instead of a
    /// fabricated number.
    pub(crate) fn param_list_report(&self, command: &Command) -> CadResult<CommandOutcome> {
        if !matches!(command.payload, CommandPayload::None) {
            return Err(CadError::InvalidInput(
                "param.invalid_payload: -PARAMETERS takes no payload".into(),
            ));
        }
        let drawing = self
            .workspace
            .documents
            .get(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .clone();
        let status = drawing.param_config_status()?;
        let values = drawing.param_values()?;
        let mut diagnostics = Vec::new();
        let active = match status.name.as_deref() {
            Some(name) => format!(" under configuration {name:?}"),
            None => String::new(),
        };
        diagnostics.push(Diagnostic {
            object: None,
            code: "param.list".into(),
            message: format!(
                "-PARAMETERS: {} user parameter(s){active}",
                drawing.parameters().len()
            ),
        });
        for row in drawing.parameters().rows() {
            let status_token = if status.suppressed.contains(&row.seq) {
                "suppressed"
            } else if status.overridden.contains(&row.seq) {
                "overridden"
            } else {
                "inherited"
            };
            let value = match values.get(row.seq) {
                Some(value) => format!("{:.6}", value.value),
                None => "n/a (suppressed)".to_string(),
            };
            let unit = row
                .unit
                .or_else(|| row.kind.canonical_unit())
                .map(|unit| unit.token())
                .unwrap_or("");
            diagnostics.push(Diagnostic {
                object: None,
                code: "param.row".into(),
                message: format!(
                    "  seq {}  {}  {} {}  = {}  ({status_token})",
                    row.seq.0,
                    row.name,
                    row.kind.token(),
                    unit,
                    value
                ),
            });
        }
        diagnostics.push(Diagnostic {
            object: None,
            code: "param.constraint_not_modeled".into(),
            message: "PARAMETERS: dimensional/geometric constraint parameters are solver-driven \
                      and are not modeled by this build; only the user-parameter table above \
                      exists"
                .into(),
        });
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes: None,
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }
}
impl crate::command_payload::ParamOp {
    /// The undo label / transaction reason for this op.
    pub(crate) fn label(&self) -> &'static str {
        match self {
            Self::Create { .. } => "create",
            Self::SetValue { .. } => "set",
            Self::Config { .. } => "config",
            Self::ConfigCreate { .. } => "configcreate",
            Self::ConfigRename { .. } => "configrename",
            Self::ConfigDelete { .. } => "configdelete",
            Self::ConfigDesc { .. } => "configdesc",
            Self::ConfigSet { .. } => "configset",
            Self::ConfigUnset { .. } => "configunset",
            Self::ConfigSuppress { .. } => "configsuppress",
            Self::ConfigUnsuppress { .. } => "configunsuppress",
            Self::ConfigParent { .. } => "configparent",
            Self::Delete { .. } => "delete",
            Self::Rename { .. } => "rename",
            Self::Bind { .. } => "bind",
            Self::Unbind { .. } => "unbind",
        }
    }

    /// Turn one op into the before/after patch lists (validated by the database).
    fn plan(
        &self,
        drawing: &DrawingDatabase,
        session: &SessionState,
        command: &Command,
        param_patches: &mut Vec<ParamPatch>,
        binding_patches: &mut Vec<ParamBindingPatch>,
    ) -> CadResult<()> {
        match self {
            Self::Create { name, kind, expr } => {
                let seq = match drawing.parameters().seqs().max() {
                    Some(seq) => ParamSeq(seq.0 + 1),
                    None => ParamSeq(1),
                };
                let row = ParamRow::new(seq, name.clone(), *kind, expr.clone()).map_err(to_cad)?;
                param_patches.push(ParamPatch {
                    seq,
                    before: None,
                    after: Some(row),
                });
            }
            Self::SetValue { seq, expr } => {
                let row = drawing.parameters().get(*seq).cloned().ok_or_else(|| {
                    CadError::InvalidInput(format!(
                        "param.unknown_reference: this document has no parameter {}",
                        seq.0
                    ))
                })?;
                // A base-row edit cannot change a value the active configuration
                // overrides or suppresses: the derived value comes from the
                // overlay. Refuse by name instead of reporting a write with no
                // visible effect (the same rule as the `param.<name>` property
                // write).
                let status = drawing.param_config_status()?;
                if let Some(config) = status.name.as_deref() {
                    if status.overridden.contains(seq) {
                        return Err(CadError::InvalidInput(format!(
                            "param.config_override: parameter {} is overridden by configuration \
                             {config}",
                            seq.0
                        )));
                    }
                    if status.suppressed.contains(seq) {
                        return Err(CadError::InvalidInput(format!(
                            "param.config_override: parameter {} is suppressed by configuration \
                             {config}",
                            seq.0
                        )));
                    }
                }
                let mut after = row.clone();
                after.expr = expr.clone();
                // Structural validation only (empty name, expression shape/budget);
                // the dimension and reference checks belong to the merged write
                // path, which evaluates the whole table before committing.
                after.validate().map_err(to_cad)?;
                param_patches.push(ParamPatch {
                    seq: *seq,
                    before: Some(row),
                    after: Some(after),
                });
            }
            Self::Config { .. } => {
                return Err(CadError::Invariant(
                    "a configuration op is handled before the patch planner".into(),
                ));
            }
            Self::ConfigCreate { .. }
            | Self::ConfigRename { .. }
            | Self::ConfigDelete { .. }
            | Self::ConfigDesc { .. }
            | Self::ConfigSet { .. }
            | Self::ConfigUnset { .. }
            | Self::ConfigSuppress { .. }
            | Self::ConfigUnsuppress { .. }
            | Self::ConfigParent { .. } => {
                return Err(CadError::Invariant(
                    "a configuration-table op is handled before the patch planner".into(),
                ));
            }
            Self::Delete { seq } => {
                let row = drawing.parameters().get(*seq).cloned().ok_or_else(|| {
                    CadError::InvalidInput(format!(
                        "param.unknown_reference: this document has no parameter {}",
                        seq.0
                    ))
                })?;
                refuse_if_referenced(drawing, *seq)?;
                param_patches.push(ParamPatch {
                    seq: *seq,
                    before: Some(row),
                    after: None,
                });
            }
            Self::Rename { seq, name } => {
                let row = drawing.parameters().get(*seq).cloned().ok_or_else(|| {
                    CadError::InvalidInput(format!(
                        "param.unknown_reference: this document has no parameter {}",
                        seq.0
                    ))
                })?;
                let renamed = ParamRow {
                    seq: row.seq,
                    name: name.clone(),
                    kind: row.kind,
                    unit: row.unit,
                    expr: row.expr.clone(),
                };
                renamed.validate().map_err(to_cad)?;
                param_patches.push(ParamPatch {
                    seq: *seq,
                    before: Some(row),
                    after: Some(renamed),
                });
            }
            Self::Bind { slots } => {
                for reference in session.selection.refs() {
                    let id = reference.entity;
                    super::super::properties::ensure_addressable(drawing, command, reference)?;
                    let before = drawing.param_bindings(id).cloned();
                    let mut after = before.clone().unwrap_or_default();
                    for (slot, expr) in slots {
                        after.insert(slot.clone(), expr.clone()).map_err(to_cad)?;
                    }
                    push_binding_patch(binding_patches, drawing, id, before, after);
                }
            }
            Self::Unbind { slots } => {
                for reference in session.selection.refs() {
                    let id = reference.entity;
                    super::super::properties::ensure_addressable(drawing, command, reference)?;
                    let before = drawing.param_bindings(id).cloned();
                    let mut after = before.clone().unwrap_or_default();
                    for slot in slots {
                        after.remove(slot);
                    }
                    push_binding_patch(binding_patches, drawing, id, before, after);
                }
            }
        }
        Ok(())
    }
}
