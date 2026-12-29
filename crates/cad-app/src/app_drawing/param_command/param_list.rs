impl Application {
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
