#![allow(unused_imports, unused_macros)]
// file-size-exempt: single impl function exceeds the limit; splitting requires refactoring that function body
use super::*;

impl CadSession {
    /// Route one typed utility-batch line to its command path.
    pub(crate) fn utility_argument(
        &self,
        selector: &'static str,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        match selector {
            PURGE_SELECTOR => self.purge_argument(argument, text),
            RENAME_SELECTOR => self.rename_argument(argument, text),
            SETVAR_SELECTOR => self.setvar_argument(argument, text),
            MREDO_SELECTOR => self.mredo_argument(argument, text),
            MULTIPLE_SELECTOR => self.multiple_argument(argument, text),
            SYSVARMONITOR_SELECTOR => self.sysvarmonitor_argument(argument, text),
            JULIAN_SELECTOR => self.julian_argument(argument, text),
            DWGPROPS_SELECTOR => self.dwgprops_argument(argument, text),
            UNITS_SELECTOR | DASH_UNITS_SELECTOR => self.units_argument(selector, argument, text),
            super::super::sysvdlg_dialog::SYSVDLG_SELECTOR => self.sysvdlg_argument(argument, text),
            super::super::commands::ACADINFO_SELECTOR => self.acadinfo_argument(argument, text),
            _ => self.refuse_argument(format!("unsupported utility selector: {selector}")),
        }
    }

    /// `PURGE <kind> [<name>...]`: a bare kind keeps the whole-category form;
    /// names target only those rows (`PURGE LAYER "My Layer" OTHER`). A bare
    /// `PURGE` goes through the name-only path and purges every kind it can.
    fn purge_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let Some(purge) = parse_purge_argument(argument) else {
            return self.refuse_argument(invalid_purge_argument_reason(text));
        };
        let payload = if purge.names.is_empty() {
            CommandPayload::Purge(purge.target)
        } else {
            CommandPayload::PurgeNamed(purge.target, purge.names)
        };
        self.dispatch_typed_argument(PURGE_SELECTOR, CommandId::Purge, payload)
    }

    /// `RENAME <kind> <old> <new>`.
    fn rename_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let Some(rename) = parse_rename_argument(argument) else {
            return self.refuse_argument(invalid_rename_argument_reason(text));
        };
        self.dispatch_typed_argument(
            RENAME_SELECTOR,
            CommandId::Rename,
            CommandPayload::Rename(rename),
        )
    }

    /// `MREDO <n>`.
    fn mredo_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let Some(count) = parse_mredo_argument(argument) else {
            return self.refuse_argument(invalid_mredo_argument_reason(text));
        };
        self.dispatch_typed_argument(
            MREDO_SELECTOR,
            CommandId::MRedo,
            CommandPayload::MRedo(count),
        )
    }

    /// `MULTIPLE <command>`: resolve the target against the command vocabulary.
    ///
    /// The name is resolved to the one admitted [`CommandId`] *before* dispatch,
    /// so the application never stores a string it cannot map. Whether the
    /// command actually starts a repeatable capture is the application's check
    /// (`multiple.not_repeatable`), which runs without arming.
    fn multiple_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let Some(name) = parse_multiple_argument(argument) else {
            return self.refuse_argument(invalid_multiple_argument_reason(text));
        };
        let Some(canonical) = super::super::canonical_command_name(&name) else {
            return self.refuse_argument(format!(
                "multiple.unknown_command: '{name}' maps to no admitted CAD command"
            ));
        };
        let Some(command) = super::super::commands::normalize_command(canonical) else {
            return self.refuse_argument(format!(
                "multiple.unknown_command: '{name}' maps to no admitted CAD command"
            ));
        };
        self.dispatch_typed_argument(
            MULTIPLE_SELECTOR,
            CommandId::Multiple,
            CommandPayload::Multiple(Some(cad_app::MultipleTarget {
                selector: canonical.to_string(),
                command,
            })),
        )
    }

    /// `SYSVARMONITOR ADD|REMOVE|LIST [<name>]`: one session watch-set action.
    fn sysvarmonitor_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let Some(action) = parse_sysvarmonitor_argument(argument) else {
            return self.refuse_argument(invalid_sysvarmonitor_argument_reason(text));
        };
        self.dispatch_typed_argument(
            SYSVARMONITOR_SELECTOR,
            CommandId::Extended(cad_app::ExtendedCommandId::SysVarMonitor),
            CommandPayload::SysVarMonitor(action),
        )
    }

    /// `JULIAN <date>`: the calendar-to-Julian report.
    ///
    /// The date grammar is validated by `cad-app` (the one authority), so this
    /// method only carries the trimmed argument; an impossible date comes back
    /// as the stable `julian.invalid_date` refusal, recorded on the session.
    fn julian_argument(&self, argument: &str, _text: &str) -> Result<(), String> {
        self.dispatch_typed_argument(
            JULIAN_SELECTOR,
            CommandId::Extended(cad_app::ExtendedCommandId::JulianDate),
            CommandPayload::JulianDate(argument.trim().to_string()),
        )
    }

    /// `UNITS <unit> <precision>` / `-UNITS`: one document-unit write through
    /// the ordinary extended command. The bare selectors are reports.
    fn units_argument(
        &self,
        selector: &'static str,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        let Some(units) = parse_units_argument(argument) else {
            return self.refuse_argument(format!(
                "units.invalid_argument: '{text}' needs `<unit> <precision>` (unit drawing, mm, \
                 cm, m, in or ft; precision 0 to 8), `LENGTH <format>`, `ANGLE <format> \
                 <precision>` or `ANGLE DIRECTION <east|north|west|south|other> [<degrees>] \
                 [CW|CCW]`; nothing was written"
            ));
        };
        let id = if selector == DASH_UNITS_SELECTOR {
            cad_app::ExtendedCommandId::DashUnits
        } else {
            cad_app::ExtendedCommandId::Units
        };
        self.dispatch_typed_argument(
            selector,
            CommandId::Extended(id),
            CommandPayload::Units(units),
        )
    }

    /// `DWGPROPS <field> <text>` / `CUSTOM <name> <text>`: one summary-metadata
    /// write. The bare selector is the report and never reaches here.
    fn dwgprops_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_dwgprops_argument(argument) {
            Ok(action) => self.dispatch_typed_argument(
                DWGPROPS_SELECTOR,
                CommandId::Extended(cad_app::ExtendedCommandId::DwgProps),
                CommandPayload::DwgProps(action),
            ),
            Err(DwgPropsArgumentError::UnknownField(field)) => self.refuse_argument(format!(
                "dwgprops.unknown_field: '{field}' is not TITLE, AUTHOR, SUBJECT, KEYWORDS, \
                 COMMENTS or CUSTOM; '{text}' changed nothing"
            )),
            Err(DwgPropsArgumentError::Malformed) => self.refuse_argument(format!(
                "dwgprops.invalid_argument: '{text}' needs `<field> <text>` (quoted for spaces; \
                 a quoted empty token clears) or `CUSTOM <name> <text>`"
            )),
        }
    }

    /// `SETVAR <name>` (report) or `SETVAR <name> <value>` (write through the
    /// existing variable handler).
    fn setvar_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let Some((name, value)) = parse_setvar_argument(argument) else {
            return self.refuse_argument(format!(
                "setvar.needs_name: '{text}' needs `<name>` or `<name> <value>`"
            ));
        };
        let name = name.to_ascii_uppercase();
        match value {
            // The write form is routed first: the three write-only shell
            // settings are writable even though their report form is refused.
            Some(value) => self.setvar_write(&name, &value),
            None => {
                if WRITE_ONLY_VARIABLES.contains(&name.as_str()) {
                    return self.refuse_argument(format!(
                        "setvar.write_only_variable: {name} is a persisted shell setting; \
                         use `{name} <value>`"
                    ));
                }
                if !MODELLED_VARIABLES.contains(&name.as_str()) {
                    return self.refuse_argument(format!(
                        "setvar.unknown_variable: SETVAR does not model '{name}'; the closed set is {}",
                        MODELLED_VARIABLES.join(", ")
                    ));
                }
                self.dispatch_typed_argument(
                    SETVAR_SELECTOR,
                    CommandId::SetVar,
                    CommandPayload::SetVar(name),
                )
            }
        }
    }

    /// Run one session-only tool-parameter sysvar write through the shared
    /// typed parameter channel and accept the new session state.
    ///
    /// One funnel for `SETVAR POLYSIDES`/`FILLETRAD`/`CHAMFERA`/`CHAMFERB`, so
    /// the host validation refusal and the `cad_status.error`/command record
    /// cannot drift between the variables.
    fn write_tool_parameter_sysvar(
        &self,
        parameter: ToolParameter,
        value: ToolValue,
    ) -> Result<(), String> {
        self.core.record_command(SETVAR_SELECTOR);
        match self.set_tool_parameter(parameter, value) {
            Ok(()) => {
                *self.error.borrow_mut() = None;
                Ok(())
            }
            Err(text) => {
                *self.error.borrow_mut() = Some(text.clone());
                Err(text)
            }
        }
    }

    /// Run one session-only polar-token write through the host setter and accept
    /// the new session state.
    ///
    /// The six polar tokens share this one funnel, so their refusal handling (the
    /// stable `CadError` text in `self.error` plus the command record) cannot
    /// drift between variables.
    fn write_polar_token<F>(&self, write: F) -> Result<(), String>
    where
        F: FnOnce(&mut cad_app::host::HostController) -> Result<(), cad_domain::CadError>,
    {
        self.core.record_command(SETVAR_SELECTOR);
        {
            let mut controller = self.core.controller.borrow_mut();
            if let Err(error) = write(&mut controller) {
                let text = super::super::diagnostics::cad_error_text(&error);
                *self.error.borrow_mut() = Some(text.clone());
                return Err(text);
            }
        }
        self.accept_session_mode()
    }

    /// Write one modelled variable through the **existing** handler.
    fn setvar_write(&self, name: &str, value: &str) -> Result<(), String> {
        let invalid = |expected: &str| {
            self.refuse_argument(invalid_setvar_value_reason(name, value, expected))
        };
        match name {
            "PDMODE" => {
                let Some(mode) = super::super::parse_pdmode_argument(value) else {
                    return invalid("one integer that fits i16");
                };
                self.dispatch_typed_argument(
                    SETVAR_SELECTOR,
                    CommandId::SetPointDisplayMode,
                    CommandPayload::PointDisplayMode(mode),
                )
            }
            "PDSIZE" => {
                let Some(size) = super::super::parse_pdsize_argument(value) else {
                    return invalid("one signed finite decimal");
                };
                self.dispatch_typed_argument(
                    SETVAR_SELECTOR,
                    CommandId::SetPointDisplaySize,
                    CommandPayload::PointDisplaySize(size),
                )
            }
            "SNAPUNIT" => {
                let Some(spacing) = super::super::parse_snap_unit_argument(value) else {
                    return invalid("one positive decimal spacing");
                };
                self.dispatch_typed_argument(
                    SETVAR_SELECTOR,
                    CommandId::SetSnapSpacing,
                    CommandPayload::SnapSpacing(spacing),
                )
            }
            "LTSCALE" => {
                let Some(scale) = super::super::parse_ltscale_argument(value) else {
                    return invalid("one positive finite decimal");
                };
                self.dispatch_typed_argument(
                    SETVAR_SELECTOR,
                    CommandId::SetLinetypeScale,
                    CommandPayload::LinetypeScale(scale),
                )
            }
            // `CANNOSCALE` is the drawing-header active annotation scale: the
            // value must name a scale in the drawing's `ACAD_SCALELIST`; the
            // one write handler validates and refuses empty/unknown names.
            "CANNOSCALE" => {
                let Some(scale) = super::super::scale_arguments::parse_cannoscale_argument(value)
                else {
                    return invalid("one existing annotation scale name");
                };
                if self.core.controller.borrow().session.app_mode() == cad_app::AppMode::Viewer {
                    return self.refuse_argument(
                        "setvar.viewer_write: CANNOSCALE is a drawing-header value; Viewer mode \
                         may report it but not set it"
                            .into(),
                    );
                }
                self.dispatch_typed_argument(
                    SETVAR_SELECTOR,
                    CommandId::SetAnnotationScale,
                    CommandPayload::AnnotationScale(scale),
                )
            }
            // `MAXACTVP` is a drawing-header value (Saved in Drawing, initial
            // 64, range 1..=256): ASCII digits only, never clamped; the write
            // goes through `CommandId::SetVar` with the validated value and
            // records one header revision (no undo step).
            "MAXACTVP" => {
                let text = value.trim();
                let parsed = if !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit()) {
                    text.parse::<u16>()
                        .ok()
                        .filter(|value| (1..=256).contains(value))
                } else {
                    None
                };
                let Some(value) = parsed else {
                    return invalid("one integer in 1..=256");
                };
                if self.core.controller.borrow().session.app_mode() == cad_app::AppMode::Viewer {
                    return self.refuse_argument(
                        "setvar.viewer_write: MAXACTVP is a drawing-header value; Viewer mode \
                         may report it but not set it"
                            .into(),
                    );
                }
                self.dispatch_typed_argument(
                    SETVAR_SELECTOR,
                    CommandId::SetVar,
                    CommandPayload::MaxActiveViewports(value),
                )
            }
            // The three switches only have toggle commands. `SETVAR` needs
            // set-to-value semantics, so compare the current session state and
            // dispatch the ordinary toggle only when the requested value differs;
            // an already-matching value is reported, never flipped away.
            "GRID" | "GRIDMODE" | "SNAP" | "SNAPMODE" | "ORTHO" | "ORTHOMODE" => {
                let Some(desired) = parse_sysvar_toggle(value) else {
                    return invalid("ON, OFF, 1 or 0");
                };
                let controller = self.core.controller.borrow();
                let current = match name {
                    "GRID" | "GRIDMODE" => controller.grid_enabled(),
                    "SNAP" | "SNAPMODE" => controller.snap_grid_enabled(),
                    _ => controller.ortho_enabled(),
                };
                drop(controller);
                if current == desired {
                    return self.dispatch_typed_argument(
                        SETVAR_SELECTOR,
                        CommandId::SetVar,
                        CommandPayload::SetVar(name.to_string()),
                    );
                }
                let id = match name {
                    "GRID" | "GRIDMODE" => CommandId::ToggleGrid,
                    "SNAP" | "SNAPMODE" => CommandId::ToggleSnapGrid,
                    _ => CommandId::ToggleOrtho,
                };
                self.dispatch_typed_argument(SETVAR_SELECTOR, id, CommandPayload::None)
            }
            // `OSMODE` is the session object-snap mode bitcode (AutoCAD 2024
            // initial value 4133). Session-only: the write never touches the
            // drawing, the revision or undo. One strict integer in 0..=32767;
            // unmodelled bits are stored and preserved verbatim.
            "OSMODE" => {
                let Some(mode) = cad_app::SessionState::parse_osnap_mode(value) else {
                    return self.refuse_argument(format!(
                        "setvar.invalid_value: OSMODE needs one integer in 0..=32767, got '{value}'; nothing was written"
                    ));
                };
                self.core.record_command(SETVAR_SELECTOR);
                {
                    let mut controller = self.core.controller.borrow_mut();
                    if let Err(error) = controller.session.set_osnap_mode(mode) {
                        let text = super::super::diagnostics::cad_error_text(&error);
                        *self.error.borrow_mut() = Some(text.clone());
                        return Err(text);
                    }
                }
                self.accept_session_mode()
            }
            // `QPMODE` is the registry-style Quick Properties mode (initial
            // value -1), persisted as the root `qpMode` preference. The write
            // never touches the drawing, the revision or undo. One strict
            // integer in -32768..=32767; negative values are stored verbatim
            // with the behaviour of off and `2` (CUI-supported objects) is
            // stored as-is.
            "QPMODE" => {
                let Some(mode) = cad_app::SessionState::parse_qp_mode(value) else {
                    return self.refuse_argument(format!(
                        "setvar.invalid_value: QPMODE needs one integer in -32768..=32767, got '{value}'; nothing was written"
                    ));
                };
                self.write_qp_mode(SETVAR_SELECTOR, mode)
            }
            // `QPLOCATION` is the registry-style Quick Properties location mode
            // (initial value 0): 0 cursor-dependent, 1 static. Persisted as the
            // root `qpLocation` preference; the closed domain refuses anything
            // else.
            "QPLOCATION" => {
                let Some(location) = cad_app::SessionState::parse_qp_location(value) else {
                    return self.refuse_argument(format!(
                        "setvar.invalid_value: QPLOCATION needs 0 (cursor-dependent) or 1 (static), got '{value}'; nothing was written"
                    ));
                };
                self.write_qp_location(SETVAR_SELECTOR, location)
            }
            // `SELECTIONCYCLING` is the overlapping-object display token Ctrl+W
            // flips: `0` off, `1` badge + candidate list box, `2` opens the
            // floating candidate dialog instead of the list box (drawn by the
            // chrome from the real candidate rows), negative = off but the
            // setting is stored. Session-only: no drawing write, revision or
            // undo.
            "SELECTIONCYCLING" => {
                let Some(value) = cad_app::SessionState::parse_selection_cycling(value) else {
                    return self.refuse_argument(format!(
                        "setvar.invalid_value: SELECTIONCYCLING needs one integer in -2..=2 (0 \
                         off, 1 badge + candidate list box, 2 opens the candidate dialog \
                         instead of the list box, negative = off but the setting is stored), \
                         got '{value}'; nothing was written"
                    ));
                };
                self.core.record_command(SETVAR_SELECTOR);
                {
                    let mut controller = self.core.controller.borrow_mut();
                    if let Err(error) = controller.session.set_selection_cycling(i32::from(value)) {
                        let text = super::super::diagnostics::cad_error_text(&error);
                        *self.error.borrow_mut() = Some(text.clone());
                        return Err(text);
                    }
                }
                self.accept_session_mode()
            }
            // `PICKADD` controls whether an ordinary click adds to or replaces
            // the current selection set: `0` replace (Shift adds), `1` add
            // (Shift removes), `2` add and keep objects selected after SELECT
            // (initial), `3` replace. User-settings / session state only: the
            // write never touches the drawing, a revision or undo. One strict
            // integer in 0..=3; nothing is clamped.
            "PICKADD" => {
                let Some(value) = cad_app::SessionState::parse_pickadd(value) else {
                    return self.refuse_argument(format!(
                        "setvar.invalid_value: PICKADD needs one integer in 0..=3 (0 replace, \
                         1 add, 2 add and keep objects selected after SELECT, 3 replace), got \
                         '{value}'; nothing was written"
                    ));
                };
                self.core.record_command(SETVAR_SELECTOR);
                {
                    let mut controller = self.core.controller.borrow_mut();
                    if let Err(error) = controller.session.set_pickadd(i32::from(value)) {
                        let text = super::super::diagnostics::cad_error_text(&error);
                        *self.error.borrow_mut() = Some(text.clone());
                        return Err(text);
                    }
                }
                self.accept_session_mode()
            }
            // The polar-tracking tokens. All six are session-only (registry-style
            // variables): the writes go through the host's setters, which also own
            // the `ORTHO` exclusion (`AUTOSNAP` bit `8` on clears `ORTHO`, and
            // enabling `ORTHO` clears the bit), so a `SETVAR` can never leave both
            // constraints on.
            "AUTOSNAP" => {
                let Some(bits) = cad_app::SessionState::parse_autosnap(value) else {
                    return self.refuse_argument(format!(
                        "setvar.invalid_value: AUTOSNAP needs one integer in 0..=63 (bit 8 = polar                          tracking, bit 16 = object snap tracking), got '{value}'; nothing was written"
                    ));
                };
                self.write_polar_token(|controller| controller.set_autosnap(bits))
            }
            // `POLARANG` is the polar angle increment (initial 90): one plain
            // decimal strictly between 0 and 360. The eight documented preset
            // values are what the dialog lists, not the accepted domain.
            "POLARANG" => {
                let Some(increment) = cad_app::SessionState::parse_polar_increment(value) else {
                    return self.refuse_argument(format!(
                        "setvar.invalid_value: POLARANG needs one decimal increment in (0, 360)                          degrees, got '{value}'; nothing was written"
                    ));
                };
                self.write_polar_token(|controller| controller.set_polar_increment(increment))
            }
            // `POLARADDANG` stores up to ten additional angles separated by
            // semicolons. A command line cannot carry a truly empty argument
            // (a bare `SETVAR POLARADDANG` is the report form), so the empty list
            // — its documented initial value — is spelled `SETVAR POLARADDANG ""`.
            "POLARADDANG" if value.trim() == "\"\"" => {
                self.write_polar_token(|controller| controller.set_polar_additional(Vec::new()))
            }
            "POLARADDANG" => {
                let Some(angles) = cad_app::SessionState::parse_polar_additional(value) else {
                    return self.refuse_argument(format!(
                        "setvar.invalid_value: POLARADDANG needs up to ten `;`-separated angles in                          [0, 360) degrees (an empty value clears the list), got '{value}'; nothing                          was written"
                    ));
                };
                self.write_polar_token(|controller| controller.set_polar_additional(angles))
            }
            // `POLARMODE` is the polar/object-snap-tracking bitcode (initial 0):
            // bit 1 = measure from the last segment, bit 2 = object snap tracking
            // uses the polar settings, bit 4 = use the additional angles, bit 8 =
            // SHIFT acquires tracking points. Only bits 1 and 4 change behaviour in
            // this build; the rest are stored verbatim.
            "POLARMODE" => {
                let Some(bits) = cad_app::SessionState::parse_polar_mode(value) else {
                    return self.refuse_argument(format!(
                        "setvar.invalid_value: POLARMODE needs one integer in 0..=15, got                          '{value}'; nothing was written"
                    ));
                };
                self.write_polar_token(|controller| controller.set_polar_mode(bits))
            }
            // `POLARDIST` is the PolarSnap distance; `0` means "use the SNAPUNIT
            // spacing", so zero is a valid value here unlike `SNAPUNIT`.
            "POLARDIST" => {
                let Some(distance) = cad_app::SessionState::parse_polar_distance(value) else {
                    return self.refuse_argument(format!(
                        "setvar.invalid_value: POLARDIST needs one finite distance >= 0 (0 uses the                          SNAPUNIT spacing), got '{value}'; nothing was written"
                    ));
                };
                self.write_polar_token(|controller| controller.set_polar_distance(distance))
            }
            // `SNAPTYPE` selects the snap style: 0 grid snap (initial), 1 PolarSnap.
            "SNAPTYPE" => {
                let Some(snap_type) = cad_app::SessionState::parse_snap_type(value) else {
                    return self.refuse_argument(format!(
                        "setvar.invalid_value: SNAPTYPE needs 0 (grid snap) or 1 (PolarSnap), got                          '{value}'; nothing was written"
                    ));
                };
                self.write_polar_token(|controller| controller.set_snap_type(snap_type))
            }
            // Round 57: `CLAYER` is the session active layer the create funnel
            // stamps on new entities. The name resolves against the drawing's
            // own layer rows (exact first, then a unique case-insensitive
            // match) and then goes through the ordinary `SetActiveLayer`
            // handler, so the locked/frozen/off refusal matches every other
            // active-layer path. Session-only: no drawing write, revision or
            // undo entry.
            "CLAYER" => {
                if self.core.controller.borrow().session.app_mode() == cad_app::AppMode::Viewer {
                    return self.refuse_argument(
                        "setvar.viewer_write: CLAYER is an authoring session token; Viewer mode \
                         may report it but not set it"
                            .into(),
                    );
                }
                let resolved = match self.resolve_layer(value) {
                    Ok(layer) => layer,
                    Err(reason) => return self.refuse_argument(reason),
                };
                self.dispatch_typed_argument(
                    SETVAR_SELECTOR,
                    CommandId::SetActiveLayer,
                    CommandPayload::ActiveLayer(resolved),
                )
            }
            // `VIEWRES` is the session circle-tessellation percentage: reuse the
            // typed `VIEWRES <1..=1000>` command and its stable refusals.
            "VIEWRES" => match super::super::commands::parse_viewres_argument(value) {
                Ok(payload) => {
                    self.dispatch_typed_argument(SETVAR_SELECTOR, CommandId::ViewRes, payload)
                }
                Err(reason) => self.refuse_argument(reason),
            },
            // `POLYSIDES` is the session tool parameter POLYGON reads at execute
            // time: one integer in 3..=1024, never rounded or clamped. The host
            // `set_tool_parameter` path validates again and records the refusal
            // for `cad_status.error`.
            "POLYSIDES" => {
                let Some(sides) = super::super::parse_pdmode_argument(value)
                    .filter(|sides| (3..=1024).contains(sides))
                else {
                    return self.refuse_argument(format!(
                        "setvar.invalid_value: POLYSIDES needs one integer in 3..=1024, got \
                         '{value}'; nothing was written"
                    ));
                };
                self.write_tool_parameter_sysvar(
                    ToolParameter::PolygonSides,
                    ToolValue::Number(f64::from(sides)),
                )
            }
            // `FILLETRAD`/`CHAMFERA`/`CHAMFERB` are the session tool parameters
            // FILLET/CHAMFER read: finite, non-negative decimals (0 is valid and
            // means corner-only / zero distance). No drawing write.
            "FILLETRAD" | "CHAMFERA" | "CHAMFERB" => {
                let Some(distance) =
                    super::super::parse_pdsize_argument(value).filter(|distance| *distance >= 0.0)
                else {
                    return self.refuse_argument(format!(
                        "setvar.invalid_value: {name} needs one non-negative finite decimal, \
                         got '{value}'; nothing was written"
                    ));
                };
                let parameter = match name {
                    "FILLETRAD" => ToolParameter::FilletRadius,
                    "CHAMFERA" => ToolParameter::ChamferDistanceA,
                    _ => ToolParameter::ChamferDistanceB,
                };
                self.write_tool_parameter_sysvar(parameter, ToolValue::Number(distance))
            }
            "TEXTSIZE" => {
                let Some(height) = super::super::parse_snap_unit_argument(value) else {
                    return invalid("one positive finite text height");
                };
                self.core.record_command(SETVAR_SELECTOR);
                match self.set_tool_parameter(ToolParameter::TextHeight, ToolValue::Number(height))
                {
                    Ok(()) => {
                        *self.error.borrow_mut() = None;
                        Ok(())
                    }
                    Err(text) => {
                        *self.error.borrow_mut() = Some(text.clone());
                        Err(text)
                    }
                }
            }
            // `WIPEOUTFRAME` is session display state, so `SETVAR` writes it
            // through the very same command the typed `WIPEOUTFRAME <n>` line
            // uses — one setter, one diagnostic, one refusal for `0..=2` outside
            // the domain (never a clamp).
            "WIPEOUTFRAME" => match super::super::commands::parse_wipeoutframe_argument(value) {
                Ok(payload) => {
                    self.dispatch_typed_argument(SETVAR_SELECTOR, CommandId::WipeoutFrame, payload)
                }
                Err(reason) => self.refuse_argument(reason),
            },
            // `CVPORT` is the session's current-viewport marker: the write goes
            // through the same command the typed `CVPORT <n>` line uses and the
            // drawing database is untouched.
            "CVPORT" => match super::super::commands::parse_cvport_argument(value) {
                Ok(payload) => {
                    self.dispatch_typed_argument(SETVAR_SELECTOR, CommandId::Cvport, payload)
                }
                Err(reason) => self.refuse_argument(reason),
            },
            // `EXPLMODE`/`EXPMODE` are the same session switch the typed
            // `EXPLODE MODE 0|1` line writes (the explode path reads it); the
            // write never touches the drawing.
            "EXPLMODE" | "EXPMODE" => {
                let Some(value) = parse_sysvar_toggle(value) else {
                    return invalid("0, 1, ON or OFF");
                };
                self.core.record_command(SETVAR_SELECTOR);
                self.core
                    .controller
                    .borrow_mut()
                    .session
                    .set_explode_mode(value);
                self.accept_session_mode()
            }
            // `CECOLOR` is the system-variable spelling of the existing session
            // `COLOR` token: route through the one COLOR command so the ACI
            // domain and Viewer refusal stay identical.
            "CECOLOR" => match super::super::commands::parse_color_argument(value) {
                Ok(payload) => self.dispatch_typed_argument(
                    SETVAR_SELECTOR,
                    CommandId::Extended(ExtendedCommandId::Color),
                    payload,
                ),
                Err(reason) => self.refuse_argument(reason),
            },
            // `CELTYPE`/`CELWEIGHT` are session current-property tokens for new
            // objects. Validate against the open drawing's own linetype table /
            // canonical lineweight list through the property grammar, then store
            // the normalized token; no drawing write, revision or undo entry.
            "CELTYPE" | "CELWEIGHT" | "CETRANSPARENCY" => {
                let controller = self.core.controller.borrow();
                if controller.session.app_mode() == cad_app::AppMode::Viewer {
                    return self.refuse_argument(format!(
                        "setvar.viewer_write: {name} is an authoring session token; Viewer mode                          may report it but not set it"
                    ));
                }
                let Some(drawing) = controller.drawing() else {
                    return self.refuse_argument(format!(
                        "setvar.no_document: SETVAR {name} needs an open drawing to validate the                          value"
                    ));
                };
                let key = match name {
                    "CELTYPE" => "linetype",
                    "CELWEIGHT" => "lineweight",
                    _ => "transparency",
                };
                let canonical = match cad_app::property_value::canonical_value(&drawing, key, value)
                {
                    Ok(canonical) => canonical,
                    Err(error) => {
                        return self
                            .refuse_argument(super::super::diagnostics::cad_error_text(&error))
                    }
                };
                drop(controller);
                self.core.record_command(SETVAR_SELECTOR);
                {
                    let mut controller = self.core.controller.borrow_mut();
                    match name {
                        "CELTYPE" => controller
                            .session
                            .drafting_extras
                            .set_current_linetype(canonical),
                        "CELWEIGHT" => controller
                            .session
                            .drafting_extras
                            .set_current_lineweight(canonical),
                        _ => controller
                            .session
                            .drafting_extras
                            .set_current_transparency(canonical),
                    }
                }
                self.accept_session_mode()
            }
            // `TEXTSTYLE` is the session current text style new text entities
            // resolve. The requested name must exist in the open drawing's own
            // style table (exact first, then the database's case-insensitive
            // match); the table's spelling is stored. Session-only: no drawing
            // write, revision bump, history entry or undo step.
            "TEXTSTYLE" => {
                let controller = self.core.controller.borrow();
                if controller.session.app_mode() == cad_app::AppMode::Viewer {
                    return self.refuse_argument(format!(
                        "setvar.viewer_write: {name} is an authoring session token; Viewer mode may report it but not set it"
                    ));
                }
                let Some(drawing) = controller.drawing() else {
                    return self.refuse_argument(format!(
                        "setvar.no_document: SETVAR {name} needs an open drawing to validate the value"
                    ));
                };
                let requested = value.trim();
                if requested.is_empty() || requested.chars().any(char::is_control) {
                    return invalid("one existing text style name");
                }
                let Some(style) = drawing.style_by_name(requested) else {
                    return self.refuse_argument(format!(
                        "setvar.unknown_text_style: the drawing has no text style named '{requested}'; SETVAR {name} changed nothing"
                    ));
                };
                let canonical = style.name.clone();
                drop(controller);
                self.core.record_command(SETVAR_SELECTOR);
                self.core
                    .controller
                    .borrow_mut()
                    .session
                    .drafting_extras
                    .set_current_text_style(canonical);
                self.accept_session_mode()
            }
            // `ELEV` and `FSMODE` are session tokens (the create funnel and `FS`
            // read them): each write rides the same command the typed setter line
            // dispatches, so there is exactly one setter and no drawing write.
            "ELEV" => match super::super::commands::parse_elev_argument(value) {
                Ok(payload) => self.dispatch_typed_argument(
                    SETVAR_SELECTOR,
                    CommandId::Extended(ExtendedCommandId::Elev),
                    payload,
                ),
                Err(reason) => self.refuse_argument(reason),
            },
            "FSMODE" => match super::super::commands::parse_fsmode_argument(value) {
                Ok(payload) => self.dispatch_typed_argument(
                    SETVAR_SELECTOR,
                    CommandId::Extended(ExtendedCommandId::FsMode),
                    payload,
                ),
                Err(reason) => self.refuse_argument(reason),
            },
            // `INSBASE` is the model-space insertion base point, written by the
            // ordinary `BASE` command (one header mutation, one revision).
            "INSBASE" => match parse_sysvar_point(value, 2, 3) {
                Some([x, y, z]) => self.dispatch_typed_argument(
                    SETVAR_SELECTOR,
                    CommandId::Extended(ExtendedCommandId::BasePoint),
                    CommandPayload::Points(vec![Point3 { x, y, z }]),
                ),
                _ => invalid("two or three decimals (`<x> <y> [<z>]`)"),
            },
            // `LIMMIN`/`LIMMAX` are the two corners of one rectangle: the payload
            // carries both, so the *unwritten* corner is read from the
            // authoritative drawing instead of being defaulted here. A drawing
            // that stores no other corner is refused by name — a half rectangle
            // is never invented.
            "LIMMIN" | "LIMMAX" => {
                let Some([x, y, _]) = parse_sysvar_point(value, 2, 2) else {
                    return invalid("two decimals (`<x> <y>`)");
                };
                let (min, max) = {
                    let controller = self.core.controller.borrow();
                    let Some(drawing) = controller.drawing() else {
                        return self.refuse_argument(
                            "setvar.no_document: SETVAR LIMMIN/LIMMAX needs an open drawing whose \
                             other limit corner can be read"
                                .to_string(),
                        );
                    };
                    (drawing.limits_min(), drawing.limits_max())
                };
                let (new_min, new_max) = if name == "LIMMIN" {
                    let Some(max) = max else {
                        return self.refuse_argument(format!(
                            "limits.other_corner_unset: SETVAR LIMMIN writes the minimum corner and                              keeps the stored LIMMAX, but this drawing stores no LIMMAX; set both                              corners with `LIMITS <min_x> <min_y> <max_x> <max_y>` (value {value:?}                              was not applied)"
                        ));
                    };
                    ([x, y], max)
                } else {
                    let Some(min) = min else {
                        return self.refuse_argument(format!(
                            "limits.other_corner_unset: SETVAR LIMMAX writes the maximum corner and                              keeps the stored LIMMIN, but this drawing stores no LIMMIN; set both                              corners with `LIMITS <min_x> <min_y> <max_x> <max_y>` (value {value:?}                              was not applied)"
                        ));
                    };
                    (min, [x, y])
                };
                self.dispatch_typed_argument(
                    SETVAR_SELECTOR,
                    CommandId::Extended(ExtendedCommandId::DrawingLimits),
                    CommandPayload::Points(vec![
                        Point3 {
                            x: new_min[0],
                            y: new_min[1],
                            z: 0.0,
                        },
                        Point3 {
                            x: new_max[0],
                            y: new_max[1],
                            z: 0.0,
                        },
                    ]),
                )
            }
            // The three persisted shell settings write through the same
            // validated/persisted settings path the `NAVVCUBEDISPLAY`
            // `DISPLAYVIEWCUBEIN2D` / `DISPLAYVIEWCUBEIN3D` selectors use. The
            // report form stays unmodelled (see `WRITE_ONLY_VARIABLES`), so this
            // never invents a read value.
            "NAVVCUBEDISPLAY" => {
                let Some(display) = parse_display_mask(value) else {
                    return invalid("0, 1, 2 or 3");
                };
                self.write_shell_setting(
                    SETVAR_SELECTOR,
                    CadSettingKey::NavvcubeDisplay,
                    CadSettingValue::Number(display),
                )
            }
            "DISPLAYVIEWCUBEIN2D" | "DISPLAYVIEWCUBEIN3D" => {
                let Some(enabled) = parse_sysvar_toggle(value) else {
                    return invalid("ON, OFF, 1 or 0");
                };
                let key = if name == "DISPLAYVIEWCUBEIN2D" {
                    CadSettingKey::ViewCubeIn2d
                } else {
                    CadSettingKey::ViewCubeIn3d
                };
                self.write_shell_setting(SETVAR_SELECTOR, key, CadSettingValue::Bool(enabled))
            }
            // The seven dynamic-input preference tokens write through the same
            // validated/persisted settings path `cad_set_setting` uses, so the
            // session mirror and the durable `preference.json` leaf stay in step.
            // Each value is one strict integer in its closed domain (never
            // clamped), and the drawing is untouched.
            name if cad_app::DynInputSetting::from_name(name).is_some() => {
                let setting = cad_app::DynInputSetting::from_name(name)
                    .expect("the guarded name resolves to its dynamic-input setting");
                let Some(parsed) = setting.parse_value(value) else {
                    return self.refuse_argument(format!(
                        "setvar.invalid_value: {name} needs one integer in {}, got '{value}'; nothing was written",
                        setting.range_text()
                    ));
                };
                let key = match setting {
                    cad_app::DynInputSetting::PiVis => CadSettingKey::DynPiVis,
                    cad_app::DynInputSetting::PiCoords => CadSettingKey::DynPiCoords,
                    cad_app::DynInputSetting::PiFormat => CadSettingKey::DynPiFormat,
                    cad_app::DynInputSetting::DiGrip => CadSettingKey::DynDigrip,
                    cad_app::DynInputSetting::DiVis => CadSettingKey::DynDiVis,
                    cad_app::DynInputSetting::Tooltips => CadSettingKey::DynTooltips,
                    cad_app::DynInputSetting::InfoTips => CadSettingKey::DynInfoTips,
                };
                self.write_shell_setting(
                    SETVAR_SELECTOR,
                    key,
                    CadSettingValue::Number(u32::from(parsed)),
                )
            }
            // `HPASSOC` (registry-scoped hatch associativity, default 1): one
            // strict 0/1 integer, written through the host's validated root
            // preference so the session mirror and `preference.json` stay in
            // step; the drawing is untouched.
            "HPASSOC" => {
                let Some(enabled) = cad_app::SessionState::parse_hatch_assoc(value) else {
                    return self.refuse_argument(format!(
                        "setvar.invalid_value: HPASSOC needs 0 or 1, got '{value}'; nothing was written"
                    ));
                };
                self.write_hatch_assoc(SETVAR_SELECTOR, enabled)
            }
            // `DIMASSOC` (registry-scoped dimension associativity, default 2):
            // one strict integer in 0..=2, written through the host's validated
            // root preference so the session mirror and `preference.json` stay
            // in step; the drawing is untouched.
            "DIMASSOC" => {
                let Some(mode) = cad_app::SessionState::parse_dim_assoc(value) else {
                    return self.refuse_argument(format!(
                        "setvar.invalid_value: DIMASSOC needs 0, 1 or 2, got '{value}'; nothing \
                         was written"
                    ));
                };
                self.write_dim_assoc(SETVAR_SELECTOR, mode)
            }
            // `HPGAPTOL` (registry-scoped hatch gap tolerance, default 0.0):
            // one plain non-negative finite decimal, written through the host's
            // validated root preference so the session mirror and
            // `preference.json` stay in step; the drawing is untouched.
            "HPGAPTOL" => {
                let Some(tolerance) = cad_app::SessionState::parse_hpgap_tol(value) else {
                    return self.refuse_argument(format!(
                        "setvar.invalid_value: HPGAPTOL needs one non-negative finite decimal, \
                         got '{value}'; nothing was written"
                    ));
                };
                self.write_hpgap_tol(SETVAR_SELECTOR, tolerance)
            }
            // `VPLAYEROVERRIDES` is a read-only live query; a write is refused
            // by name and nothing is stored.
            "VPLAYEROVERRIDES" => self.refuse_argument(format!(
                "setvar.read_only: VPLAYEROVERRIDES is read-only (whether the current paper \
                 layout's current viewport stores a layer override); use `SETVAR \
                 VPLAYEROVERRIDES` to read it and `VPLAYER FREEZE|THAW` to change overrides — \
                 value {value:?} was not applied"
            )),
            // `VPLAYEROVERRIDESMODE` (registry-scoped display/plot gate, default
            // 1): one strict 0/1 integer, written through the host's validated
            // root preference so the session mirror and `preference.json` stay
            // in step; `0` never prevents storing overrides.
            "VPLAYEROVERRIDESMODE" => {
                let Some(enabled) = cad_app::SessionState::parse_vplayer_overrides_mode(value)
                else {
                    return self.refuse_argument(format!(
                        "setvar.invalid_value: VPLAYEROVERRIDESMODE needs 0 or 1, got '{value}'; \
                         nothing was written"
                    ));
                };
                self.write_vplayer_overrides_mode(SETVAR_SELECTOR, enabled)
            }
            // `ZOOMWHEEL` (registry-scoped mouse-wheel zoom direction, default
            // 0): one strict 0/1 integer, written through the host's validated
            // root preference so the session mirror and `preference.json` stay
            // in step; the drawing is untouched.
            "ZOOMWHEEL" => {
                let Some(reversed) = cad_app::SessionState::parse_zoom_wheel(value) else {
                    return self.refuse_argument(format!(
                        "setvar.invalid_value: ZOOMWHEEL needs 0 or 1, got '{value}'; nothing was written"
                    ));
                };
                self.write_zoom_wheel(SETVAR_SELECTOR, reversed)
            }
            // The four stored-only Layer Settings drawing values (`LAYEREVAL`,
            // `LAYERNOTIFY`, `VISRETAIN`, `XREFOVERRIDE`).
            "LAYEREVAL" | "LAYERNOTIFY" | "VISRETAIN" | "XREFOVERRIDE" => {
                self.setvar_layer_setting(name, value)
            }
            // The three persisted Layer Settings preferences (`LAYEREVALCTL`,
            // `SHOWLAYERUSAGE`, `VISRETAINMODE`).
            "LAYEREVALCTL" | "SHOWLAYERUSAGE" | "VISRETAINMODE" => {
                self.setvar_layer_preference(name, value)
            }
            _ => self.refuse_argument(format!("setvar.unknown_variable: '{name}'")),
        }
    }
}
