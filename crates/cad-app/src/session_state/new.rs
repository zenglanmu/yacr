#![allow(unused_imports, unused_macros)]
use super::*;

impl SessionState {
    pub fn new(document: DocumentId, mode: AppMode) -> Self {
        SessionState {
            document,
            mode,
            active_space: SpaceId::Model,
            selection: SelectionSet::new(),
            // No click has named a table cell yet.
            table_cell: None,
            constraint_relations: Vec::new(),
            assembly_mates: Vec::new(),
            drawing_bom: Vec::new(),
            bom_columns: Vec::new(),
            bom_derived: Vec::new(),
            bom_templates: Vec::new(),
            revisions: Vec::new(),
            feature_rollback: Vec::new(),
            weldment_members: Vec::new(),
            weldment_caps: Vec::new(),
            weldment_gussets: Vec::new(),
            weldment_welds: Vec::new(),
            weld_profiles: Vec::new(),
            weld_symbols: Vec::new(),
            feature_history: Vec::new(),
            layer_overrides: LayerOverrideSet::new(),
            hidden_entities: SelectionSet::new(),
            refedit: RefEditSession::default(),
            ssx_filter: crate::ssx::SsxFilter::default(),
            layer_history: LayerOverrideHistory::new(),
            layer_states: LayerStates::new(),
            page_setups: PageSetupLibrary::new(),
            view_states: ViewStates::new(),
            navigation_step: None,
            textmask_groups: EntityGroups::new(),
            regen_generation: 0,
            maximized_viewport: None,
            viewport_markers: ViewportMarkers::default(),
            view_extras: ViewExtras::default(),
            drafting_extras: DraftingExtras::default(),
            modify_options: ModifyOptions::default(),
            ucs: UcsState::default(),
            press_pull_copy: false,
            last_press_pull_distance: None,

            tool: ToolState::Idle,
            dyn_lock: crate::dyn_input::DynLock::default(),
            dyn_settings: crate::session_state::DynInputSettings::default(),
            hatch_assoc: crate::session_state::hatch_assoc::DEFAULT_HATCH_ASSOC,
            vplayer_overrides_mode:
                crate::session_state::viewport_overrides_mode::DEFAULT_VPLAYER_OVERRIDES_MODE,
            zoom_wheel_reversed: crate::session_state::zoom_wheel::DEFAULT_ZOOM_WHEEL_REVERSED,
            layer_eval_ctl: crate::session_state::layer_preferences::DEFAULT_LAYER_EVAL_CTL,
            show_layer_usage: crate::session_state::layer_preferences::DEFAULT_SHOW_LAYER_USAGE,
            vis_retain_mode: crate::session_state::layer_preferences::DEFAULT_VIS_RETAIN_MODE,
            layer_drawing: crate::session_state::LayerDrawingSettings::default(),
            pending_tool_text: None,
            tool_generation: 0,
            generation: 0,
            backend: BackendChoice::Auto,
            active_layer: LayerId(0),
            current_dim_style: "Standard".to_string(),
            current_mleader_style: "Standard".to_string(),
            tool_parameters: ToolParameterStore::defaults(),
            snap_enabled: true,
            osnap_mode: Self::DEFAULT_OSNAP_MODE,
            qp_mode: Self::DEFAULT_QP_MODE,
            qp_location: Self::DEFAULT_QP_LOCATION,
            // Selection cycling starts off (AutoCAD's documented initial `0`).
            selection_cycling: Self::DEFAULT_SELECTION_CYCLING,
            // PICKADD starts on (the documented initial `2`: clicks add).
            pickadd: Self::DEFAULT_PICKADD,
            // The display grid starts hidden: AutoCAD-style grid chrome is an
            // opt-in aid, and a fresh session must not paint reference lines
            // before the user asks for them. `GRID`/F7 opens the session gate;
            // the persisted `view.overlays.grid` preference must also be on for
            // the host to draw it.
            grid_enabled: false,
            snap_grid_enabled: false,
            snap_spacing: crate::snap::DEFAULT_SNAP_SPACING,
            ortho_enabled: false,
            // `AUTOSNAP`/`POLARMODE` are bitcodes stored verbatim (registry
            // variables, never persisted in the document); `POLARANG`/
            // `POLARDIST`/`SNAPTYPE` hold their documented initial values.
            autosnap: crate::polar::DEFAULT_AUTOSNAP,
            polar_increment: crate::polar::DEFAULT_POLAR_INCREMENT_DEGREES,
            polar_additional: Vec::new(),
            polar_mode: crate::polar::DEFAULT_POLARMODE,
            polar_distance: crate::polar::DEFAULT_POLAR_DISTANCE,
            snap_type: crate::polar::SNAP_TYPE_GRID,
            hover_preview: true,
            hover_dwell_ms: 20,
            last_measurement: None,
            selected_measurement_kind: MeasurementToolKind::Distance,
            guide_mode: None,
            clipboard: Vec::new(),
            clipboard_base: None,
            last_erase: None,
            multiple: None,
            multiple_repeats: 0,
            sysvar_monitor: SysVarMonitor::default(),
            ml_styles: crate::MultilineStyleStore::default(),
        }
    }

    /// The previous captured point of the active capture, for `ORTHO`.
    ///
    /// `None` for an idle/pick-only tool: the first pick of a tool has no
    /// direction to constrain against (grid snap still applies, it needs no
    /// previous point). A **pending entity-pick** step is excluded as well — an
    /// entity pick is not a point entry and its commit path
    /// ([`SessionState::capture_draw_pick`]) bypasses the constraints, so a
    /// constrained preview there would disagree with the commit.
    pub(crate) fn ortho_previous_point(&self) -> Option<Point3> {
        match &self.tool {
            ToolState::Drawing(capture) => {
                let pending_pick =
                    capture.tool.points().len() < capture.tool.kind().picked_step_count();
                if pending_pick {
                    None
                } else {
                    capture.tool.points().last().copied()
                }
            }
            ToolState::Measuring(tool) => tool.points().last().copied(),
            ToolState::Idle | ToolState::Selecting | ToolState::Panning => None,
        }
    }

    /// Apply the session drafting constraints to one candidate point.
    ///
    /// The full order of a point entry is:
    ///
    /// 1. **object snap** — already applied by the host before the point reaches
    ///    the session ([`crate::host::HostController::capture_tool_point`]);
    /// 2. **grid snap** — [`crate::snap::snap_point`], X and Y quantised to the
    ///    session spacing, Z untouched. While PolarSnap is active
    ///    (`SNAPTYPE = 1` plus the grid-snap switch) this step is skipped: PolarSnap
    ///    **replaces** grid snap and quantises the distance along the tracking ray
    ///    instead;
    /// 3. **the directional constraint** — exactly one of
    ///    [`crate::polar::polar_constrain`] (polar tracking, `AUTOSNAP` bit `8`)
    ///    and [`crate::ortho::ortho_constrain_point`] (`ORTHO`). The two are
    ///    mutually exclusive by their setters, so this helper never has to choose
    ///    between them; a session that somehow held both would still track polar,
    ///    because that is the constraint checked first.
    ///
    /// Capture and preview both call this one helper, so a rubber band can never
    /// disagree with the committed point (and grid snap can never silently
    /// diverge from either directional constraint). The raw (grid-snapped) point is
    /// returned unchanged while every switch is off or when the tool has no
    /// previous captured point.
    ///
    /// The **grip drag** is the third caller (`cad-host`'s `input/grip_drag.rs`):
    /// a dragged handle is another point entry, so it must obey the same two
    /// switches in the same order rather than growing a second constraint solver.
    /// There `previous` is the grip's discarded-original position and `raw` keeps
    /// the handle's own `z`. An invalid spacing needs no special arm here —
    /// [`crate::snap::snap_point`] passes a point through unchanged when the
    /// spacing is not finite and strictly positive, and
    /// [`SessionState::set_snap_spacing`] refuses such a value on write, so an
    /// unusable spacing means the switch has no effect (never a fabricated one).
    pub fn constrained_point(&self, previous: Option<Point3>, raw: Point3) -> Point3 {
        let constrained = if self.polar_tracking_enabled() {
            if let Some(previous) = previous {
                // Polar tracking owns the point entry: grid snap (unless PolarSnap
                // replaced it) then the polar ray. Nothing is acquired when the
                // cursor is not near a tracked angle, so the input point is kept.
                let input = self.polar_input_point(raw);
                crate::polar::polar_constrain(
                    previous,
                    input,
                    self.polar_settings(),
                    self.polar_additional_effective(),
                )
                .point
            } else {
                let snapped =
                    crate::snap::snap_point(self.snap_grid_enabled, self.snap_spacing, raw);
                crate::ortho::ortho_constrain_point(self.ortho_enabled, previous, snapped)
            }
        } else {
            let snapped = crate::snap::snap_point(self.snap_grid_enabled, self.snap_spacing, raw);
            crate::ortho::ortho_constrain_point(self.ortho_enabled, previous, snapped)
        };
        // The host-side dynamic-input lock pins its own field on top of the
        // constrained point (`tool cursor → grid snap → polar/ORTHO → lock`), so
        // the preview and the commit below share this one helper and cannot
        // disagree.
        self.apply_dyn_lock(previous, constrained)
    }

    /// Apply the drafting constraints to a preview cursor.
    ///
    /// The preview is a projection of the same pending point entry the next click
    /// commits, so it must show the constrained value rather than the raw cursor.
    /// `None` (no cursor) stays `None`.
    pub(crate) fn constrained_cursor(
        &self,
        previous: Option<Point3>,
        cursor: Option<Point3>,
    ) -> Option<Point3> {
        cursor.map(|raw| self.constrained_point(previous, raw))
    }

    /// Whether idle pointer movement previews the entity under the cursor.
    ///
    /// See [`SessionState::set_hover_preview`] for the AutoCAD-matching default.
    pub fn hover_preview(&self) -> bool {
        self.hover_preview
    }

    /// The current value of one session tool parameter (ADR 0016 decision A).
    ///
    /// Session/display state only; the store is initialised to each parameter's
    /// documented default.
    pub fn tool_parameter(&self, parameter: ToolParameter) -> ToolValue {
        self.tool_parameters.get(parameter)
    }

    /// The session POLYGON side count (ADR 0015 decision C, now carried by the
    /// general channel as [`ToolParameter::PolygonSides`]).
    ///
    /// Session/display state only; the default is [`DEFAULT_POLYGON_SIDES`] (4,
    /// AutoCAD's `POLYSIDES` initial value).
    pub fn polygon_sides(&self) -> u32 {
        match self.tool_parameter(ToolParameter::PolygonSides) {
            ToolValue::Number(sides) => sides as u32,
            // The store validates on write, so `PolygonSides` is always a number;
            // the flag arm is unreachable and falls back to the documented default.
            ToolValue::Flag(_) => DEFAULT_POLYGON_SIDES,
        }
    }

    /// Set one session tool parameter through the single general channel.
    ///
    /// Authorizes the parameter's own create/edit command (all Work-only, so a
    /// Viewer-mode set is an explicit `PermissionDenied`), then validates the
    /// value against the parameter's kind and range with
    /// [`ToolParameter::validate`] — an out-of-range or wrong-kind value is an
    /// explicit `InvalidInput`, never a silent clamp, and never mutates the store.
    /// The value is session state: a tool switch, a cancel and a document edit
    /// leave it untouched; only a session rebuild resets it to the default.
    pub fn set_tool_parameter(
        &mut self,
        parameter: ToolParameter,
        value: ToolValue,
    ) -> CadResult<()> {
        // Transient dynamic-input lock keys ride this one typed channel but
        // never enter the retained parameter store: they are validated against
        // the live drawing step's projected fields and session state only.
        if parameter.is_dyn_lock() {
            return self.apply_dyn_lock_parameter(parameter, value);
        }
        for command in authorizing_commands(parameter) {
            self.authorize(*command)?;
        }
        parameter.validate(value)?;
        self.tool_parameters.set(parameter, value);
        // A parameter that selects the interactive shape (ALIGN pairs, BREAK `F`,
        // LENGTHEN `DY`, DIVIDE block) re-plans the active capture while the
        // captured points still fit; every other parameter is untouched here.
        self.refresh_draw_capture_plan();
        Ok(())
    }

    /// Record whether the current PressPull pick asked for a face copy (Ctrl).
    pub fn set_press_pull_copy(&mut self, copy: bool) {
        self.press_pull_copy = copy;
    }

    /// Remember the last successful PressPull distance for the double-click
    /// repeat. The distance is the signed one the command actually applied.
    pub fn record_press_pull_distance(&mut self, distance: f64) {
        self.last_press_pull_distance = Some(distance);
    }

    /// The last ERASE snapshot, if any (`OOPS`'s whole input).
    pub(crate) fn last_erase(&self) -> Option<&EraseSnapshot> {
        self.last_erase.as_ref()
    }

    /// Replace (or clear) the last ERASE snapshot.
    ///
    /// A snapshot whose document is not this session's document is dropped
    /// instead of stored, so the invariant "the snapshot belongs to the open
    /// document" cannot be broken by a caller.
    pub(crate) fn set_last_erase(&mut self, snapshot: Option<EraseSnapshot>) {
        self.last_erase = snapshot.filter(|snapshot| snapshot.document == self.document);
    }

    /// **Test-only**: store a parameter value without validation.
    ///
    /// This exists so a contract test can reach a command's own defensive
    /// re-validation of a value the typed channel would already have refused
    /// (today: a HATCH predefined pattern index past the implemented table).
    /// It is `#[cfg(test)]`, so no wire request, host or UI path can inject an
    /// unvalidated value.
    #[cfg(test)]
    pub(crate) fn force_tool_parameter(&mut self, parameter: ToolParameter, value: ToolValue) {
        self.tool_parameters.set(parameter, value);
    }

    /// Set the session POLYGON side count, refusing out-of-range input.
    ///
    /// A thin convenience over [`SessionState::set_tool_parameter`] — the general
    /// store is the single authority for validation and storage (this is **not** a
    /// second entrance: the wire request, the IPC and the session channel are all
    /// the general one). The range is
    /// [`crate::draw_tool::MIN_POLYGON_SIDES`]`..=`[`crate::draw_tool::MAX_POLYGON_SIDES`]
    /// (AutoCAD's `POLYSIDES` legal range); an out-of-range value is an explicit
    /// `InvalidInput`, never a silent clamp. Work-only: the create commands (and
    /// therefore this parameter) are refused in Viewer mode.
    pub fn set_polygon_sides(&mut self, sides: u32) -> CadResult<()> {
        self.set_tool_parameter(
            ToolParameter::PolygonSides,
            ToolValue::Number(f64::from(sides)),
        )
    }

    /// Enable or disable the idle hover entity preview for this session.
    ///
    /// Session/display state only: no database write, no history entry and no
    /// ChangeSet. The default is **`true`**, matching AutoCAD's
    /// `SELECTIONPREVIEW` initial value `3`; `HOVERPREVIEW` turns it off. The
    /// dwell remains a documented deviation (AutoCAD has no hover timer).
    /// Object-snap markers are unaffected: they remain gated on an active point
    /// prompt.
    pub fn set_hover_preview(&mut self, enabled: bool) {
        self.hover_preview = enabled;
    }

    /// Flip the idle hover entity preview and return the new state.
    pub fn toggle_hover_preview(&mut self) -> bool {
        self.hover_preview = !self.hover_preview;
        self.hover_preview
    }

    /// How long a resolved hover must stay stable before it is tinted, in
    /// milliseconds.
    ///
    /// **A deliberate deviation from AutoCAD**, which has no hover timer; see
    /// [`SessionState::set_hover_dwell_ms`]. It is a documented extension, never
    /// presented as AutoCAD parity.
    pub fn hover_dwell_ms(&self) -> u64 {
        self.hover_dwell_ms
    }

    /// Set the hover dwell in milliseconds (`0` = immediate highlight).
    ///
    /// Session/display state only: no database write, no history entry, no
    /// ChangeSet. The default is **20 ms** (lowered from 300 ms by the product
    /// owner; at 60 Hz that is roughly one frame), an explicit product extension —
    /// AutoCAD defines no dwell for `SELECTIONPREVIEW` (the highlight is
    /// immediate, distance-gated only). The dwell is honoured only while the
    /// preview is enabled.
    pub fn set_hover_dwell_ms(&mut self, dwell_ms: u64) {
        self.hover_dwell_ms = dwell_ms;
    }

    pub fn authorize(&self, command: CommandId) -> CadResult<()> {
        if self.mode == AppMode::Viewer && command.requires_work_mode() {
            Err(CadError::PermissionDenied)
        } else {
            Ok(())
        }
    }

    /// The current session mode (`Viewer` / `Work`).
    ///
    /// Read-only projection of the mode set by [`Self::switch_mode`]; session
    /// state only, never a drawing write.
    pub fn app_mode(&self) -> AppMode {
        self.mode
    }

    /// Switch modes; an unconfirmed tool is cancelled, never silently committed.
    pub fn switch_mode(&mut self, mode: AppMode) -> CadResult<()> {
        if self.mode != mode {
            self.tool = ToolState::Idle;
            self.dyn_lock.clear();
            self.bump_tool_generation();
        }
        self.mode = mode;
        Ok(())
    }

    /// Cancel the current tool and any preview, returning to navigation.
    ///
    /// Cancelling never opens a transaction, so a cancelled measurement always
    /// leaves the drawing database and history untouched.
    pub fn cancel_tool(&mut self) -> CadResult<()> {
        if !matches!(self.tool, ToolState::Idle) {
            self.tool = ToolState::Idle;
            self.dyn_lock.clear();
            self.pending_tool_text = None;
            self.guide_mode = None;
            self.bump_tool_generation();
        }
        // A pointer release ends the continuous pan/orbit run; the next one
        // records its own pre-change step even without an intervening command.
        self.navigation_step = None;
        Ok(())
    }

    pub(crate) fn bump_tool_generation(&mut self) {
        self.tool_generation = self.tool_generation.saturating_add(1);
    }

    /// Begin drawing capture and snapshot the current selection identity.
    pub fn begin_draw(&mut self, kind: DrawToolKind) -> CadResult<()> {
        // A new capture never inherits a previous typed block name.
        self.pending_tool_text = None;
        // Nor a previous step's dynamic-input lock.
        self.dyn_lock.clear();
        // The command this capture belongs to is the one `DrawToolKind::command`
        // records (one mapping shared with the `MULTIPLE` repeat loop): the kind
        // is not always one command — `COPYBASE`/`CUTBASE` share the
        // `CopyBase` shape but differ in authorization and payload — so the
        // command, not the kind, is the stored identity.
        let command = kind.command();
        self.authorize(command)?;
        let selection = self.selection.refs().to_vec();
        let mut tool = DrawTool::new(kind, selection.len());
        // The parameter-selected interactive shapes are fixed from the **live**
        // session values when the capture starts (and re-planned by
        // `set_tool_parameter` while the capture still fits): ALIGN's pair count,
        // BREAK's `F` override and LENGTHEN's dynamic mode add or remove picks,
        // while DIVIDE's block option adds the terminal block-name step.
        let plan = self.draw_capture_plan(kind);
        tool.set_point_target(plan.point_target);
        tool.set_text_required(plan.text_required);
        tool.set_window_mode(plan.window_mode);
        // A point-capturing edit started with nothing selected begins in
        // AutoCAD's "Select objects" phase: clicks/box select fill the capture
        // and Enter (the host's `finish_preselection`) starts the point run. A
        // capture that already has a selection goes straight to its points.
        tool.start_selection_phase(selection.len());
        self.tool = ToolState::Drawing(Box::new(DrawCapture {
            tool,
            selection,
            command,
        }));
        self.bump_tool_generation();
        Ok(())
    }

    /// Begin the interactive bare-`WALL` capture.
    ///
    /// A wall baseline is a LINE, so this reuses the LINE capture instead of
    /// introducing a second two-point shape. The capture is fixed at exactly two
    /// points and its recorded command is `WALL`, which is what makes the normal
    /// two-point `DrawIntent::Line` confirm as a wall (see
    /// [`Self::draw_intent`]) and what the host maps to the ordinary `WALL`
    /// payload. The selected-baseline path never reaches this method.
    pub fn begin_wall_capture(&mut self) -> CadResult<()> {
        self.begin_draw(DrawToolKind::Line)?;
        let ToolState::Drawing(capture) = &mut self.tool else {
            return Err(CadError::InvalidInput(
                "wall.tool: the capture did not start".into(),
            ));
        };
        capture.command = CommandId::Wall;
        capture.tool.set_point_target(Some(2));
        Ok(())
    }

    /// Enter selection mode, replacing any active drawing or measurement tool.
    pub fn begin_selecting(&mut self) {
        self.tool = ToolState::Selecting;
        self.dyn_lock.clear();
        self.bump_tool_generation();
    }

    /// Whether the active drawing capture is still waiting for its
    /// **pre-selection** and therefore accepts selection changes without being
    /// replaced.
    ///
    /// This is the one predicate the click/box paths and the `Select` command
    /// share: a zero-point pre-selection tool (`HATCH`, `DIVIDE`, `SCALETEXT`)
    /// keeps running while the user picks boundary/object entities, instead of
    /// the historical behaviour where a click was a capture point the tool
    /// refused (so the click appeared to do nothing).
    pub fn selection_waiting(&self) -> bool {
        matches!(&self.tool, ToolState::Drawing(capture) if capture.tool.awaits_selection())
    }

    /// Install a selection produced by a selection command (click, box select or
    /// `SELECTALL`).
    ///
    /// A capture waiting for its pre-selection **keeps running** and adopts the
    /// new refs as its own input, so the following Enter confirms it. A HATCH
    /// *Pick points* capture also keeps running (and adopts the refs as its
    /// last selection) because its creation-time boundary options
    /// (`HATCHBOUNDARYSET` / `HATCHREMOVEBOUNDARIES` / `HATCHADDBOUNDARIES`)
    /// read the **current** selection while the capture is live; a click still
    /// captures an internal point, so the Select Objects routing is unchanged.
    /// Every other state keeps the historical behaviour: the capture is
    /// discarded and the session enters ordinary selection mode. That is why
    /// selecting during a point capture (`LINE`, `MOVE`, …) still cancels it.
    ///
    /// Replacing the selection always drops the current table cell: a cell
    /// belongs to the table that was clicked, so a window/`SELECTALL` selection
    /// of the same table must not resurrect an address the user did not point
    /// at. The click path re-stamps it right after this command (see
    /// [`crate::table_cell`]).
    pub fn adopt_selection(&mut self, selection: SelectionSet) {
        let keep = self.selection_waiting()
            || matches!(
                &self.tool,
                ToolState::Drawing(capture) if capture.tool.kind() == DrawToolKind::HatchPick
            );
        self.selection = selection;
        self.table_cell = None;
        if keep {
            let refs = self.selection.refs().to_vec();
            let count = refs.len();
            if let ToolState::Drawing(capture) = &mut self.tool {
                capture.selection = refs;
                capture.tool.set_selection_count(count);
            }
            self.bump_tool_generation();
        } else {
            self.begin_selecting();
        }
    }

    /// Finish the **"Select objects" phase** of a point-capturing edit command,
    /// after Enter.
    ///
    /// Returns `true` when the phase was open and the selection is non-empty:
    /// the capture keeps running, and its next click is the first point instead
    /// of another selection. Returns `false` for every zero-point pre-selection
    /// kind (their Enter confirms the command) and while the selection is still
    /// empty (there is nothing to act on, so the ordinary confirm path reports
    /// that refusal).
    pub fn finish_preselection(&mut self) -> bool {
        let finished = match &mut self.tool {
            ToolState::Drawing(capture) => capture.tool.finish_selection_phase(),
            ToolState::Idle
            | ToolState::Selecting
            | ToolState::Panning
            | ToolState::Measuring(_) => false,
        };
        if finished {
            self.bump_tool_generation();
        }
        finished
    }

    /// Start or restart the selected measurement algorithm.
    pub fn begin_measurement(&mut self, kind: MeasurementToolKind) -> CadResult<()> {
        self.authorize(CommandId::Measure)?;
        self.guide_mode = None;
        self.selected_measurement_kind = kind;
        self.tool = ToolState::Measuring(MeasurementTool::new(kind));
        self.dyn_lock.clear();
        self.bump_tool_generation();
        Ok(())
    }

    /// Start a measurement that also writes one guide on completion.
    ///
    /// Work-only: a guide is a document table write, so Viewer refuses before
    /// the capture starts. The ordinary `DIST`/`PROTRACTOR` measurement stays
    /// read-only and legal in Viewer.
    pub fn begin_guide_measurement(&mut self, mode: crate::GuideMode) -> CadResult<()> {
        if self.mode == AppMode::Viewer {
            return Err(CadError::PermissionDenied);
        }
        self.begin_measurement(mode.measurement_kind())?;
        self.guide_mode = Some(mode);
        Ok(())
    }

    /// Set the guide mode after a typed guide capture started.
    pub fn set_guide_mode(&mut self, mode: crate::GuideMode) {
        self.guide_mode = Some(mode);
    }

    /// The pending guide mode, if the active capture came from a guide mode.
    pub fn guide_mode(&self) -> Option<crate::GuideMode> {
        self.guide_mode
    }

    /// Consume the pending guide mode (the commit path writes the guide).
    pub fn take_guide_mode(&mut self) -> Option<crate::GuideMode> {
        self.guide_mode.take()
    }

    /// Change the retained measurement choice, restarting capture if active.
    pub fn set_measurement_kind(&mut self, kind: MeasurementToolKind) -> CadResult<()> {
        self.selected_measurement_kind = kind;
        Ok(())
    }

    pub fn selected_measurement_kind(&self) -> MeasurementToolKind {
        self.selected_measurement_kind
    }
}
