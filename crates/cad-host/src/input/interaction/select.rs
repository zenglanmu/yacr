//! Pick, hit-testing and selection helpers for interaction dispatch.

use super::*;

impl HostCore {
    /// The precise hit under one logical canvas point, through the one pick path.
    ///
    /// Shared by the ordinary click selection, a pending plugin prompt's
    /// entity/selection reads, the hover probe and CHAMFEREDGE's seed — so a
    /// click, a hover and a chamfer seed can never disagree about what is under
    /// the cursor or use a second tolerance. The hit carries both the identity
    /// (`source`) and the model-space point the ray resolved (`point`).
    pub(crate) fn pick_hit_at(
        &self,
        point: [f64; 2],
    ) -> CadResult<Option<cad_app::picking::PickHit>> {
        self.metrics()?;
        let c = self.controller.borrow();
        let viewport = c
            .application
            .workspace
            .viewports
            .get(&c.viewport_id)
            .ok_or(CadError::Cancelled)?;
        let drawing = c.drawing().ok_or(CadError::Cancelled)?;
        // The same configured pickbox the hover path and the cursor overlay use,
        // so a click and the box drawn around it can never disagree.
        let policy = self.tolerance_policy();
        let report = cad_app::picking::pick_at_screen_with_visibility_and_vendor(
            &drawing,
            c.document_id,
            &viewport.camera,
            point,
            viewport.logical_size,
            &policy,
            cad_app::BackFacePolicy::Cull,
            &c.session.layer_overrides,
            // HIDEOBJECTS/ISOLATEOBJECTS refs are not clickable.
            &c.session.hidden_entities,
            // Vendor-backed opaque entities are part of the clickable catalogue
            // (ADR-0028 D2); `None` is the exact pre-plugin behaviour.
            c.application.vendor_representations.as_deref(),
        )?;
        Ok(report.hit)
    }

    /// The source ref under one logical canvas point, through the one pick path.
    pub(super) fn pick_ref_at(
        &self,
        point: [f64; 2],
    ) -> CadResult<Option<cad_domain::SelectionRef>> {
        Ok(self.pick_hit_at(point)?.map(|hit| hit.source))
    }

    /// SketchUp's PressPull double-click repeat: apply the last successful
    /// distance to the currently selected face/body at the click position.
    ///
    /// The first click of the double-click already ran the ordinary selection,
    /// so this only needs the last distance and a seed point. A missing
    /// selection or no previous PressPull is a named no-op (a status sentence),
    /// never a fabricated command.
    pub(super) fn repeat_press_pull(&self, point: PointInput) -> CadResult<()> {
        let (last, body) = {
            let c = self.controller.borrow();
            let refs = c.session.selection.refs();
            let last = c.session.last_press_pull_distance;
            let body = (refs.len() == 1).then(|| refs[0].clone());
            (last, body)
        };
        let (Some(distance), Some(body)) = (last, body) else {
            let sentence = if last.is_none() {
                "presspull.repeat_no_distance: there is no previous PressPull distance to repeat"
            } else {
                "presspull.repeat_no_selection: select one face or body before repeating PressPull"
            };
            let _ = self.set_external_status(sentence);
            return Ok(());
        };
        let seed = self.world_point(point)?;
        {
            let mut c = self.controller.borrow_mut();
            c.session.set_tool_parameter(
                cad_app::ToolParameter::PressPullDistance,
                cad_app::ToolValue::Number(distance),
            )?;
        }
        self.immediate_command(
            CommandId::Extended(cad_app::ExtendedCommandId::PressPull),
            CommandPayload::PressPullFace {
                body,
                seed,
                copy: false,
            },
        )
    }

    /// Capture a solid face edit's one step: the pixel pick hit point on the
    /// selected body.
    ///
    /// The click is resolved through [`Self::pick_hit_at`] (the one pick funnel,
    /// its pickbox aperture and its visibility rules) and the captured point is
    /// `PickHit.point`, never a work-plane projection. The hit must name the
    /// **currently selected** body — document, entity and instance path compared,
    /// sub-element ignored, because a body click legitimately resolves a face —
    /// and the normalised body ref is stored with the point. A miss or a hit on
    /// another object is a named refusal that leaves the capture armed.
    pub(super) fn capture_solid_face_pick(
        &self,
        point: PointInput,
        kind: cad_app::DrawToolKind,
    ) -> CadResult<()> {
        let pick = solid_face_tool(kind)?;
        // Ctrl on the press marks a PressPull copy. Read the one-shot flag here
        // (it survives `pointer_up`) and clear it so it cannot leak.
        let copy = kind == cad_app::DrawToolKind::PressPull && self.navigation.press_control.get();
        self.navigation.press_control.set(false);
        self.controller
            .borrow_mut()
            .session
            .set_press_pull_copy(copy);
        let logical = self.select_logical(point)?;
        let hit = self.pick_hit_at(logical)?.ok_or_else(|| {
            CadError::InvalidInput(format!(
                "{}.pick_missed: no object is under the cursor; pick a face on the selected body",
                pick.code
            ))
        })?;
        // A mesh face capture is kernel-free and has no exact-body target; its
        // identity is the selected row + face sub-element. The exact path still
        // resolves the body through the command's own target resolver.
        let mesh_target = {
            let c = self.controller.borrow();
            let refs = c.session.selection.refs();
            (kind == cad_app::DrawToolKind::PressPull
                && refs.len() == 1
                && refs[0].sub_element.is_some()
                && refs[0].instance.0.is_empty()
                && c.application
                    .workspace
                    .documents
                    .get(&c.document_id)
                    .and_then(|document| document.drawing.entity(refs[0].entity))
                    .is_some_and(mesh_face_edit_target))
            .then(|| refs[0].clone())
        };
        let (target_document, target_entity, target_instance, selected) = if let Some(selected) =
            mesh_target
        {
            (
                selected.document,
                selected.entity,
                selected.instance.clone(),
                selected,
            )
        } else {
            let c = self.controller.borrow();
            let target = (pick.target)(&c.application, c.document_id, c.session.selection.refs())?;
            (
                target.body.document,
                target.body.entity,
                target.body.instance.clone(),
                target.body,
            )
        };
        if hit.source.document != target_document
            || hit.source.entity != target_entity
            || hit.source.instance != target_instance
        {
            return Err(CadError::InvalidInput(format!(
                "{}.pick_not_selected_body: the pick hit entity {} but the selected body is \
                 entity {}; select the body you want to edit",
                pick.code, hit.source.entity.0, target_entity.0
            )));
        }
        self.controller
            .borrow_mut()
            .session
            .capture_draw_pick(hit.point, selected)
    }

    /// One `SelectAt`/`CapturePoint` input as logical canvas coordinates.
    pub(super) fn select_logical(&self, point: PointInput) -> CadResult<[f64; 2]> {
        self.metrics()?;
        match point {
            PointInput::CanvasLocal {
                logical_position,
                metrics_revision,
            } => {
                if metrics_revision != self.metrics_revision.get() {
                    return Err(CadError::InvalidInput(
                        "stale canvas metrics revision".into(),
                    ));
                }
                Ok(logical_position)
            }
            PointInput::World(point) => {
                let c = self.controller.borrow();
                let vp = c
                    .application
                    .workspace
                    .viewports
                    .get(&c.viewport_id)
                    .ok_or(CadError::Cancelled)?;
                vp.camera
                    .world_to_screen(point, vp.logical_size)
                    .ok_or_else(|| CadError::InvalidInput("world point cannot be projected".into()))
            }
        }
    }

    pub(super) fn select_at_mode(&self, point: [f64; 2], mode: SelectionMode) -> CadResult<()> {
        // A click that lands on a grip was already answered by the grip drag: the
        // session emits `[Pointer Up, SelectAt]` for a click, so a release that
        // committed a grip drag swallows the fabricated selection here. One shot:
        // the latch is consumed, and a press resets it (see `pointer_down`), so a
        // drag that produced no click never swallows a later one.
        if self.navigation.suppress_click.replace(false) {
            return Ok(());
        }
        // A `ZOOM WINDOW` capture is waiting for two corners: a bare click is
        // not one, so it must not select either. The arm is deliberately kept —
        // the next drag supplies the rectangle.
        if self.zoom_window_armed() {
            return Ok(());
        }
        self.metrics()?;
        let selection_waiting = self.controller.borrow().session.selection_waiting();
        if !selection_waiting
            && !matches!(
                &self.controller.borrow().session.tool,
                ToolState::Idle | ToolState::Selecting
            )
        {
            return Ok(());
        }
        // The full hit (identity **and** the model-space point the ray resolved)
        // is what a table-cell address needs: the identity alone names the whole
        // table. Both are read from this one pick funnel.
        let hit = self.pick_hit_at(point)?;
        let mut refs = {
            let c = self.controller.borrow();
            c.session.selection.refs().to_vec()
        };
        match mode {
            SelectionMode::Replace => {
                refs = hit.iter().map(|hit| hit.source.clone()).collect();
            }
            SelectionMode::Add => {
                if let Some(hit) = &hit {
                    if !refs.contains(&hit.source) {
                        refs.push(hit.source.clone());
                    }
                }
            }
            SelectionMode::Toggle => {
                if let Some(hit) = &hit {
                    if let Some(index) = refs.iter().position(|existing| existing == &hit.source) {
                        refs.remove(index);
                    } else {
                        refs.push(hit.source.clone());
                    }
                }
            }
            SelectionMode::Remove => {
                if let Some(hit) = &hit {
                    refs.retain(|existing| existing != &hit.source);
                }
            }
        }
        self.immediate_command(CommandId::Select, CommandPayload::Selection(refs))?;
        // The select command replaced the selection (and dropped any previous
        // cell), so the current cell is stamped afterwards from this click.
        self.stamp_table_cell(hit.as_ref());
        Ok(())
    }

    /// Stamp the session's current table cell from one click, or clear it.
    ///
    /// The cell is only installed when the click really left **exactly that one
    /// object** selected (so a `Shift`-click that adds a second object, and a
    /// `Shift`-click that removes the table, both leave no current cell). A miss,
    /// a non-table hit, a block member and a point outside the table's own grid
    /// all clear it: an address this build cannot name is never clamped to a
    /// neighbour, and [`cad_app::table_cell::table_cell_at`] owns that rule.
    fn stamp_table_cell(&self, hit: Option<&cad_app::picking::PickHit>) {
        let resolved = {
            let c = self.controller.borrow();
            match hit {
                Some(hit) if c.session.selection.refs() == std::slice::from_ref(&hit.source) => {
                    c.drawing().map(|drawing| {
                        cad_app::table_cell::table_cell_at(
                            drawing.as_ref(),
                            c.document_id,
                            &hit.source,
                            hit.point,
                        )
                    })
                }
                _ => None,
            }
        };
        let cell = match resolved {
            Some(Ok(cell)) => Some(cell),
            _ => None,
        };
        self.controller.borrow_mut().session.set_table_cell(cell);
    }

    /// Close an open STRETCH polygon ring when the click lands on its first vertex.
    ///
    /// Returns whether the click **was** the close. AutoCAD's rule is to click the
    /// first point again; the aperture is [`TolerancePolicy::pickbox_logical_pixels`]
    /// — the same pick box every other pick, hover and grip use — so "on the
    /// vertex" means the same thing everywhere. Nothing is closed while the ring
    /// has fewer than [`cad_app::STRETCH_MIN_WINDOW_VERTICES`] vertices (a click
    /// near the first point of a one-vertex ring is just another vertex), and a
    /// refused close (a zero-area ring) propagates its named error with the ring
    /// untouched.
    pub(super) fn close_stretch_ring_at(&self, point: Point3) -> CadResult<bool> {
        let (first, vertices) = {
            let c = self.controller.borrow();
            (
                c.session.draw_window_first_vertex(),
                c.session.draw_window_ring_len(),
            )
        };
        let (Some(first), true) = (first, vertices >= cad_app::STRETCH_MIN_WINDOW_VERTICES) else {
            return Ok(false);
        };
        let (first_logical, click_logical) = {
            let c = self.controller.borrow();
            let Some(viewport) = c.application.workspace.viewports.get(&c.viewport_id) else {
                // No active viewport: nothing to project through, so this click is
                // not a close (the ordinary capture path reports the real refusal).
                return Ok(false);
            };
            let size = viewport.logical_size;
            let first = viewport.camera.world_to_screen(first, size);
            let click = viewport.camera.world_to_screen(point, size);
            match (first, click) {
                // A view without a plan mapping cannot answer "the same vertex" and
                // must not close a ring on a guess.
                (Some(first), Some(click)) => (first, click),
                _ => return Ok(false),
            }
        };
        let aperture = self.tolerance_policy().pickbox_logical_pixels;
        let dx = click_logical[0] - first_logical[0];
        let dy = click_logical[1] - first_logical[1];
        if !(dx * dx + dy * dy).sqrt().is_finite() || (dx * dx + dy * dy).sqrt() > aperture {
            return Ok(false);
        }
        self.controller
            .borrow_mut()
            .session
            .close_draw_window_ring()?;
        Ok(true)
    }
}
