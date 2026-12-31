#![allow(unused_imports, unused_macros)]
use super::*;

impl SessionState {
    /// Replace any active capture with pan navigation without dispatching a Pan command.
    pub fn begin_pan(&mut self) {
        self.tool = ToolState::Panning;
        self.dyn_lock.clear();
        self.bump_tool_generation();
        self.navigation_step = None;
        // A tool takeover is not part of any bracketed gesture: close the
        // bracket so a later change cannot merge into a stale segment.
        self.navigation_gesture = None;
    }

    /// Clear only the active draw/measurement cursor, preserving capture and generation.
    pub fn clear_cursor(&mut self) {
        match &mut self.tool {
            ToolState::Drawing(capture) => capture.tool.set_cursor(None),
            ToolState::Measuring(tool) => tool.set_cursor(None),
            ToolState::Idle | ToolState::Selecting | ToolState::Panning => {}
        }
    }

    /// Capture a finite point in the active drawing or measurement tool.
    /// Returns whether an auto-completing measurement became ready.
    ///
    /// For the entity-picking draw kinds (TRIM/EXTEND) this is **not** the
    /// capture path: their steps are entity picks and go through
    /// [`SessionState::capture_draw_pick`] with the ref the host resolved at
    /// capture time. A blind point for such a kind is refused rather than
    /// stored (see [`DrawTool::push_point`]).
    ///
    /// While the session `SNAP` (grid snap) switch is on the point is quantised
    /// to the nearest multiple of the session snap spacing in X and Y, and while
    /// `ORTHO` is on the (already snapped) point is then constrained against the
    /// tool's **previous captured point** (see [`crate::snap`] and
    /// [`crate::ortho`]). The first point of a tool has no previous point, so only
    /// grid snap applies to it. The host resolves object snapping *first* and
    /// passes the snapped point in, so the documented order is object snap →
    /// grid snap → ortho — a deliberate, spelled-out ordering rather than a claim
    /// of AutoCAD's internal order. Only the stored point differs: no database,
    /// history or preference write is involved, and `z` is never moved.
    pub fn capture_point(&mut self, point: Point3) -> CadResult<bool> {
        self.capture_point_with_snap(point, None)
    }

    /// Capture a point together with the object-snap provenance the host resolved
    /// for it.
    ///
    /// This is the capture entry of the host's acquisition funnel
    /// ([`crate::host::HostController::capture_tool_point`]); `snap` is the
    /// candidate whose point the host already substituted, or `None`. The
    /// provenance is stored beside the point so `ID` can report it
    /// ([`crate::PointReport`]).
    ///
    /// **`ID` skips the grid-snap/`ORTHO` constraint.** For every other tool the
    /// constraint chain documented on [`SessionState::capture_point`] applies
    /// unchanged; for `ID` the reported coordinate must be the coordinate the user
    /// aimed at (the snapped point, or the raw pick), so re-quantising it onto the
    /// grid or onto an orthographic axis would report a point the user never
    /// picked. This is our declared rule, recorded in
    /// [`crate::point_report`]'s module docs.
    /// Push one **raw** freehand sample into the active FREEHAND capture.
    ///
    /// The stroke is the hand's own path: unlike [`Self::capture_point_with_snap`]
    /// this applies no snap candidate and no ortho constraint (either would turn a
    /// freehand stroke into a staircase), and it never resolves a pick. A capture
    /// of any other kind refuses by name, so a stray sample can never feed an
    /// unrelated tool.
    pub fn capture_freehand_point(&mut self, point: Point3) -> CadResult<()> {
        match &mut self.tool {
            ToolState::Drawing(capture) if capture.tool.kind() == DrawToolKind::Freehand => {
                capture.tool.push_point(point)
            }
            _ => Err(CadError::InvalidInput(
                "no freehand capture is active".into(),
            )),
        }
    }

    pub fn capture_point_with_snap(
        &mut self,
        point: Point3,
        snap: Option<crate::point_report::InputSnap>,
    ) -> CadResult<bool> {
        if !point.x.is_finite() || !point.y.is_finite() || !point.z.is_finite() {
            return Err(CadError::InvalidInput("tool point must be finite".into()));
        }
        let identifying = matches!(
            &self.tool,
            ToolState::Measuring(tool) if tool.kind() == MeasurementToolKind::Id
        );
        let point = if identifying {
            point
        } else {
            self.constrained_point(self.ortho_previous_point(), point)
        };
        let pending_text = self.pending_tool_text.clone();
        let result = match &mut self.tool {
            ToolState::Drawing(capture) => {
                capture.tool.push_point(point)?;
                if matches!(
                    capture.tool.kind(),
                    DrawToolKind::InsertBlock | DrawToolKind::BlockDefine
                ) && capture.tool.awaiting_text()
                {
                    if let Some(name) = pending_text {
                        capture.tool.set_text(&name)?;
                        Ok(true)
                    } else {
                        Ok(false)
                    }
                } else {
                    Ok(false)
                }
            }
            ToolState::Measuring(tool) => {
                tool.push_point_with_snap(point, snap);
                Ok(tool.auto_ready())
            }
            _ => Err(CadError::InvalidInput(
                "no point-capture tool is active".into(),
            )),
        };
        // The lock constrains the point entry that just committed; the next step
        // (or a ready capture) starts unlocked.
        if result.is_ok() {
            self.dyn_lock.clear();
        }
        result
    }

    /// Capture one entity pick (TRIM/EXTEND, CHAMFER/FILLET, the DIM* radial
    /// family and TEXTEDIT): the raw point and the resolved ref.
    ///
    /// The ref is resolved by the host **at capture time** through the one pick
    /// path; this method only stores the pair atomically, so the entity the user
    /// saw is exactly the one the commit will use. It refuses when no drawing
    /// tool is active or when the active kind is not an entity picker.
    pub fn capture_draw_pick(&mut self, point: Point3, reference: SelectionRef) -> CadResult<()> {
        let result = match &mut self.tool {
            ToolState::Drawing(capture) => capture.tool.push_pick(point, reference),
            _ => Err(CadError::InvalidInput("no drawing tool is active".into())),
        };
        if result.is_ok() {
            self.dyn_lock.clear();
        }
        result
    }

    /// The active drawing tool's kind, or `None` when no drawing capture is
    /// active. The host reads it to apply kind-specific pick rules (TEXTEDIT
    /// validates its pick and records the current string).
    /// Capture one **exact** world point, bypassing object snap and the
    /// drafting constraints (grid/ortho).
    ///
    /// Typed coordinates (`#4.0,6.75`, `@2,1`) are precise input: the user named
    /// the point, so snapping it to a nearby vertex or forcing it onto an ortho
    /// axis would silently change the value. This is the same capture state
    /// machine as a picked point, only without the resolution step. A non-finite
    /// point, or no point-capture tool, is refused by name.
    pub fn capture_exact_point(&mut self, point: Point3) -> CadResult<bool> {
        if !point.x.is_finite() || !point.y.is_finite() || !point.z.is_finite() {
            return Err(CadError::InvalidInput("tool point must be finite".into()));
        }
        let result = match &mut self.tool {
            ToolState::Drawing(capture) => {
                capture.tool.push_point(point)?;
                Ok(false)
            }
            ToolState::Measuring(tool) => {
                tool.push_point_with_snap(point, None);
                Ok(tool.auto_ready())
            }
            _ => Err(CadError::InvalidInput(
                "no point-capture tool is active".into(),
            )),
        };
        if result.is_ok() {
            self.dyn_lock.clear();
        }
        result
    }

    /// The last captured point of the active drawing tool, if any.
    pub fn last_draw_point(&self) -> Option<Point3> {
        match &self.tool {
            ToolState::Drawing(capture) => capture.tool.points().last().copied(),
            _ => None,
        }
    }

    /// Close the active LINE capture back to its first point.
    pub fn request_draw_close(&mut self) -> CadResult<()> {
        let result = match &mut self.tool {
            ToolState::Drawing(capture) => capture.tool.request_line_close(),
            _ => Err(CadError::InvalidInput("no drawing tool is active".into())),
        };
        if result.is_ok() {
            self.dyn_lock.clear();
        }
        result
    }

    /// Undo the most recent capture step: a LINE vertex (dropping the last
    /// segment) or a HATCH *Pick points* internal point.
    ///
    /// This is a capture-state drop only — nothing is written, and the remaining
    /// seeds are what the next Enter applies.
    pub fn undo_draw_point(&mut self) -> CadResult<()> {
        let result = match &mut self.tool {
            ToolState::Drawing(capture) => capture.tool.undo_last_point(),
            _ => Err(CadError::InvalidInput("no drawing tool is active".into())),
        };
        // Undo changes the step's base/fields, so the previous step's lock must
        // not resurrect when the point count returns to an earlier value.
        if result.is_ok() {
            self.dyn_lock.clear();
        }
        result
    }

    pub fn draw_kind(&self) -> Option<DrawToolKind> {
        match &self.tool {
            ToolState::Drawing(capture) => Some(capture.tool.kind()),
            _ => None,
        }
    }

    /// Record the `TEXTEDIT` prefill (the picked entity's current string).
    ///
    /// Presentation only: the edit command re-reads the entity at apply time.
    /// A no-op for any non-drawing tool.
    pub fn set_draw_text_prefill(&mut self, prefill: Option<String>) {
        if let ToolState::Drawing(capture) = &mut self.tool {
            capture.tool.set_text_prefill(prefill);
        }
    }

    /// Record the entity under the cursor for the pending pick step.
    ///
    /// Presentation feedback only (never a commit source); a no-op for any tool
    /// that is not a drawing tool.
    pub fn set_draw_candidate(&mut self, candidate: Option<SelectionRef>) {
        if let ToolState::Drawing(capture) = &mut self.tool {
            capture.tool.set_candidate(candidate);
        }
    }

    /// Move the preview cursor without advancing the lifecycle generation.
    pub fn move_cursor(&mut self, point: Point3) -> CadResult<()> {
        if !point.x.is_finite() || !point.y.is_finite() || !point.z.is_finite() {
            return Err(CadError::InvalidInput("tool cursor must be finite".into()));
        }
        match &mut self.tool {
            ToolState::Drawing(capture) => capture.tool.set_cursor(Some(point)),
            ToolState::Measuring(tool) => tool.set_cursor(Some(point)),
            _ => return Err(CadError::InvalidInput("no cursor tool is active".into())),
        }
        Ok(())
    }

    pub fn draw_preview(&self) -> Option<DrawPreview> {
        match &self.tool {
            ToolState::Drawing(capture) => Some(self.annotate_draw_preview(capture.tool.preview())),
            _ => None,
        }
    }

    /// Apply the session drafting constraints to a measurement preview cursor.
    ///
    /// The measurement overlay builds its rubber band from
    /// [`MeasurementPreview::cursor`] exactly like the draw overlay, so it is
    /// constrained the same way: measurement points enter through
    /// [`SessionState::capture_point`] and must preview what they will commit
    /// (grid snap, then ortho).
    pub(crate) fn annotate_measurement_preview(
        &self,
        mut preview: MeasurementPreview,
    ) -> MeasurementPreview {
        // `ID` never applies the drafting constraints (see
        // [`SessionState::capture_point_with_snap`]), so its preview cursor must
        // not be constrained either: the rubber band would otherwise show a point
        // the commit will never report.
        if preview.kind == MeasurementToolKind::Id {
            return preview;
        }
        preview.cursor = self.constrained_cursor(preview.points.last().copied(), preview.cursor);
        preview
    }

    /// Submit the terminal text of a text tool (ADR 0019 decision A.1).
    ///
    /// The authoritative validation lives in [`DrawTool::set_text`] (state,
    /// emptiness, the 1024-character bound), so this is the single entrance used
    /// by the host after `cad_set_tool_text`. A refusal names its reason and
    /// touches nothing; on success the stored text makes the pending command
    /// complete on the next confirmation — the host calls
    /// [`HostController::confirm_draw_traced`] immediately (text is terminal).
    pub fn set_tool_text(&mut self, text: &str) -> CadResult<()> {
        match &mut self.tool {
            ToolState::Drawing(capture) => capture.tool.set_text(text),
            _ => Err(CadError::InvalidInput(
                "tool.text_not_awaiting: no drawing tool is active".into(),
            )),
        }
    }

    /// The first `Esc` while a text prompt is open (ADR 0019 decision A.1).
    ///
    /// Pure focus validation: the tool stays active and still awaits text. A
    /// second `Esc` is the ordinary cancel ([`Self::cancel_tool`]).
    pub fn dismiss_text_focus(&self) -> CadResult<()> {
        match &self.tool {
            ToolState::Drawing(capture) => capture.tool.dismiss_text_focus(),
            _ => Err(CadError::InvalidInput(
                "tool.text_not_awaiting: no drawing tool is active".into(),
            )),
        }
    }

    /// Whether the active tool awaits its terminal text.
    pub fn draw_awaiting_text(&self) -> bool {
        matches!(&self.tool, ToolState::Drawing(capture) if capture.tool.awaiting_text())
    }

    pub fn draw_selection_snapshot(&self) -> Option<&[SelectionRef]> {
        match &self.tool {
            ToolState::Drawing(capture) => Some(&capture.selection),
            _ => None,
        }
    }

    /// The [`CommandId`] of the active drawing capture, or `None` when no drawing
    /// capture is active.
    ///
    /// The single authority the host reads to map a confirmed
    /// [`DrawIntent::CopyBase`] to its payload: `COPYBASE` captures into the
    /// clipboard only, `CUTBASE` captures **and** deletes, and both start the same
    /// capture shape, so the payload can only be chosen from the command.
    pub fn draw_command(&self) -> Option<CommandId> {
        match &self.tool {
            ToolState::Drawing(capture) => Some(capture.command),
            _ => None,
        }
    }

    pub fn tool_snapshot(&self) -> ToolSnapshot {
        match &self.tool {
            ToolState::Idle => ToolSnapshot::Idle,
            ToolState::Selecting => ToolSnapshot::Selecting,
            ToolState::Drawing(capture) => {
                ToolSnapshot::Drawing(self.annotate_draw_preview(capture.tool.preview()))
            }
            ToolState::Measuring(tool) => {
                ToolSnapshot::Measuring(self.annotate_measurement_preview(tool.preview()))
            }
            ToolState::Panning => ToolSnapshot::Panning,
        }
    }

    /// Clear an active tool after successful execution, invalidating stale input.
    pub(crate) fn complete_tool(&mut self) {
        if !matches!(self.tool, ToolState::Idle) {
            self.tool = ToolState::Idle;
            self.dyn_lock.clear();
            self.pending_tool_text = None;
            self.guide_mode = None;
            self.bump_tool_generation();
        }
    }

    /// Supply the block name of a typed `INSERT <name>` / `BLOCK <name>` line.
    ///
    /// The capture applies it as its terminal text once the point complement is
    /// complete (see [`Self::capture_point_with_snap`]); a non-empty trimmed name
    /// is required, and the create command re-validates it. Presentation/state
    /// only: no database write happens here.
    pub fn set_pending_tool_text(&mut self, text: Option<String>) {
        self.pending_tool_text = text
            .map(|text| text.trim().to_string())
            .filter(|text| !text.is_empty());
    }
}
