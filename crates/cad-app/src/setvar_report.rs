
impl Application {
    /// `SETVAR <name>`: report one modelled variable's current value.
    ///
    /// A name outside the closed set is the stable `setvar.unknown_variable`
    /// refusal (unchanged); a modelled name with no current value is
    /// `setvar.not_stored` with the reason. Nothing is ever printed as a default.
    pub(crate) fn setvar_report(
        &self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::SetVar(name) = &command.payload else {
            return Err(CadError::InvalidInput(
                "setvar.needs_name: SETVAR needs a variable name, e.g. `SETVAR PDMODE`".into(),
            ));
        };
        let name = name.trim().to_ascii_uppercase();
        if !self.workspace.documents.contains_key(&command.document) {
            // No document means no paper layout and no current viewport: the
            // documented `VPLAYEROVERRIDES` read is `0`, never a fabricated
            // viewport. `VPLAYEROVERRIDESMODE` is a session mirror and reports
            // its persisted value with the same no-document note.
            let message = match name.as_str() {
                "VPLAYEROVERRIDES" => Some(
                    "SETVAR VPLAYEROVERRIDES = 0 (integer); no document is open, so there is \
                     no paper layout or current viewport"
                        .to_string(),
                ),
                "VPLAYEROVERRIDESMODE" => Some(format!(
                    "SETVAR VPLAYEROVERRIDESMODE = {} (integer); no document is open, so the \
                     session mirror value is reported",
                    if session.vplayer_overrides_mode() {
                        "1"
                    } else {
                        "0"
                    }
                )),
                "ZOOMWHEEL" => Some(format!(
                    "SETVAR ZOOMWHEEL = {} (integer); no document is open, so the session mirror \
                     value is reported",
                    if session.zoom_wheel_reversed() {
                        "1"
                    } else {
                        "0"
                    }
                )),
                _ => None,
            };
            if let Some(message) = message {
                return Ok(CommandOutcome {
                    objects: Vec::new(),
                    changes: None,
                    diagnostics: vec![Diagnostic {
                        object: None,
                        code: "setvar.value".into(),
                        message,
                    }],
                    measurement: None,
                    point_report: None,
                });
            }
        }
        let drawing = document_drawing(self, command)?;
        let value = modelled_system_variable(&drawing, session, &name).ok_or_else(|| {
            CadError::InvalidInput(format!(
                "setvar.unknown_variable: SETVAR does not model '{name}'; the closed set is {}",
                MODELLED_SYSTEM_VARIABLES.join(", ")
            ))
        })?;
        let (value, kind) = match value {
            ModelledValue::Value(value, kind) => (value, kind),
            ModelledValue::Absent(reason) => return Err(CadError::InvalidInput(reason)),
        };
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes: None,
            diagnostics: vec![Diagnostic {
                object: None,
                code: "setvar.value".into(),
                message: format!("SETVAR {name} = {value} ({kind})"),
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// `SETVAR MAXACTVP <n>`: write the drawing-header `$MAXACTVP` value.
    ///
    /// One header-only revision (`ChangeSet` with an empty object change list)
    /// when the value changes; the already stored value is an authoritative
    /// no-op. The write records no undo step (`cad-history` has no
    /// header-variable patch kind), and Viewer mode may report the value but
    /// not set it.
    pub(crate) fn set_max_active_viewports_command(
        &mut self,
        session: &SessionState,
        command: &Command,
        value: u16,
    ) -> CadResult<CommandOutcome> {
        if session.app_mode() == AppMode::Viewer {
            return Err(CadError::PermissionDenied);
        }
        let document_id = command.document;
        let drawing = document_drawing(self, command)?;
        let mut candidate = drawing.as_ref().clone();
        let changeset = candidate.set_max_act_viewports(
            value,
            crate::app_drawing::next_transaction_id(),
            "set MAXACTVP",
        )?;
        let changed = changeset.before != changeset.after;
        self.workspace
            .documents
            .get_mut(&document_id)
            .ok_or_else(|| CadError::Invariant("document disappeared while publishing".into()))?
            .drawing = Arc::new(candidate);
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes: Some(Arc::new(changeset)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "drawing.maxactvp".into(),
                message: format!(
                    "MAXACTVP: drawing header value is now {value}{}",
                    if changed {
                        ""
                    } else {
                        " (already stored, no change)"
                    }
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// Dispatch one `SYSVARMONITOR` action.
    pub(crate) fn sysvar_monitor(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let action =
            match &command.payload {
                CommandPayload::None => SysVarMonitorAction::List(None),
                CommandPayload::SysVarMonitor(action) => action.clone(),
                _ => return Err(CadError::InvalidInput(
                    "sysvarmonitor.invalid_payload: SYSVARMONITOR takes ADD|REMOVE|LIST <name> or \
                     no payload"
                        .into(),
                )),
            };
        let drawing = document_drawing(self, command)?;
        match action {
            SysVarMonitorAction::Add(name) => {
                let name = watched_name(&name)?;
                let (value, kind) = current_value(&drawing, session, &name)?;
                let added = session.sysvar_monitor.add(name.clone(), value.clone());
                let (code, message) = if added {
                    (
                        "sysvarmonitor.added",
                        format!(
                            "SYSVARMONITOR: monitoring {name} = {value} ({kind}); the monitor is \
                             session state only and nothing was written to the drawing"
                        ),
                    )
                } else {
                    (
                        "sysvarmonitor.already_monitored",
                        format!(
                            "SYSVARMONITOR: {name} is already monitored and its earlier snapshot \
                             was kept; LIST reports a change against that snapshot"
                        ),
                    )
                };
                Ok(report_outcome(vec![diagnostic(code, message)]))
            }
            SysVarMonitorAction::Remove(name) => {
                let name = watched_name(&name)?;
                let _ = current_value(&drawing, session, &name)?;
                let removed = session.sysvar_monitor.remove(&name);
                Ok(report_outcome(vec![diagnostic(
                    if removed {
                        "sysvarmonitor.removed"
                    } else {
                        "sysvarmonitor.not_monitored"
                    },
                    if removed {
                        format!(
                            "SYSVARMONITOR: {name} is no longer monitored; the drawing and the \
                             session value were not changed"
                        )
                    } else {
                        format!("SYSVARMONITOR: {name} was not monitored; nothing changed")
                    },
                )]))
            }
            SysVarMonitorAction::List(Some(name)) => {
                let name = watched_name(&name)?;
                let (value, kind) = current_value(&drawing, session, &name)?;
                if !session.sysvar_monitor.contains(&name) {
                    return Ok(report_outcome(vec![diagnostic(
                        "sysvarmonitor.not_monitored",
                        format!(
                            "SYSVARMONITOR LIST: {name} is not monitored; use `SYSVARMONITOR ADD \
                             {name}` to start watching it"
                        ),
                    )]));
                }
                let snapshot = session
                    .sysvar_monitor
                    .snapshot(&name)
                    .map(str::to_string)
                    .unwrap_or_default();
                let (code, message) = monitor_row(&name, &value, kind, &snapshot);
                session.sysvar_monitor.record(&name, value);
                Ok(report_outcome(vec![
                    diagnostic(code, message),
                    summary(1, "SYSVARMONITOR LIST"),
                ]))
            }
            SysVarMonitorAction::List(None) => {
                let names: Vec<String> =
                    session.sysvar_monitor.names().map(str::to_string).collect();
                if names.is_empty() {
                    return Ok(report_outcome(vec![
                        diagnostic(
                            "sysvarmonitor.no_variables",
                            format!(
                                "SYSVARMONITOR: no variables are monitored; use `SYSVARMONITOR ADD \
                                 <name>` with one of {}",
                                MODELLED_SYSTEM_VARIABLES.join(", ")
                            ),
                        ),
                        summary(0, "SYSVARMONITOR"),
                    ]));
                }
                let mut diagnostics = Vec::with_capacity(names.len() + 1);
                let mut changes = 0usize;
                for name in names {
                    let (value, kind) = current_value(&drawing, session, &name)?;
                    let snapshot = session
                        .sysvar_monitor
                        .snapshot(&name)
                        .map(str::to_string)
                        .unwrap_or_default();
                    let (code, message) = monitor_row(&name, &value, kind, &snapshot);
                    if code == "sysvarmonitor.changed" {
                        changes += 1;
                    }
                    diagnostics.push(diagnostic(code, message));
                    session.sysvar_monitor.record(&name, value);
                }
                diagnostics.push(summary(
                    changes,
                    &format!(
                        "SYSVARMONITOR: {} variable(s) monitored",
                        session.sysvar_monitor.len()
                    ),
                ));
                Ok(report_outcome(diagnostics))
            }
        }
    }
}

/// One monitor row: a change against the snapshot, or the current value.
fn monitor_row(name: &str, value: &str, kind: &str, snapshot: &str) -> (&'static str, String) {
    if snapshot == value {
        (
            "sysvarmonitor.value",
            format!("SYSVARMONITOR LIST: {name} = {value} ({kind}); unchanged since the snapshot"),
        )
    } else {
        (
            "sysvarmonitor.changed",
            format!(
                "SYSVARMONITOR: {name} changed from {snapshot} to {value} ({kind}); the snapshot \
                 was updated"
            ),
        )
    }
}

fn summary(changes: usize, prefix: &str) -> Diagnostic {
    diagnostic(
        "sysvarmonitor.summary",
        format!(
            "{prefix}: {changes} change(s) reported; detection runs only when the monitor is \
             queried, so no background notification is claimed"
        ),
    )
}

/// Normalize and validate the name shape (the modelled closed set is checked by
/// [`current_value`], which carries its own stable refusal).
fn watched_name(name: &str) -> CadResult<String> {
    let name = name.trim().to_ascii_uppercase();
    if name.is_empty() {
        return Err(CadError::InvalidInput(
            "sysvarmonitor.invalid_name: SYSVARMONITOR needs a variable name".into(),
        ));
    }
    Ok(name)
}

/// Read one modelled value, refusing an unmodelled name by name and a modelled
/// name with no current value by its own reason.
fn current_value(
    drawing: &cad_db::DrawingDatabase,
    session: &SessionState,
    name: &str,
) -> CadResult<(String, &'static str)> {
    match modelled_system_variable(drawing, session, name) {
        Some(ModelledValue::Value(value, kind)) => Ok((value, kind)),
        Some(ModelledValue::Absent(reason)) => Err(CadError::InvalidInput(reason)),
        None => Err(CadError::InvalidInput(format!(
            "sysvarmonitor.unknown_variable: SYSVARMONITOR does not model '{name}'; the closed set \
             is {}",
            MODELLED_SYSTEM_VARIABLES.join(", ")
        ))),
    }
}
