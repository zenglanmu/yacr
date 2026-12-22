//! `SYSVDLG`: report, read one modelled variable, or apply a validated set.
//!
//! AutoCAD's `SYSVDLG` dialog views, edits, saves and restores system-variable
//! settings. The desktop React chrome opens the interactive System Variables
//! dialog from bare `SYSVDLG` over the projected modelled set; this host module
//! owns the representable forms:
//!
//! * the bare command reports every modelled variable (the existing read);
//! * `SYSVDLG <name>` reports one modelled variable and refuses an unmodelled
//!   name **by name** (nothing is invented);
//! * `SYSVDLG <name> <value>` applies one value through the same setter the
//!   ordinary command uses (one transaction);
//! * `SYSVDLG RESTORE <file.json>` applies a saved set in **one** command
//!   transaction (the header values together in one revision; session values
//!   after the same pre-validation);
//! * `SYSVDLG SAVE <file.json>` lives in `cad-ui-core`, which owns the host
//!   file bridge; it reads this module's one reader and never writes a second
//!   copy of a value.
//!
//! Every value is validated **before any write**, and an unknown or duplicate
//! name refuses the whole apply. A value outside the closed set is never
//! skipped silently.

use super::*;
use crate::app_extended_sysvar::{
    modelled_system_variable, ModelledValue, MODELLED_SYSTEM_VARIABLES,
};
use crate::app_reports_ext::{diagnostic, report_outcome};
use crate::app_utility::document_drawing;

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
        // sync marks the drawing header dirty. VISRETAIN is consumed by the
        // xref attach/reload merge; LAYEREVAL/LAYERNOTIFY/XREFOVERRIDE run no
        // evaluation, notification or ByLayer behavior.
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
}

impl ParsedAssignments {
    pub(crate) fn parse(
        drawing: &cad_db::DrawingDatabase,
        session: &SessionState,
        assignments: &[SysVarAssignment],
    ) -> CadResult<ParsedAssignments> {
        let mut parsed = ParsedAssignments::default();
        let mut seen: Vec<String> = Vec::with_capacity(assignments.len());
        for assignment in assignments {
            let name = assignment.name.trim().to_ascii_uppercase();
            if name.is_empty() {
                return Err(CadError::InvalidInput(
                    "sysvdlg.empty_name: an assignment needs a variable name".into(),
                ));
            }
            if !MODELLED_SYSTEM_VARIABLES.contains(&name.as_str()) {
                return Err(unknown_variable(&name));
            }
            if seen.contains(&name) {
                return Err(CadError::InvalidInput(format!(
                    "sysvdlg.duplicate_variable: '{name}' appears more than once; nothing was \
                     written"
                )));
            }
            seen.push(name.clone());
            let value = assignment.value.trim();
            match name.as_str() {
                "PDMODE" => {
                    parsed.point_mode =
                        Some(value.parse::<i16>().map_err(|_| {
                            invalid_value(&name, value, "one integer that fits i16")
                        })?)
                }
                "PDSIZE" => parsed.point_size = Some(finite(&name, value, "one finite decimal")?),
                "SNAPUNIT" => {
                    parsed.snap_unit = Some(positive(&name, value, "one positive finite decimal")?)
                }
                "LTSCALE" => {
                    parsed.linetype_scale =
                        Some(positive(&name, value, "one positive finite decimal")?)
                }
                "CANNOSCALE" => {
                    let requested = value.trim();
                    if requested.is_empty() || requested.chars().any(char::is_control) {
                        return Err(invalid_value(
                            &name,
                            value,
                            "one existing annotation scale name",
                        ));
                    }
                    let scale = drawing.scale_by_name(requested).ok_or_else(|| {
                        CadError::InvalidInput(format!(
                            "sysvdlg.unknown_annotation_scale: the drawing has no annotation \
                             scale named '{requested}'; nothing was written"
                        ))
                    })?;
                    parsed.annotation_scale = Some(scale.name.clone());
                }
                "MAXACTVP" => {
                    let text = value.trim();
                    let parsed_value =
                        if !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit()) {
                            text.parse::<u16>()
                                .ok()
                                .filter(|value| (1..=256).contains(value))
                        } else {
                            None
                        };
                    parsed.max_act_viewports =
                        Some(parsed_value.ok_or_else(|| {
                            invalid_value(&name, value, "one integer in 1..=256")
                        })?);
                }
                "GRID" | "SNAP" | "ORTHO" => {
                    let enabled = parse_bool(value)
                        .ok_or_else(|| invalid_value(&name, value, "ON, OFF, 1 or 0"))?;
                    match name.as_str() {
                        "GRID" => parsed.grid = Some(enabled),
                        "SNAP" => parsed.snap = Some(enabled),
                        _ => parsed.ortho = Some(enabled),
                    }
                }
                "OSMODE" => {
                    parsed.osnap_mode =
                        Some(SessionState::parse_osnap_mode(value).ok_or_else(|| {
                            invalid_value(&name, value, "one integer in 0..=32767")
                        })?)
                }
                "QPMODE" => {
                    parsed.qp_mode = Some(SessionState::parse_qp_mode(value).ok_or_else(|| {
                        invalid_value(&name, value, "one integer in -32768..=32767")
                    })?)
                }
                "QPLOCATION" => {
                    parsed.qp_location =
                        Some(SessionState::parse_qp_location(value).ok_or_else(|| {
                            invalid_value(&name, value, "0 (cursor-dependent) or 1 (static)")
                        })?)
                }
                "SELECTIONCYCLING" => {
                    parsed.selection_cycling =
                        Some(SessionState::parse_selection_cycling(value).ok_or_else(|| {
                            invalid_value(
                                &name,
                                value,
                                "-2..=2 (0 off, 1 badge + candidate list box, 2 opens the \
                                 candidate dialog instead of the list box, negative = off but \
                                 the setting is stored)",
                            )
                        })?)
                }
                "PICKADD" => {
                    parsed.pickadd = Some(SessionState::parse_pickadd(value).ok_or_else(|| {
                        invalid_value(
                            &name,
                            value,
                            "0..=3 (0 replace, 1 add, 2 add and keep objects selected after \
                             SELECT, 3 replace)",
                        )
                    })?)
                }
                "HPASSOC" => {
                    parsed.hatch_assoc = Some(
                        SessionState::parse_hatch_assoc(value)
                            .ok_or_else(|| invalid_value(&name, value, "0 or 1"))?,
                    )
                }
                "VPLAYEROVERRIDES" => {
                    return Err(CadError::InvalidInput(format!(
                        "sysvdlg.read_only_variable: {name} is read-only (whether the current \
                         paper layout's current viewport stores a layer override); use \
                         `SYSVDLG {name}` to read it and `VPLAYER FREEZE|THAW` to change \
                         overrides — nothing was written"
                    )));
                }
                "VPLAYEROVERRIDESMODE" => {
                    parsed.vplayer_overrides_mode = Some(
                        SessionState::parse_vplayer_overrides_mode(value)
                            .ok_or_else(|| invalid_value(&name, value, "0 or 1"))?,
                    )
                }
                "ZOOMWHEEL" => {
                    parsed.zoom_wheel = Some(
                        SessionState::parse_zoom_wheel(value)
                            .ok_or_else(|| invalid_value(&name, value, "0 or 1"))?,
                    )
                }
                "LAYEREVAL" => {
                    parsed.layereval = Some(
                        SessionState::parse_layereval(value)
                            .ok_or_else(|| invalid_value(&name, value, "one integer in 0..=2"))?,
                    )
                }
                "LAYERNOTIFY" => {
                    parsed.layernotify = Some(
                        SessionState::parse_layernotify(value)
                            .ok_or_else(|| invalid_value(&name, value, "one integer in 0..=63"))?,
                    )
                }
                "VISRETAIN" => {
                    parsed.visretain = Some(
                        SessionState::parse_visretain(value)
                            .ok_or_else(|| invalid_value(&name, value, "0 or 1"))?,
                    )
                }
                "XREFOVERRIDE" => {
                    parsed.xrefoverride = Some(
                        SessionState::parse_xrefoverride(value)
                            .ok_or_else(|| invalid_value(&name, value, "0 or 1"))?,
                    )
                }
                "LAYEREVALCTL" => {
                    parsed.layer_eval_ctl = Some(
                        SessionState::parse_layer_eval_ctl(value)
                            .ok_or_else(|| invalid_value(&name, value, "0 or 1"))?,
                    )
                }
                "SHOWLAYERUSAGE" => {
                    parsed.show_layer_usage = Some(
                        SessionState::parse_show_layer_usage(value)
                            .ok_or_else(|| invalid_value(&name, value, "0 or 1"))?,
                    )
                }
                "VISRETAINMODE" => {
                    parsed.vis_retain_mode = Some(
                        SessionState::parse_vis_retain_mode(value).ok_or_else(|| {
                            invalid_value(&name, value, "one integer in 0..=2047")
                        })?,
                    )
                }
                // The polar-tracking tokens: the same strict grammars `SETVAR`
                // uses, so a restore can never store a value the writer refuses.
                "AUTOSNAP" => {
                    parsed.autosnap = Some(
                        SessionState::parse_autosnap(value)
                            .ok_or_else(|| invalid_value(&name, value, "one integer in 0..=63"))?,
                    )
                }
                "POLARANG" => {
                    parsed.polar_increment =
                        Some(SessionState::parse_polar_increment(value).ok_or_else(|| {
                            invalid_value(&name, value, "one decimal increment in (0, 360)")
                        })?)
                }
                "POLARADDANG" => {
                    parsed.polar_additional =
                        Some(SessionState::parse_polar_additional(value).ok_or_else(|| {
                            invalid_value(
                                &name,
                                value,
                                "up to ten `;`-separated angles in [0, 360) (empty clears)",
                            )
                        })?)
                }
                "POLARMODE" => {
                    parsed.polar_mode = Some(
                        SessionState::parse_polar_mode(value)
                            .ok_or_else(|| invalid_value(&name, value, "one integer in 0..=15"))?,
                    )
                }
                "POLARDIST" => {
                    parsed.polar_distance =
                        Some(SessionState::parse_polar_distance(value).ok_or_else(|| {
                            invalid_value(&name, value, "one finite distance >= 0")
                        })?)
                }
                "SNAPTYPE" => {
                    parsed.snap_type =
                        Some(SessionState::parse_snap_type(value).ok_or_else(|| {
                            invalid_value(&name, value, "0 (grid snap) or 1 (PolarSnap)")
                        })?)
                }
                "TEXTSIZE" => {
                    let height = positive(&name, value, "one positive finite text height")?;
                    ToolParameter::TextHeight
                        .validate(ToolValue::Number(height))
                        .map_err(|error| {
                            CadError::InvalidInput(format!(
                                "sysvdlg.invalid_value: {name}: {error}"
                            ))
                        })?;
                    parsed.text_size = Some(height);
                }
                "WIPEOUTFRAME" => {
                    let raw = value
                        .parse::<i64>()
                        .map_err(|_| invalid_value(&name, value, "0, 1 or 2"))?;
                    parsed.wipeout = Some(
                        WipeoutFrames::from_number(raw)
                            .ok_or_else(|| invalid_value(&name, value, "0, 1 or 2"))?,
                    );
                }
                "CVPORT" => {
                    let index = value
                        .parse::<usize>()
                        .map_err(|_| invalid_value(&name, value, "one positive viewport index"))?;
                    if index == 0 {
                        return Err(invalid_value(&name, value, "one positive viewport index"));
                    }
                    let SpaceId::Paper(layout) = &session.active_space else {
                        return Err(CadError::InvalidInput(
                            "sysvdlg.cvport_requires_paper: CVPORT is a paper-space value; the \
                             current space is model space, so nothing was written"
                                .into(),
                        ));
                    };
                    let viewports = drawing
                        .layout(*layout)
                        .map(|row| row.viewports.len())
                        .ok_or_else(|| {
                            CadError::InvalidInput(format!(
                                "sysvdlg.cvport_layout_missing: the active paper layout {} is not \
                                 in the drawing's layout table",
                                layout.0
                            ))
                        })?;
                    if index > viewports {
                        return Err(CadError::InvalidInput(format!(
                            "sysvdlg.cvport_out_of_range: layout {} has {viewports} viewport(s), \
                             so CVPORT {index} does not exist; nothing was written",
                            layout.0
                        )));
                    }
                    parsed.cvport = Some(index);
                }
                "INSBASE" => {
                    let [x, y, z] = parse_point(value, &name)?;
                    parsed.insertion_base = Some(Point3 { x, y, z });
                }
                "LIMMIN" => parsed.limits_min = Some(parse_corner(value, &name)?),
                "LIMMAX" => parsed.limits_max = Some(parse_corner(value, &name)?),
                "ELEV" => parsed.elev = Some(finite(&name, value, "one finite height")?),
                "FSMODE" => {
                    parsed.fs_mode = Some(
                        parse_bool(value)
                            .ok_or_else(|| invalid_value(&name, value, "ON, OFF, 1 or 0"))?,
                    )
                }
                // `EXPLMODE`/`EXPMODE` is the same session switch `EXPLODE MODE`
                // writes; a restore must not trip the closed-set guard.
                "EXPLMODE" | "EXPMODE" => {
                    parsed.explode_mode = Some(
                        parse_bool(value)
                            .ok_or_else(|| invalid_value(&name, value, "ON, OFF, 1 or 0"))?,
                    )
                }
                "CECOLOR" => {
                    let aci = if value.eq_ignore_ascii_case("BYLAYER") {
                        256
                    } else if value.eq_ignore_ascii_case("BYBLOCK") {
                        0
                    } else {
                        value.parse::<i16>().map_err(|_| {
                            invalid_value(
                                &name,
                                value,
                                "BYLAYER, BYBLOCK or an ACI integer in 0..=256",
                            )
                        })?
                    };
                    if !(0..=256).contains(&aci) {
                        return Err(invalid_value(
                            &name,
                            value,
                            "BYLAYER, BYBLOCK or an ACI integer in 0..=256",
                        ));
                    }
                    parsed.color_aci = Some(aci);
                }
                "CELTYPE" => {
                    parsed.linetype = Some(
                        crate::property_value::canonical_value(drawing, "linetype", value)
                            .map_err(|error| {
                                CadError::InvalidInput(format!(
                                    "sysvdlg.invalid_value: {name}: {error}"
                                ))
                            })?,
                    );
                }
                "CELWEIGHT" => {
                    parsed.lineweight = Some(
                        crate::property_value::canonical_value(drawing, "lineweight", value)
                            .map_err(|error| {
                                CadError::InvalidInput(format!(
                                    "sysvdlg.invalid_value: {name}: {error}"
                                ))
                            })?,
                    );
                }
                "CETRANSPARENCY" => {
                    parsed.transparency = Some(
                        crate::property_value::canonical_value(drawing, "transparency", value)
                            .map_err(|error| {
                                CadError::InvalidInput(format!(
                                    "sysvdlg.invalid_value: {name}: {error}"
                                ))
                            })?,
                    );
                }
                "TEXTSTYLE" => {
                    let requested = value.trim();
                    if requested.is_empty() || requested.chars().any(char::is_control) {
                        return Err(invalid_value(&name, value, "one existing text style name"));
                    }
                    let style = drawing.style_by_name(requested).ok_or_else(|| {
                        CadError::InvalidInput(format!(
                            "sysvdlg.unknown_text_style: the drawing has no text style named                              '{requested}'; nothing was written"
                        ))
                    })?;
                    parsed.text_style = Some(style.name.clone());
                }
                name if DynInputSetting::from_name(name).is_some() => {
                    let setting = DynInputSetting::from_name(name)
                        .expect("the guarded token resolves to its dynamic-input setting");
                    let expected = format!("one integer in {}", setting.range_text());
                    let parsed_value = setting
                        .parse_value(value)
                        .ok_or_else(|| invalid_value(name, value, &expected))?;
                    match setting {
                        DynInputSetting::PiVis => parsed.dyn_pi_vis = Some(parsed_value),
                        DynInputSetting::PiCoords => parsed.dyn_pi_coords = Some(parsed_value),
                        DynInputSetting::PiFormat => parsed.dyn_pi_format = Some(parsed_value),
                        DynInputSetting::DiGrip => parsed.dyn_digrip = Some(parsed_value),
                        DynInputSetting::DiVis => parsed.dyn_di_vis = Some(parsed_value),
                        DynInputSetting::Tooltips => parsed.dyn_tooltips = Some(parsed_value),
                        DynInputSetting::InfoTips => parsed.dyn_info_tips = Some(parsed_value),
                    }
                }
                _ => unreachable!("the closed set was checked above"),
            }
        }
        // `ELEV`'s setter has the same finite rule; keep the validation here so
        // a bad value refuses before any header write.
        if let Some(elev) = parsed.elev {
            if !elev.is_finite() {
                return Err(invalid_value(
                    "ELEV",
                    &elev.to_string(),
                    "one finite height",
                ));
            }
        }
        Ok(parsed)
    }
}

fn invalid_value(name: &str, value: &str, expected: &str) -> CadError {
    CadError::InvalidInput(format!(
        "sysvdlg.invalid_value: {name} needs {expected}, got '{value}'; nothing was written"
    ))
}

fn finite(name: &str, value: &str, expected: &str) -> CadResult<f64> {
    let parsed = value
        .parse::<f64>()
        .map_err(|_| invalid_value(name, value, expected))?;
    if !parsed.is_finite() {
        return Err(invalid_value(name, value, expected));
    }
    Ok(parsed)
}

fn positive(name: &str, value: &str, expected: &str) -> CadResult<f64> {
    let parsed = finite(name, value, expected)?;
    if parsed <= 0.0 {
        return Err(invalid_value(name, value, expected));
    }
    Ok(parsed)
}

fn parse_bool(value: &str) -> Option<bool> {
    match value.to_ascii_uppercase().as_str() {
        "ON" | "TRUE" | "1" => Some(true),
        "OFF" | "FALSE" | "0" => Some(false),
        _ => None,
    }
}

/// Parse `x,y[,z]` (also accepts whitespace-separated components).
fn parse_point(value: &str, name: &str) -> CadResult<[f64; 3]> {
    let parts: Vec<&str> = value
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter(|part| !part.is_empty())
        .collect();
    if !(2..=3).contains(&parts.len()) {
        return Err(invalid_value(name, value, "2 or 3 finite components"));
    }
    let mut components = [0.0f64; 3];
    for (index, part) in parts.iter().enumerate() {
        let parsed = part
            .parse::<f64>()
            .map_err(|_| invalid_value(name, value, "2 or 3 finite components"))?;
        if !parsed.is_finite() {
            return Err(invalid_value(name, value, "2 or 3 finite components"));
        }
        components[index] = parsed;
    }
    Ok(components)
}

fn parse_corner(value: &str, name: &str) -> CadResult<[f64; 2]> {
    let [x, y, _] = parse_point(value, name)?;
    Ok([x, y])
}
