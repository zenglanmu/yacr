pub use self::window::{
    validate_window_ring, StretchWindowMode, StretchWindowStep, STRETCH_MIN_WINDOW_VERTICES,
};

/// Drawing/editing capture state machine.
#[derive(Debug, Clone)]
pub struct DrawTool {
    kind: DrawToolKind,
    points: Vec<Point3>,
    /// Entity refs resolved at capture time, one per captured step for the
    /// entity-picking kinds (TRIM/EXTEND); empty otherwise.
    picks: Vec<SelectionRef>,
    cursor: Option<Point3>,
    /// Entity under the current cursor for the pending pick step, or `None`.
    candidate: Option<SelectionRef>,
    selection_count: usize,
    /// The text submitted for a text tool (ADR 0019 decision A), or `None` while
    /// the tool still awaits it. Text is **terminal**: submitting it completes
    /// the command immediately, so this is only ever `Some` between the
    /// submission and the command's completion.
    text: Option<String>,
    /// The current string of the `TEXTEDIT` target, filled by the host when the
    /// entity pick resolves (ADR 0020 amendment A). `None` for every other kind
    /// and before the pick. It is only a projection for the UI: the command
    /// re-reads the entity and never trusts this value.
    text_prefill: Option<String>,
    /// A live point-target override for a kind whose interactive shape depends on
    /// a session tool parameter (ALIGN's pair count, BREAK's `F` override,
    /// LENGTHEN's `DY` mode), or `None` for the kind's static arity.
    point_target: Option<usize>,
    /// Whether this capture additionally requires a terminal text step (DIVIDE's
    /// block option). This widens [`DrawToolKind::requires_text`] for one
    /// parameter-selected shape; `false` keeps the kind's own rule.
    text_required: bool,
    /// How a STRETCH capture collects its crossing window
    /// ([`StretchWindowMode`]); [`StretchWindowMode::Rect`] for every other kind.
    window_mode: StretchWindowMode,
    /// The free-form crossing-window ring of a polygon/lasso STRETCH capture, in
    /// capture order. Empty in the rectangle mode and for every other kind; the
    /// two **displacement** points live in `points`, so the ring never shares a
    /// slot with the base/displacement run.
    window_ring: Vec<Point3>,
    /// Whether [`Self::window_ring`] has been closed (by `CONFIRM`, by a click on
    /// its first vertex, or by the lasso release). `false` while the vertices are
    /// still being collected; only meaningful when the mode
    /// [`StretchWindowMode::is_ring`].
    ring_closed: bool,
    /// Whether a LINE capture was closed back to its first point (`C`/`Close` at
    /// the next-point prompt). Only meaningful for [`DrawToolKind::Line`]; the
    /// commit appends the first point once and creates the closing segment.
    line_closed: bool,
    /// Creation-time boundary options of a `HatchPick` capture (empty/default
    /// for every other kind). Filled only by
    /// [`Self::apply_hatch_pick_option`] from the session's real selection; the
    /// confirmed [`DrawIntent::HatchPoints`] carries them to the command
    /// payload. A dropped capture drops them with the tool.
    hatch_options: HatchPickOptions,
    /// Whether a point-capturing, selection-requiring kind (`MOVE`, `COPY`,
    /// `ROTATE`, `SCALE`, `MIRROR`, `OFFSET`, `ARRAYPOLAR`, `ALIGN`,
    /// `LENGTHEN`, `BLOCK`, `COPYBASE`, `CUTBASE`) is still collecting the
    /// "Select objects" set the command consumes.
    ///
    /// AutoCAD's edit commands start with a **selection phase** when nothing is
    /// preselected: clicks add objects until Enter, and only then does the base
    /// point prompt begin. The capture is started with an empty selection, so
    /// this flag records that the points that follow belong to the operation and
    /// not to the selection. A capture started with a non-empty selection never
    /// enters the phase (the selection is already its input).
    selection_phase: bool,
    /// The active `SLICE` cutting-plane option (`3points` by default for every
    /// kind). Chosen through [`Self::set_slice_plane`] before the first plane
    /// point; it fixes the capture arity (`3points` 3, `Zaxis` 2, the
    /// axis-aligned and `View` planes 1, `Object`/`Surface` one entity pick)
    /// and the intent the capture produces.
    slice_plane: SlicePlane,
}

impl DrawTool {
    /// Start a tool for `kind` with the current selection count.
    ///
    /// A selection-requiring kind is still created; [`Self::is_ready`] refuses
    /// to confirm until `selection_count > 0`, so the refusal is visible in the
    /// step text rather than hidden.
    pub fn new(kind: DrawToolKind, selection_count: usize) -> Self {
        Self {
            kind,
            points: Vec::new(),
            picks: Vec::new(),
            cursor: None,
            candidate: None,
            selection_count,
            text: None,
            text_prefill: None,
            point_target: None,
            text_required: false,
            window_mode: StretchWindowMode::Rect,
            window_ring: Vec::new(),
            ring_closed: false,
            line_closed: false,
            hatch_options: HatchPickOptions::default(),
            selection_phase: false,
            slice_plane: SlicePlane::ThreePoints,
        }
    }

    /// Override the capture's point target, or return to the static arity with `None`.
    ///
    /// The session sets this when a capture starts from the live tool
    /// parameters; the pure accessor [`Self::capture_arity`] then keeps every
    /// capture/readiness/intent check on one plan. Non-finite input is not
    /// possible (the target is a `usize`), and a target below the points already
    /// captured is the caller's responsibility — the session only applies one
    /// that still fits.
    pub fn set_point_target(&mut self, target: Option<usize>) {
        self.point_target = target;
    }

    /// The live point target, or `None` for the kind's static arity.
    pub fn point_target(&self) -> Option<usize> {
        self.point_target
    }

    /// The active `SLICE` cutting-plane option (`3points` for every other kind
    /// and for a default SLICE capture).
    pub fn slice_plane(&self) -> SlicePlane {
        self.slice_plane
    }

    /// Choose one `SLICE` cutting-plane option on a capture that has not taken
    /// a plane point or entity pick yet.
    ///
    /// Capture-state only: no document write, no transaction. The named
    /// refusals are `slice.option` (not a SLICE capture, or a point/pick
    /// already captured); every official option is accepted, including
    /// `Object`/`Surface`, which switch the pending step to one entity pick.
    pub fn set_slice_plane(&mut self, plane: SlicePlane) -> CadResult<()> {
        if self.kind != DrawToolKind::Slice {
            return Err(CadError::InvalidInput(format!(
                "slice.option: cutting-plane options belong to the SLICE capture; '{}' is active",
                self.kind.key()
            )));
        }
        if !self.points.is_empty() || !self.picks.is_empty() {
            return Err(CadError::InvalidInput(
                "slice.option: choose the cutting-plane option before the first plane point or \
                 pick; press Esc and restart SLICE to change it"
                    .into(),
            ));
        }
        self.slice_plane = plane;
        Ok(())
    }

    /// Require (or stop requiring) a terminal text step in addition to the
    /// kind's own rule (DIVIDE's block option).
    pub fn set_text_required(&mut self, required: bool) {
        self.text_required = required;
    }

    /// Whether the capture's last step is typed text, including the
    /// parameter-selected DIVIDE block name.
    fn text_required_now(&self) -> bool {
        self.kind.requires_text() || self.text_required
    }

    pub fn kind(&self) -> DrawToolKind {
        self.kind
    }

    pub fn points(&self) -> &[Point3] {
        &self.points
    }

    /// The entity refs resolved at capture time (empty for free-point kinds).
    pub fn picks(&self) -> &[SelectionRef] {
        &self.picks
    }

    pub fn cursor(&self) -> Option<Point3> {
        self.cursor
    }

    /// The entity under the current cursor for the pending pick step, if any.
    pub fn candidate(&self) -> Option<&SelectionRef> {
        self.candidate.as_ref()
    }

    pub fn selection_count(&self) -> usize {
        self.selection_count
    }

    /// Record the current selection count (MOVE needs a non-empty selection).
    pub fn set_selection_count(&mut self, count: usize) {
        self.selection_count = count;
    }

    /// Move the preview cursor without capturing a point.
    pub fn set_cursor(&mut self, cursor: Option<Point3>) {
        self.cursor = cursor;
    }

    /// Record the entity under the cursor for the pending pick step.
    ///
    /// Presentation feedback only: it never advances the capture and is cleared
    /// when the next step's pick is captured. Passing `None` is the honest "no
    /// entity under the cursor" state, never a fabricated ref.
    pub fn set_candidate(&mut self, candidate: Option<SelectionRef>) {
        self.candidate = candidate;
    }

    /// How many more points the capture still requires, honestly per arity.
    ///
    /// `Some(k)`: exactly `k` more points are needed before the tool is
    /// confirmable (identical to the old fixed-arity complement for every fixed
    /// kind, and the **live** complement for DIMANGULAR, whose three-point form
    /// needs one more than its two-line form). `None`: the minimum is met on an
    /// **open-ended** tool — more points are still accepted and the capture is
    /// finished with Enter, so there is no fixed count to report (never a
    /// fabricated `0`).
    ///
    /// An open crossing-window ring is the same shape: the vertex run has no fixed
    /// complement, so it reports `None` until the ring is closed.
    pub fn remaining(&self) -> Option<usize> {
        if self.window_open() {
            return None;
        }
        let plan = self.capture_plan();
        if self.points.len() < plan.points {
            Some(plan.points - self.points.len())
        } else if plan.open_ended {
            None
        } else {
            Some(0)
        }
    }

    /// Enter the "Select objects" phase for a point-capturing kind whose
    /// command consumes a selection, when the capture started with **nothing**
    /// selected.
    ///
    /// Only the kinds that capture points and take no entity pick
    /// ([`DrawToolKind::picked_step_count`] is zero) have this phase: `MOVE`,
    /// `COPY`, `ROTATE`, `SCALE`, `MIRROR`, `OFFSET`, `ARRAYPOLAR`, `ALIGN`,
    /// `LENGTHEN`, `BLOCK`, `COPYBASE` and `CUTBASE`. A kind whose first step is
    /// an entity pick (`TRIM`, `CHAMFEREDGE`, …) keeps the pick routing, and a
    /// capture started with a non-empty selection already has its input, so it
    /// goes straight to its first point. Zero-point kinds (`HATCH`, `DIVIDE`,
    /// `SCALETEXT`, `EXTRUDE`, …) never enter this flag: their selection *is* the
    /// whole input, so [`Self::awaits_selection`] already holds until Enter.
    pub fn start_selection_phase(&mut self, selection_count: usize) {
        self.selection_phase = self.kind.requires_selection()
            && self.kind.picked_step_count() == 0
            && self.capture_plan().points > 0
            && selection_count == 0
            && self.points.is_empty();
    }

    /// Leave the "Select objects" phase after Enter, so the next click becomes
    /// the command's first point.
    ///
    /// Refuses (returns `false`) while the selection is still empty: there is
    /// nothing the command could act on, so Enter keeps the phase waiting and the
    /// ordinary confirm path reports that refusal. Zero-point kinds never have
    /// the phase, so they return `false` here and confirm normally.
    pub fn finish_selection_phase(&mut self) -> bool {
        if self.selection_phase && self.selection_count > 0 {
            self.selection_phase = false;
            true
        } else {
            false
        }
    }

    /// Whether this capture is still waiting for the **pre-selection** its
    /// command needs and takes no point or entity pick of its own.
    ///
    /// True for every zero-point pre-selection shape (`HATCH`, `DIVIDE`,
    /// `SCALETEXT`, `EXTRUDE`, …) while it holds no points, and for a
    /// point-capturing kind that entered the "Select objects" phase
    /// ([`Self::start_selection_phase`]) and has not been finished with Enter.
    /// In this phase a click is a **selection**, not a capture point, which is
    /// what lets the user pick the objects after starting the command instead of
    /// only before it.
    pub fn awaits_selection(&self) -> bool {
        self.kind.requires_selection()
            && self.kind.picked_step_count() == 0
            && self.points.is_empty()
            && (self.selection_phase || self.capture_plan().points == 0)
    }

    /// Whether the captured parameters define the operation.
    ///
    /// The entity-picking kinds additionally require a resolved ref for **every**
    /// entity-pick step, so a radial capture with its pick missed is never
    /// confirmable even once the location point is captured. DIMANGULAR's live plan
    /// supplies whichever complement its selected form needs (3 points / 2 refs for
    /// two lines, 4 points / 0 refs for three points). A STRETCH capture in a ring
    /// mode is never confirmable while its ring is still open: the window is not
    /// defined yet.
    pub fn is_ready(&self) -> bool {
        if self.window_open() {
            return false;
        }
        let plan = self.capture_plan();
        self.points.len() >= plan.points
            && (!self.kind.requires_selection() || self.selection_count > 0)
            && self.picks.len() >= plan.picks
    }

    /// Close an active LINE chain back to its first point.
    ///
    /// This only records the request; the commit ([`Self::intent`]) appends the
    /// first point once. A kind other than LINE, or a LINE with fewer than two
    /// captured points, is refused by name: there is no segment to close.
    pub fn request_line_close(&mut self) -> CadResult<()> {
        if self.kind != DrawToolKind::Line {
            return Err(CadError::InvalidInput(
                "draw.close: only a LINE capture can be closed".into(),
            ));
        }
        if self.points.len() < 2 {
            return Err(CadError::InvalidInput(
                "draw.close: a LINE needs at least two points before Close".into(),
            ));
        }
        self.line_closed = true;
        Ok(())
    }

    /// Undo the most recent capture step of an undoable kind.
    ///
    /// This is the capture-state drop behind the option the active prompt
    /// offers, never a database edit:
    ///
    /// * **LINE** — the most recent segment. Its endpoint is removed and the
    ///   chain stays live; the first point is never removed, so after two points
    ///   Undo returns the capture to one point.
    /// * **HATCHPICK** (HATCH's *Pick points* form) — the most recent internal
    ///   point, matching the official `-HATCH` prompt
    ///   `Pick internal point or [Select objects/Undo/settings]`. Every point may
    ///   be removed, including the last one: the capture then honestly reports
    ///   its one-point minimum again and Enter refuses, exactly like a fresh
    ///   capture. The remaining seeds are what [`DrawIntent::HatchPoints`] will
    ///   carry.
    /// * **CHAMFEREDGE/FILLETEDGE** — the most recent edge pick (its seed point
    ///   and the body ref captured with it). Every edge may be removed, including
    ///   the last one; the capture then honestly reports its one-edge minimum
    ///   again and Enter refuses, exactly like a fresh capture. Nothing is
    ///   written: the remaining seeds are what the next Enter applies.
    /// * **MLEADER** — the most recent leader point, keeping the first (arrow)
    ///   point exactly like LINE keeps its first point. The remaining points are
    ///   re-read on the next commit (the last one becomes the landing point), so
    ///   dropping a mistaken bend never leaves a stale landing. Once the terminal
    ///   text has been submitted no point undo is offered (the capture is
    ///   complete and the next step is Confirm).
    ///
    /// Every other kind refuses by name: it has no per-step undo, and Esc drops
    /// the whole capture without writing anything.
    pub fn undo_last_point(&mut self) -> CadResult<()> {
        match self.kind {
            DrawToolKind::Line => {
                if self.points.len() <= 1 {
                    return Err(CadError::InvalidInput(
                        "draw.undo: there is no line segment to undo".into(),
                    ));
                }
                self.points.pop();
                self.line_closed = false;
                Ok(())
            }
            DrawToolKind::HatchPick => {
                if self.points.pop().is_none() {
                    return Err(CadError::InvalidInput(
                        "draw.undo: there is no internal point to remove".into(),
                    ));
                }
                Ok(())
            }
            DrawToolKind::ChamferEdge | DrawToolKind::FilletEdge => {
                if self.points.pop().is_none() {
                    return Err(CadError::InvalidInput(format!(
                        "draw.undo: there is no {} edge pick to remove",
                        self.kind.key()
                    )));
                }
                // The point and its resolved body ref were stored together, so
                // they are dropped together.
                self.picks.pop();
                Ok(())
            }
            DrawToolKind::MLeader => {
                if self.text.is_some() {
                    return Err(CadError::InvalidInput(
                        "draw.undo: the MLEADER capture already has its text; press Enter to \
                         confirm or Esc to cancel"
                            .into(),
                    ));
                }
                if self.points.len() <= 1 {
                    return Err(CadError::InvalidInput(
                        "draw.undo: there is no leader point beyond the arrow to undo".into(),
                    ));
                }
                self.points.pop();
                Ok(())
            }
            _ => Err(CadError::InvalidInput(
                "draw.undo: only a LINE chain, a HATCH pick-point capture, a solid edge \
                 capture or an MLEADER point run supports undo"
                    .into(),
            )),
        }
    }

    /// The creation-time boundary options of a live `HatchPick` capture, or
    /// `None` for every other kind.
    pub fn hatch_pick_options(&self) -> Option<&HatchPickOptions> {
        (self.kind == DrawToolKind::HatchPick).then_some(&self.hatch_options)
    }

    /// Apply one creation-time boundary option from `refs` (the session's
    /// **current selection**) to this `HatchPick` capture.
    ///
    /// Named refusals leave the capture untouched: `hatch.pick_not_active`
    /// when the active kind is not `HatchPick`, and `hatch.set_empty` /
    /// `hatch.remove_empty` / `hatch.add_empty` for an empty selection.
    /// `BoundarySet` replaces the set; Remove/Add append unique refs in
    /// selection order. Candidate/conflict validation stays in the command
    /// pipeline, so an invalid ref is judged against the real document and
    /// the seed's plane when the hatch is confirmed (never guessed here).
    pub fn apply_hatch_pick_option(
        &mut self,
        option: HatchPickOption,
        refs: Vec<SelectionRef>,
    ) -> CadResult<()> {
        if self.kind != DrawToolKind::HatchPick {
            return Err(CadError::InvalidInput(format!(
                "hatch.pick_not_active: '{}' is not a HATCH pick-points capture; boundary options apply only while picking internal points",
                self.kind.key()
            )));
        }
        if refs.is_empty() {
            let code = match option {
                HatchPickOption::BoundarySet => "hatch.set_empty",
                HatchPickOption::RemoveBoundaries => "hatch.remove_empty",
                HatchPickOption::AddBoundaries => "hatch.add_empty",
            };
            return Err(CadError::InvalidInput(format!(
                "{code}: the current selection is empty; select the boundary objects first and keep the selection while the HATCH capture runs"
            )));
        }
        match option {
            HatchPickOption::BoundarySet => {
                self.hatch_options.boundary_set = Some(unique_refs(refs));
            }
            HatchPickOption::RemoveBoundaries => {
                append_unique(&mut self.hatch_options.excluded, refs);
            }
            HatchPickOption::AddBoundaries => {
                append_unique(&mut self.hatch_options.additions, refs);
            }
        }
        Ok(())
    }

    /// Whether this LINE capture is closed (only meaningful for LINE).
    pub fn line_closed(&self) -> bool {
        self.line_closed
    }

    pub fn preview(&self) -> DrawPreview {
        DrawPreview {
            kind: self.kind,
            points: self.points.clone(),
            picks: self.picks.clone(),
            cursor: self.cursor,
            candidate: self.candidate.clone(),
            // The legacy numeric field is the minimum complement; the honest
            // open-ended projection lives in `DrawPreview::remaining_points`.
            remaining: self.remaining().unwrap_or(0),
            selection_count: self.selection_count,
            ready: self.is_ready(),
            // The live parameter-selected plan, or `None` for the static arity.
            // A non-default SLICE plane option is a capture-owned arity too
            // (`XY`/`YZ`/`ZX`/`View` 1, `Zaxis` 2, `Object`/`Surface` one
            // entity pick); the default `3points` keeps `None` so its preview
            // shape is unchanged.
            point_target: if self.kind == DrawToolKind::Slice && !self.slice_plane.is_default() {
                Some(if self.slice_plane.takes_pick() {
                    1
                } else {
                    self.slice_plane.point_count()
                })
            } else {
                self.point_target
            },
            // The pure tool never invents a sysvar: the session injects the
            // POLYGON side count when it builds the preview/tool snapshot.
            polygon_sides: None,
            // A STRETCH polygon/lasso capture reports its open ring so the UI
            // names the vertex step (and the host knows the window is not
            // defined yet).
            window_open: self.window_open(),
            awaiting_text: self.awaiting_text(),
            // Only a text tool can carry a prefill; every other kind reports
            // `None` even if a stale value were ever set.
            text_prefill: if self.text_required_now() {
                self.text_prefill.clone()
            } else {
                None
            },
            // The one routing fact the click plan reads: while this is true a
            // click is an additive selection, not a capture point.
            awaiting_selection: self.awaits_selection(),
        }
    }

    /// The exact commit this tool describes, or an explicit error when a
    /// parameter is still missing. Never fabricates a point or a default delta.
    /// The exact commit this tool describes, or an explicit error when a
    /// parameter is still missing. Never fabricates a point or a default delta.
    pub fn intent(&self) -> CadResult<DrawIntent> {
        self.validate_intent()?;
        if let Some(intent) = self.zero_point_intent() {
            return Ok(intent);
        }
        self.points_intent()
    }
}
/// Minimum XY extent for a gesture that defines a direction (rotate) or an axis
/// (mirror): a shorter span has no well-defined angle or line and is refused.
const MIN_DIRECTION_EXTENT: f64 = 1e-12;
/// Hard cap on an open-ended capture (PLINE), in points.
///
/// An interactive polyline is digitised a handful of vertices at a time; 1024 is
/// far beyond any hand-placed screen/plan run (and ≈32 KiB of `Point3`, a small
/// bounded footprint), while the bound stops a stuck pointer or a synthetic
/// click loop from growing the capture without limit. Reaching it is an explicit
/// refusal, never a silent drop of the extra click.
pub const MAX_OPEN_CAPTURE_POINTS: usize = 1024;
/// Hard cap on one submitted tool text, in **characters** (ADR 0019 decision
/// A.1: "长度上限 1024 字符（有限且声明）").
///
/// The unit is characters, not bytes, so the bound is language-independent: a
/// CJK string of 1024 characters is accepted at the same bound as an ASCII one.
/// Exceeding it is an explicit `tool.text_too_long` refusal, never a silent
/// truncation.
pub const MAX_TOOL_TEXT_CHARS: usize = 1024;
/// Euclidean distance between two points.
fn distance(a: Point3, b: Point3) -> f64 {
    (a.x - b.x).hypot(a.y - b.y).hypot(a.z - b.z)
}
/// Keep the first occurrence of each reference, preserving selection order.
fn unique_refs(refs: Vec<SelectionRef>) -> Vec<SelectionRef> {
    let mut unique = Vec::with_capacity(refs.len());
    append_unique(&mut unique, refs);
    unique
}
/// Append references not already present, preserving order.
fn append_unique(target: &mut Vec<SelectionRef>, refs: Vec<SelectionRef>) {
    for reference in refs {
        if !target.contains(&reference) {
            target.push(reference);
        }
    }
}
