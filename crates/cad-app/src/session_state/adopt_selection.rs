impl SessionState {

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
