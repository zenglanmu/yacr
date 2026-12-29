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
