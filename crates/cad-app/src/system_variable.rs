impl Application {
    /// Dispatch one `SYSVDLG` form.
    pub(crate) fn system_variable_dialog(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        if let CommandPayload::SysVarDialog(SysVarDialogCommand::Read(name)) = &command.payload {
            if !self.workspace.documents.contains_key(&command.document) {
                let message = if name.trim().eq_ignore_ascii_case("VPLAYEROVERRIDES") {
                    Some(
                        "SYSVDLG VPLAYEROVERRIDES = 0 (integer); no document is open, so there \
                         is no paper layout or current viewport"
                            .to_string(),
                    )
                } else if name.trim().eq_ignore_ascii_case("VPLAYEROVERRIDESMODE") {
                    Some(format!(
                        "SYSVDLG VPLAYEROVERRIDESMODE = {} (integer); no document is open, so \
                         the session mirror value is reported",
                        if session.vplayer_overrides_mode() {
                            "1"
                        } else {
                            "0"
                        }
                    ))
                } else if name.trim().eq_ignore_ascii_case("ZOOMWHEEL") {
                    Some(format!(
                        "SYSVDLG ZOOMWHEEL = {} (integer); no document is open, so the session \
                         mirror value is reported",
                        if session.zoom_wheel_reversed() {
                            "1"
                        } else {
                            "0"
                        }
                    ))
                } else {
                    None
                };
                if let Some(message) = message {
                    return Ok(report_outcome(vec![diagnostic("sysvdlg.value", message)]));
                }
            }
        }
        let drawing = document_drawing(self, command)?;
        match &command.payload {
            CommandPayload::None => Ok(report_outcome(sysvdlg_report(&drawing, session))),
            CommandPayload::SysVarDialog(SysVarDialogCommand::Read(name)) => {
                let name = name.trim().to_ascii_uppercase();
                match modelled_system_variable(&drawing, session, &name) {
                    Some(ModelledValue::Value(value, kind)) => {
                        Ok(report_outcome(vec![diagnostic(
                            "sysvdlg.value",
                            format!("SYSVDLG {name} = {value} ({kind})"),
                        )]))
                    }
                    Some(ModelledValue::Absent(reason)) => Err(CadError::InvalidInput(format!(
                        "sysvdlg.not_stored: {name}: {reason}"
                    ))),
                    None => Err(unknown_variable(&name)),
                }
            }
            CommandPayload::SysVarDialog(SysVarDialogCommand::Apply(assignments)) => {
                self.sysvdlg_apply(session, command, &drawing, assignments)
            }
            _ => Err(CadError::InvalidInput(
                "sysvdlg.invalid_payload: SYSVDLG takes no payload (report), a variable name, a \
                 `<name> <value>` pair, or a RESTORE assignment list"
                    .into(),
            )),
        }
    }

    /// Apply a validated assignment list. All validation happens before the
    /// first mutation; the header values then go through one revision.
    fn sysvdlg_apply(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        drawing: &cad_db::DrawingDatabase,
        assignments: &[SysVarAssignment],
    ) -> CadResult<CommandOutcome> {
        if session.app_mode() == AppMode::Viewer {
            return Err(CadError::PermissionDenied);
        }
        if assignments.is_empty() {
            return Err(CadError::InvalidInput(
                "sysvdlg.empty_apply: there is no variable to apply; nothing was written".into(),
            ));
        }
        let parsed = ParsedAssignments::parse(drawing, session, assignments)?;

        // `CLAYER` resolves to an existing layer in the parse phase; the same
        // current-layer rule the ordinary `SETVAR CLAYER` / active-layer path
        // uses (a locked, frozen or off layer is refused) runs **before** the
        // header patch, so a refused assignment writes nothing.
        if let Some(layer) = parsed.clayer {
            self.ensure_layer_can_be_current(command.document, layer)?;
        }

        // Phase 1: build and apply the header patch. `apply_header_values`
        // validates again, but the parse above already refused everything a
        // user can get wrong, so a failure here is an invariant, not a
        // half-applied restore.
        let mut patch = cad_db::HeaderValuesPatch::default();
        if parsed.point_mode.is_some() || parsed.point_size.is_some() {
            patch.point_display = Some((
                parsed
                    .point_mode
                    .unwrap_or_else(|| drawing.point_display_mode()),
                parsed
                    .point_size
                    .unwrap_or_else(|| drawing.point_display_size()),
            ));
        }
        patch.linetype_scale = parsed.linetype_scale;
        patch.active_annotation_scale = parsed.annotation_scale;
        patch.max_act_viewports = parsed.max_act_viewports;
        patch.insertion_base = parsed.insertion_base;
        patch.limits_min = parsed.limits_min;
        patch.limits_max = parsed.limits_max;
        let changes = if patch.is_empty() {
            None
        } else {
            let transaction = crate::app_drawing::next_transaction_id();
            let mut candidate = drawing.clone();
            let change = candidate.apply_header_values(patch, transaction, "sysvdlg")?;
            let changed = change.before != change.after;
            if changed {
                self.workspace
                    .documents
                    .get_mut(&command.document)
                    .ok_or_else(|| {
                        CadError::Invariant("document disappeared while publishing".into())
                    })?
                    .drawing = Arc::new(candidate);
                Some(Arc::new(change))
            } else {
                None
            }
        };

        // Phase 2: session-only values. Every setter's validation was already
        // run by `ParsedAssignments::parse`, so these calls cannot fail for a
        // user-supplied value.
        if let Some(spacing) = parsed.snap_unit {
            session.set_snap_spacing(spacing)?;
        }
        if let Some(enabled) = parsed.grid {
            session.set_grid_enabled(enabled);
        }
        if let Some(enabled) = parsed.snap {
            session.set_snap_grid_enabled(enabled);
        }
        if let Some(enabled) = parsed.ortho {
            session.set_ortho_enabled(enabled);
        }
        if let Some(mode) = parsed.osnap_mode {
            session.set_osnap_mode(mode)?;
        }
        if let Some(mode) = parsed.qp_mode {
            session.set_qp_mode(i32::from(mode))?;
        }
        if let Some(location) = parsed.qp_location {
            session.set_qp_location(location)?;
        }
        if let Some(value) = parsed.selection_cycling {
            session.set_selection_cycling(i32::from(value))?;
        }
        if let Some(value) = parsed.pickadd {
            session.set_pickadd(i32::from(value))?;
        }
        // The polar-tracking tokens are session-only; `set_autosnap` applies the
        // same `ORTHO` exclusion the `SETVAR` writer does.
        if let Some(bits) = parsed.autosnap {
            session.set_autosnap(bits)?;
        }
        if let Some(increment) = parsed.polar_increment {
            session.set_polar_increment(increment)?;
        }
        if let Some(angles) = parsed.polar_additional {
            session.set_polar_additional(angles)?;
        }
        if let Some(bits) = parsed.polar_mode {
            session.set_polar_mode(bits)?;
        }
        if let Some(distance) = parsed.polar_distance {
            session.set_polar_distance(distance)?;
        }
        if let Some(snap_type) = parsed.snap_type {
            session.set_snap_type(snap_type)?;
        }
        // Round 57: session-only aliases and session-owned tokens. None of them
        // touches the drawing, a revision or the undo history.
        if let Some(layer) = parsed.clayer {
            session.active_layer = layer;
        }
        if let Some(percent) = parsed.viewres {
            session.view_extras.set_viewres(percent)?;
        }
        if let Some(sides) = parsed.polygon_sides {
            session.set_tool_parameter(ToolParameter::PolygonSides, ToolValue::Number(sides))?;
        }
        if let Some(radius) = parsed.fillet_radius {
            session.set_tool_parameter(ToolParameter::FilletRadius, ToolValue::Number(radius))?;
        }
        if let Some(distance) = parsed.chamfer_a {
            session
                .set_tool_parameter(ToolParameter::ChamferDistanceA, ToolValue::Number(distance))?;
        }
        if let Some(distance) = parsed.chamfer_b {
            session
                .set_tool_parameter(ToolParameter::ChamferDistanceB, ToolValue::Number(distance))?;
        }
        if let Some(height) = parsed.text_size {
            session.set_tool_parameter(ToolParameter::TextHeight, ToolValue::Number(height))?;
        }
        if let Some(frames) = parsed.wipeout {
            session.drafting_extras.set_wipeout_frames(frames);
        }
        if let Some(index) = parsed.cvport {
            let SpaceId::Paper(layout) = &session.active_space else {
                return Err(CadError::InvalidInput(
                    "sysvdlg.cvport_requires_paper: CVPORT is a paper-space value; switch to a \
                     paper layout before applying it"
                        .into(),
                ));
            };
            session.set_viewport_marker(*layout, index - 1);
        }
        if let Some(elev) = parsed.elev {
            session.drafting_extras.set_elev(elev)?;
        }
        if let Some(enabled) = parsed.fs_mode {
            session.drafting_extras.set_fs_mode(enabled);
        }
        if let Some(enabled) = parsed.explode_mode {
            session.set_explode_mode(enabled);
        }
        if let Some(aci) = parsed.color_aci {
            session.drafting_extras.set_current_color(aci)?;
        }
        if let Some(linetype) = parsed.linetype {
            session.drafting_extras.set_current_linetype(linetype);
        }
        if let Some(lineweight) = parsed.lineweight {
            session.drafting_extras.set_current_lineweight(lineweight);
        }
        if let Some(transparency) = parsed.transparency {
            session
                .drafting_extras
                .set_current_transparency(transparency);
        }
        if let Some(text_style) = parsed.text_style {
            session.drafting_extras.set_current_text_style(text_style);
        }
        // `HPASSOC`: update the session mirror; the host persists a changed
        // mirror after the command returns through the one settings path.
        if let Some(enabled) = parsed.hatch_assoc {
            session.set_hatch_assoc(enabled);
        }
        // `DIMASSOC`: update the session mirror; the host persists a changed
        // mirror after the command returns through the one settings path.
        if let Some(mode) = parsed.dim_assoc {
            session.set_dim_assoc(mode)?;
        }
        // `HPGAPTOL`: update the session mirror; the host persists a changed
        // mirror after the command returns through the one settings path.
        if let Some(tolerance) = parsed.hpgap_tol {
            session.set_hpgap_tol(tolerance)?;
        }
        // `VPLAYEROVERRIDESMODE`: update the session mirror; the host persists
        // a changed mirror after the command returns through the one settings
        // path (`SETVAR`/single-edit `SYSVDLG` already write through it).
        if let Some(enabled) = parsed.vplayer_overrides_mode {
            session.set_vplayer_overrides_mode(enabled);
        }
        // `ZOOMWHEEL`: update the session mirror; the host persists a changed
        // mirror after the command returns through the one settings path
        // (`SETVAR`/single-edit `SYSVDLG` already write through it).
        if let Some(reversed) = parsed.zoom_wheel {
            session.set_zoom_wheel_reversed(reversed);
        }
        // Layer Settings (minor 76): the four drawing values update the
        // session `file_settings` mirror and the host's existing file-settings
        // sync marks the drawing header dirty. VISRETAIN and XREFOVERRIDE are
        // consumed by the xref merge; LAYEREVAL/LAYERNOTIFY run no evaluation
        // or notification.
        if let Some(value) = parsed.layereval {
            session.set_layereval(value)?;
        }
        if let Some(value) = parsed.layernotify {
            session.set_layernotify(value)?;
        }
        if let Some(retain) = parsed.visretain {
            session.set_visretain(retain);
        }
        if let Some(enabled) = parsed.xrefoverride {
            session.set_xrefoverride(enabled);
        }
        // The two persisted preferences: update the session mirror; the host
        // persists a changed mirror after the command returns (multi-assignment
        // `SYSVDLG` only; single edits write through the host directly).
        if let Some(enabled) = parsed.layer_eval_ctl {
            session.set_layer_eval_ctl(enabled);
        }
        if let Some(enabled) = parsed.show_layer_usage {
            session.set_show_layer_usage(enabled);
        }
        if let Some(mode) = parsed.vis_retain_mode {
            session.set_vis_retain_mode(mode)?;
        }
        // The seven dynamic-input preference tokens: the session mirror is
        // updated here; the host persists a changed mirror after the command
        // returns through the one settings path.
        for (setting, value) in [
            (DynInputSetting::PiVis, parsed.dyn_pi_vis),
            (DynInputSetting::PiCoords, parsed.dyn_pi_coords),
            (DynInputSetting::PiFormat, parsed.dyn_pi_format),
            (DynInputSetting::DiGrip, parsed.dyn_digrip),
            (DynInputSetting::DiVis, parsed.dyn_di_vis),
            (DynInputSetting::Tooltips, parsed.dyn_tooltips),
            (DynInputSetting::InfoTips, parsed.dyn_info_tips),
        ] {
            if let Some(value) = value {
                session.set_dyn_input_setting(setting, value)?;
            }
        }

        let mut rows: Vec<Diagnostic> = assignments
            .iter()
            .map(|assignment| {
                diagnostic(
                    "sysvdlg.applied",
                    format!(
                        "SYSVDLG: {} = {}",
                        assignment.name.trim().to_ascii_uppercase(),
                        assignment.value.trim()
                    ),
                )
            })
            .collect();
        rows.push(diagnostic(
            "sysvdlg.summary",
            format!(
                "SYSVDLG: applied {} modelled variable(s){}; every name and value was validated \
                 before the first write",
                assignments.len(),
                if changes.is_some() {
                    " (header values in one revision)"
                } else {
                    " (session values only; no drawing revision)"
                }
            ),
        ));
        if changes.is_some() {
            rows.push(diagnostic(
                "sysvdlg.no_history",
                "SYSVDLG: the header values were published in one revision and one header-only \
                 ChangeSet; no undo step was recorded (cad-history has no header patch kind)"
                    .into(),
            ));
        }
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes,
            diagnostics: rows,
            measurement: None,
            point_report: None,
        })
    }
}

/// The bare `SYSVDLG` report.
fn sysvdlg_report(drawing: &cad_db::DrawingDatabase, session: &SessionState) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::with_capacity(MODELLED_SYSTEM_VARIABLES.len() + 3);
    for name in MODELLED_SYSTEM_VARIABLES {
        let value = modelled_system_variable(drawing, session, name)
            .expect("MODELLED_SYSTEM_VARIABLES is exactly the reader's closed set");
        match value {
            ModelledValue::Value(value, kind) => diagnostics.push(diagnostic(
                "sysvdlg.value",
                format!("SYSVDLG {name} = {value} ({kind})"),
            )),
            ModelledValue::Absent(reason) => {
                diagnostics.push(diagnostic("sysvdlg.not_stored", reason))
            }
        }
    }
    diagnostics.push(diagnostic(
        "sysvdlg.summary",
        format!(
            "SYSVDLG: {} modelled system variable(s) reported with live values; variables \
             outside the modelled closed set are not tracked and were not invented",
            MODELLED_SYSTEM_VARIABLES.len()
        ),
    ));
    diagnostics.push(diagnostic(
        "sysvdlg.not_tracked",
        "SYSVDLG: every other system variable is not tracked by this build — there is \
         no per-variable table to enumerate, and the write-only shell settings \
         (NAVVCUBEDISPLAY, DISPLAYVIEWCUBEIN2D, DISPLAYVIEWCUBEIN3D) have no readable value"
            .into(),
    ));
    diagnostics.push(diagnostic(
        "sysvdlg.chrome_dialog",
        "SYSVDLG: the desktop chrome opens the interactive System Variables dialog from bare \
         SYSVDLG over the projected modelled set; the host representable forms are `SYSVDLG \
         <name>` (read), `SYSVDLG <name> <value>` (edit), `SYSVDLG SAVE <file.json>` and \
         `SYSVDLG RESTORE <file.json>` (session settings file)"
            .into(),
    ));
    diagnostics
}

fn unknown_variable(name: &str) -> CadError {
    CadError::InvalidInput(format!(
        "sysvdlg.unknown_variable: SYSVDLG does not model '{name}'; the closed set is {}",
        MODELLED_SYSTEM_VARIABLES.join(", ")
    ))
}

/// The parsed, validated form of one apply list.
#[derive(Default)]
struct ParsedAssignments {
    point_mode: Option<i16>,
    point_size: Option<f64>,
    linetype_scale: Option<f64>,
    annotation_scale: Option<String>,
    max_act_viewports: Option<u16>,
    insertion_base: Option<Point3>,
    limits_min: Option<[f64; 2]>,
    limits_max: Option<[f64; 2]>,
    snap_unit: Option<f64>,
    grid: Option<bool>,
    snap: Option<bool>,
    ortho: Option<bool>,
    osnap_mode: Option<u16>,
    qp_mode: Option<i16>,
    qp_location: Option<u8>,
    /// `SELECTIONCYCLING` (session/registry token; `-2..=2`).
    selection_cycling: Option<i16>,
    /// `PICKADD` (User-settings / session token; `0..=3`).
    pickadd: Option<i16>,
    // The polar-tracking tokens (registry-style, session-only).
    autosnap: Option<u16>,
    polar_increment: Option<f64>,
    polar_additional: Option<Vec<f64>>,
    polar_mode: Option<u16>,
    polar_distance: Option<f64>,
    snap_type: Option<u8>,
    text_size: Option<f64>,
    wipeout: Option<WipeoutFrames>,
    cvport: Option<usize>,
    elev: Option<f64>,
    fs_mode: Option<bool>,
    explode_mode: Option<bool>,
    color_aci: Option<i16>,
    linetype: Option<String>,
    lineweight: Option<String>,
    transparency: Option<String>,
    text_style: Option<String>,
    // `HPASSOC`: the persisted hatch-associativity switch (0/1).
    hatch_assoc: Option<bool>,
    // `DIMASSOC`: the persisted dimension-associativity switch (0, 1 or 2).
    dim_assoc: Option<u8>,
    // `HPGAPTOL`: the persisted hatch gap tolerance (a non-negative decimal).
    hpgap_tol: Option<f64>,
    // `VPLAYEROVERRIDESMODE`: the persisted viewport-override display/plot gate (0/1).
    vplayer_overrides_mode: Option<bool>,
    // `ZOOMWHEEL`: the persisted mouse-wheel zoom direction (0/1).
    zoom_wheel: Option<bool>,
    // The four Layer Settings drawing values (minor 76).
    layereval: Option<u8>,
    layernotify: Option<u8>,
    visretain: Option<bool>,
    xrefoverride: Option<bool>,
    // The persisted Layer Settings preferences (including `VISRETAINMODE`).
    layer_eval_ctl: Option<bool>,
    show_layer_usage: Option<bool>,
    // `VISRETAINMODE`: the persisted xref property reload bitcode (0..=2047).
    vis_retain_mode: Option<u16>,
    // The seven dynamic-input preference tokens (`DYNPIVIS`..`DYNINFOTIPS`).
    dyn_pi_vis: Option<u8>,
    dyn_pi_coords: Option<u8>,
    dyn_pi_format: Option<u8>,
    dyn_digrip: Option<u8>,
    dyn_di_vis: Option<u8>,
    dyn_tooltips: Option<u8>,
    dyn_info_tips: Option<u8>,
    // Round 57: the session active layer, the session `VIEWRES` percentage and
    // the four numeric session tool parameters.
    clayer: Option<LayerId>,
    viewres: Option<u32>,
    polygon_sides: Option<f64>,
    fillet_radius: Option<f64>,
    chamfer_a: Option<f64>,
    chamfer_b: Option<f64>,
}
