#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// Apply `REDRAW` (one viewport) or `REDRAWALL` (every viewport of the
    /// document).
    pub(crate) fn redraw(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        all: bool,
    ) -> CadResult<CommandOutcome> {
        payload_free(command, if all { "REDRAWALL" } else { "REDRAW" })?;
        let mut refreshed = 0usize;
        if all {
            for viewport in self
                .workspace
                .viewports
                .values_mut()
                .filter(|viewport| viewport.document == command.document)
            {
                viewport.refresh_generation = viewport.refresh_generation.saturating_add(1);
                refreshed += 1;
            }
        } else {
            let viewport = self.viewport_mut(command)?;
            viewport.refresh_generation = viewport.refresh_generation.saturating_add(1);
            refreshed = 1;
        }
        // The session refresh stamp is what a host watches to re-read derived
        // status; the camera, the database and the view history are untouched.
        session.generation = session.generation.saturating_add(1);
        let (code, message) = if all {
            (
                "redraw.all",
                format!(
                    "REDRAWALL: refreshed the display of {refreshed} viewport(s); the camera, the \
                     drawing and the view history are unchanged"
                ),
            )
        } else {
            (
                "redraw",
                "REDRAW: refreshed the current viewport's display; the camera, the drawing and the \
                 view history are unchanged"
                    .to_string(),
            )
        };
        Ok(view_outcome(code, message))
    }

    /// Apply `REGEN` (one viewport) or `REGENALL` (every viewport of the
    /// document).
    pub(crate) fn regen(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        all: bool,
    ) -> CadResult<CommandOutcome> {
        payload_free(command, if all { "REGENALL" } else { "REGEN" })?;
        let mut regenerated = 0usize;
        if all {
            for viewport in self
                .workspace
                .viewports
                .values_mut()
                .filter(|viewport| viewport.document == command.document)
            {
                viewport.regen_generation = viewport.regen_generation.saturating_add(1);
                regenerated += 1;
            }
        } else {
            let viewport = self.viewport_mut(command)?;
            viewport.regen_generation = viewport.regen_generation.saturating_add(1);
            regenerated = 1;
        }
        session.regen_generation = session.regen_generation.saturating_add(1);
        let (code, message) = if all {
            (
                "regen.all",
                format!(
                    "REGENALL: advanced the regeneration stamp of {regenerated} viewport(s); the \
                     drawing was not written"
                ),
            )
        } else {
            (
                "regen",
                "REGEN: advanced the current viewport's regeneration stamp; the drawing was not \
                 written"
                    .to_string(),
            )
        };
        Ok(view_outcome(code, message))
    }

    /// `VIEW SAVE|RESTORE|LIST|DELETE`; `-VIEW` reaches this same arm.
    pub(crate) fn view_command(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::View(option) = &command.payload else {
            return Err(CadError::InvalidInput(
                "VIEW needs SAVE <name>, RESTORE <name>, LIST or DELETE <name>".into(),
            ));
        };
        // VIEW itself is Viewer-legal for RESTORE/LIST (session view state), but
        // SAVE/DELETE write `tables/views.json`. The whole selector cannot be
        // Work-only without losing the read forms, so the write options refuse
        // explicitly in Viewer instead of performing a hidden document write.
        if session.app_mode() == AppMode::Viewer
            && matches!(
                option,
                ViewCommand::Save(_) | ViewCommand::Delete(_) | ViewCommand::Window { .. }
            )
        {
            return Err(CadError::PermissionDenied);
        }
        match option {
            ViewCommand::Save(name) => {
                let name = checked_view_name(name)?;
                let viewport = self
                    .workspace
                    .viewports
                    .get(&command.viewport)
                    .ok_or_else(|| CadError::InvalidInput("unknown viewport".into()))?;
                let view = ViewSnapshot::capture(viewport);
                self.persist_named_view(
                    session,
                    command,
                    &name,
                    view,
                    "view.saved",
                    &format!("VIEW SAVE {name}"),
                )
            }
            ViewCommand::Window {
                name,
                first,
                second,
            } => {
                let name = checked_view_name(name)?;
                let view = self.window_view_snapshot(command, *first, *second)?;
                self.persist_named_view(
                    session,
                    command,
                    &name,
                    view,
                    "view.saved_window",
                    &format!("NEWVIEW WINDOW {name}"),
                )
            }
            ViewCommand::Restore(name) => self.restore_named_view(session, command, name),
            ViewCommand::List => {
                let drawing = self.drawing(command.document)?;
                let names: Vec<&str> = drawing
                    .named_views()
                    .views()
                    .map(|view| view.name.as_str())
                    .collect();
                let message = if names.is_empty() {
                    "VIEW LIST: no named views are saved in this drawing".to_string()
                } else {
                    format!(
                        "VIEW LIST: {} named view(s): {}",
                        names.len(),
                        names.join(", ")
                    )
                };
                Ok(view_outcome("view.list", message))
            }
            ViewCommand::Delete(name) => {
                let name = checked_view_name(name)?;
                let planned = self
                    .drawing(command.document)?
                    .plan_delete_named_view(&name)?;
                self.write_named_view(
                    command.document,
                    planned.patch,
                    &format!("VIEW DELETE {name}"),
                )?;
                let count = self.drawing(command.document)?.named_views().len();
                Ok(view_outcome(
                    "view.deleted",
                    format!(
                        "VIEW DELETE: removed named view `{name}` ({count} saved view(s) in the \
                         drawing)"
                    ),
                ))
            }
        }
    }

    /// Build the view a `NEWVIEW WINDOW` rectangle defines.
    ///
    /// The rectangle is two world-space corners on the current 2D plan. The
    /// existing `ZOOM WINDOW` mapping (`framing_rect` + `plan_camera`, margin
    /// [`WINDOW_MARGIN`]) is reused so there is no second framing rule; the
    /// current camera is **not** moved, because NEWVIEW defines a view.
    pub(crate) fn window_view_snapshot(
        &self,
        command: &Command,
        first: Point3,
        second: Point3,
    ) -> CadResult<ViewSnapshot> {
        for (label, point) in [("first", first), ("second", second)] {
            if !camera::is_finite_point(point) {
                return Err(CadError::InvalidInput(format!(
                    "newview.window.degenerate_rect: the {label} corner is not finite"
                )));
            }
        }
        let viewport = self
            .workspace
            .viewports
            .get(&command.viewport)
            .ok_or_else(|| CadError::InvalidInput("unknown viewport".into()))?;
        if viewport.view_mode.kind() != ProjectionKind::TwoD
            || !viewport.camera.projection.is_orthographic()
        {
            return Err(CadError::InvalidInput(
                "newview.window.requires_2d: a rectangular view window is only defined in the 2D \
                 plan view; switch back to 2D first"
                    .into(),
            ));
        }
        let min = Point3 {
            x: first.x.min(second.x),
            y: first.y.min(second.y),
            z: first.z,
        };
        let max = Point3 {
            x: first.x.max(second.x),
            y: first.y.max(second.y),
            z: first.z,
        };
        if max.x <= min.x || max.y <= min.y {
            return Err(CadError::InvalidInput(
                "newview.window.degenerate_rect: the view window must have an extent on both axes"
                    .into(),
            ));
        }
        let (centre, scale) = Self::framing_rect(min, max, viewport.logical_size, WINDOW_MARGIN);
        let framed = Self::plan_camera(centre, scale, viewport.camera.eye.z);
        Ok(ViewSnapshot {
            camera: framed,
            view_mode: ViewMode2d3d::TwoD { saved: framed },
            work_plane: viewport.work_plane,
        })
    }

    /// Plan and commit one named-view row, then report the result.
    pub(crate) fn persist_named_view(
        &mut self,
        session: &SessionState,
        command: &Command,
        name: &str,
        view: ViewSnapshot,
        code: &str,
        label: &str,
    ) -> CadResult<CommandOutcome> {
        let view_range = self
            .workspace
            .viewports
            .get(&command.viewport)
            .and_then(|viewport| viewport.view_range);
        // A named view carries this document's top-level session-hidden set, so
        // switching 3D views restores each view's component visibility. An empty
        // capture is a real "nothing hidden" and clears on restore.
        let hidden = crate::app_scene::capture_scene_hidden(session, command.document);
        let named = crate::view_persist::named_view_from_snapshot(
            name.to_string(),
            &view,
            session.active_space.clone(),
            view_range,
            Some(hidden),
        );
        let planning = self
            .workspace
            .documents
            .get(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .plan_save_named_view(named)?;
        let Some(planned) = planning else {
            return Ok(view_outcome(
                "view.unchanged",
                format!("`{name}` already stores this exact view; nothing was written"),
            ));
        };
        let replaced = planned.replaced;
        self.write_named_view(command.document, planned.patch, label)?;
        let count = self.drawing(command.document)?.named_views().len();
        Ok(view_outcome(
            code,
            format!(
                "{} named view `{name}` ({count} saved view(s) in the drawing)",
                if replaced { "replaced" } else { "created" },
            ),
        ))
    }

    /// Commit one named-view table patch and record it as one undo step.
    ///
    /// The table write is one revision tied to the same transaction as the
    /// history record. If the record is refused (a pending undo step), the table
    /// write is reverted so a failed command never leaves a half-applied edit.
    pub(crate) fn write_named_view(
        &mut self,
        document: DocumentId,
        patch: cad_db::ViewPatch,
        label: &str,
    ) -> CadResult<()> {
        let transaction = crate::app_drawing::next_transaction_id();
        let changes = {
            let document = self
                .workspace
                .documents
                .get_mut(&document)
                .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
            Arc::make_mut(&mut document.drawing).apply_named_view_patches(
                std::slice::from_ref(&patch),
                transaction,
                label,
            )?
        };
        debug_assert!(changes.scope.tables.contains(&cad_db::TableKind::Views));
        let record =
            cad_history::DrawingUndoRecord::entity_only(transaction, label.to_string(), Vec::new());
        if let Err(error) = self
            .history
            .entry(document)
            .or_default()
            .record_drawing_with_views(record, vec![patch.clone()])
        {
            // Put the row back: the write above already succeeded, and a refused
            // history record must not leave a table edit the user cannot undo.
            let inverse = cad_db::ViewPatch {
                name: patch.name,
                before: patch.after,
                after: patch.before,
            };
            let document = self
                .workspace
                .documents
                .get_mut(&document)
                .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
            Arc::make_mut(&mut document.drawing).apply_named_view_patches(
                std::slice::from_ref(&inverse),
                crate::app_drawing::next_transaction_id(),
                "VIEW rollback",
            )?;
            return Err(error);
        }
        Ok(())
    }

    /// `VIEWGO <name>`: the same restore path as `VIEW RESTORE`.
    pub(crate) fn view_go(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::ViewGo(name) = &command.payload else {
            return Err(CadError::InvalidInput(
                "VIEWGO needs one saved view name".into(),
            ));
        };
        let name = checked_view_name(name)?;
        self.restore_named_view(session, command, &name)
    }

    /// `VIEWBACK`: pop the per-viewport `ZOOM PREVIOUS` stack.
    pub(crate) fn view_back(
        &mut self,
        _session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        payload_free(command, "VIEWBACK")?;
        let viewport = self.viewport_mut(command)?;
        let current = ViewSnapshot::capture(viewport);
        let Some(snapshot) = viewport.zoom_history.pop() else {
            return Ok(view_outcome(
                "view.back.empty",
                "VIEWBACK: there is no previous view in this viewport; nothing changed".to_string(),
            ));
        };
        viewport.zoom_history.push_forward(current);
        snapshot.restore(viewport);
        Ok(view_outcome(
            "view.back",
            "VIEWBACK: restored the previous view (session view state only)".to_string(),
        ))
    }

    /// `VIEWFORWARD`: pop the bounded forward stack.
    pub(crate) fn view_forward(
        &mut self,
        _session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        payload_free(command, "VIEWFORWARD")?;
        let viewport = self.viewport_mut(command)?;
        let current = ViewSnapshot::capture(viewport);
        let Some(snapshot) = viewport.zoom_history.pop_forward() else {
            return Ok(view_outcome(
                "view.forward.empty",
                "VIEWFORWARD: there is no forward view in this viewport; nothing changed"
                    .to_string(),
            ));
        };
        viewport.zoom_history.push_back_preserving_forward(current);
        snapshot.restore(viewport);
        Ok(view_outcome(
            "view.forward",
            "VIEWFORWARD: restored the forward view (session view state only)".to_string(),
        ))
    }
}
