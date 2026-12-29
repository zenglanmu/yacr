impl HostCore {

    /// Commit the hot session's **`Mirror`** mode as one transaction.
    ///
    /// The axis is the session base (first point) → drag target (second point).
    /// `MirrorOptions` follows the grip contract: with `Copy` off the source is
    /// **replaced** (`erase_source = true`); with `Copy` on the source is kept
    /// (`erase_source = false`). `mirrortext` reads the session's stored
    /// `MIRRTEXT` (the same value the typed `MIRROR TEXT` writes, default `0`).
    /// `MirrorEntities` runs the existing `mirror_geometry_with_options`
    /// preflight before its transaction, so an unmirrorable selection is refused
    /// by name with nothing written. On success the new entity ids are written
    /// back into the selection, so a replaced source never leaves dead refs.
    fn commit_grip_session_mirror(
        &self,
        base: Point3,
        target: Point3,
        copy: bool,
    ) -> CadResult<()> {
        if !is_point_finite(base) || !is_point_finite(target) {
            return Err(CadError::InvalidInput(format!(
                "{REASON_NON_FINITE_TARGET}: the Mirror grip drag needs a finite axis"
            )));
        }
        if mirror_axis_is_degenerate(base, target) {
            return Ok(());
        }
        let refs = self.grip_selection_refs("mirror")?;
        let (mirrortext, document, viewport) = {
            let c = self.controller.borrow();
            (
                c.session.modify_options.mirrortext(),
                c.document_id,
                c.viewport_id,
            )
        };
        let options = cad_app::MirrorOptions {
            refs,
            axis_start: base,
            axis_end: target,
            mirrortext,
            erase_source: !copy,
        };
        let command = Command {
            schema_version: 1,
            id: CommandId::MirrorEntities,
            document,
            viewport,
            payload: CommandPayload::MirrorOptions(Box::new(options)),
        };
        let outcome = self.execute_with_outcome(command)?;
        let created = outcome
            .map(|outcome| outcome.objects.clone())
            .unwrap_or_default();
        if created.is_empty() {
            return Err(CadError::Invariant(
                "grip mirror committed without reporting the mirrored entities".into(),
            ));
        }
        let refs = created
            .iter()
            .map(|object| cad_app::selection::model_ref(document, EntityId(object.0)))
            .collect();
        // Write the new entity ids back through the ordinary selection command
        // (read-only, no transaction/undo entry) so the render/status path sees
        // the replacement exactly like a click-select.
        self.immediate_command(CommandId::Select, CommandPayload::Selection(refs))
    }

    /// Commit the released drag in the hot session's active mode.
    ///
    /// `stretch` is the drag the existing single-handle commit builds; this is
    /// the one place the mode decides what that drag *means*:
    ///
    /// * `Stretch` (or no session at all — a drag that began before any click
    ///   stays exactly the documented single-handle drag) → the existing
    ///   `GripStretch`; with more than one hot handle the same command moves
    ///   every hot handle by the drag displacement
    ///   ([`Self::commit_multi_stretch`]);
    /// * `Move` → [`Self::commit_grip_session_move`] by `to - base`;
    /// * `Rotate`/`Scale`/`Mirror` → their own single-transaction commits over
    ///   the whole selection (see the three helpers above), single-hot only: a
    ///   multi-hot drag refuses by name (`grip.multi_mode_pending`).
    ///
    /// Every hot handle is re-validated first: a handle that moved under the
    /// session is `grip.stale_handle`, never a commit against a stale base point.
    pub(super) fn commit_grip_drag_in_mode(&self, drag: GripDrag) -> CadResult<()> {
        let session = self.navigation.grip_session.borrow().clone();
        let Some(session) = session else {
            return self.commit_stretch(drag);
        };
        // A drag of a handle that is not the hot one is its own single-handle
        // stretch: the session describes the *hot* handle, and re-targeting it to
        // another handle would move the base point the user picked. The commit
        // still ends the session, because a written edit can move the hot handle's
        // stored position (and every base point derived from it).
        if !session.contains(drag.id) {
            if session.copy() {
                return Err(Self::grip_copy_pending("Stretch"));
            }
            let result = self.commit_stretch(drag);
            if result.is_ok() {
                self.dismiss_grip_session();
            }
            return result;
        }
        if self.live_session_grips(&session).is_none() {
            return Err(CadError::InvalidInput(format!(
                "{REASON_STALE_HANDLE}: the hot grip no longer matches the geometry"
            )));
        }
        let mode = session.mode();
        if !grip_mode_is_wired(mode) {
            return Err(CadError::Unsupported(format!(
                "{REASON_GRIP_MODE_PENDING}: {mode:?} is not wired by this host"
            )));
        }
        if !session.mode_is_multi_wired() {
            return Err(CadError::Unsupported(format!(
                "{REASON_GRIP_MULTI_MODE_PENDING}: {mode:?} with {} hot grips is not \
                 wired; multi-hot commits in Stretch and Move only",
                session.hot_count()
            )));
        }
        let base = session.base_point().unwrap_or(drag.from);
        let copy = session.copy();
        let result = match mode {
            GripMode::Move => {
                let delta = Point3 {
                    x: drag.to.x - base.x,
                    y: drag.to.y - base.y,
                    z: drag.to.z - base.z,
                };
                self.commit_grip_session_move(delta, copy)
            }
            GripMode::Rotate => self.commit_grip_session_rotate(base, drag.from, drag.to, copy),
            GripMode::Scale => self.commit_grip_session_scale(base, drag.to, copy),
            GripMode::Mirror => self.commit_grip_session_mirror(base, drag.to, copy),
            GripMode::Stretch => {
                if copy {
                    Err(Self::grip_copy_pending("Stretch"))
                } else if session.hot_count() > 1 {
                    self.commit_multi_stretch(&session, drag)
                } else {
                    self.commit_stretch(drag)
                }
            }
        };
        if result.is_ok() {
            self.dismiss_grip_session();
        }
        result
    }

    /// Commit a multi-hot `Stretch`: one `GripStretch` carrying the dragged
    /// handle plus every other hot handle id as `others`.
    ///
    /// The command re-resolves each id against the current geometry and moves
    /// every hot handle by `to - the dragged handle's live position`, each
    /// addressed by its own `kind`/`index`; the whole preflight runs before one
    /// transaction / one undo entry, and a refusal writes nothing. A zero
    /// displacement is the model's documented no-op, mapped to `Ok` exactly like
    /// the single-handle path.
    fn commit_multi_stretch(&self, session: &GripSession, drag: GripDrag) -> CadResult<()> {
        let others = session
            .hot()
            .iter()
            .map(|hot| hot.id)
            .filter(|id| *id != drag.id)
            .collect();
        let result = self.immediate_command(
            CommandId::GripStretch,
            CommandPayload::GripStretch(Box::new(cad_app::GripStretchCommand {
                id: drag.id,
                to: drag.to,
                others,
            })),
        );
        match result {
            Err(CadError::InvalidInput(message))
                if message.starts_with(cad_app::grips::REASON_ZERO_DISPLACEMENT) =>
            {
                Ok(())
            }
            other => other,
        }
    }

    /// The existing single-handle `GripStretch` commit, unchanged.
    fn commit_stretch(&self, drag: GripDrag) -> CadResult<()> {
        let result = self.immediate_command(
            CommandId::GripStretch,
            CommandPayload::GripStretch(Box::new(cad_app::GripStretchCommand {
                id: drag.id,
                to: drag.to,
                others: Vec::new(),
            })),
        );
        match result {
            Err(CadError::InvalidInput(message))
                if message.starts_with(cad_app::grips::REASON_ZERO_DISPLACEMENT) =>
            {
                Ok(())
            }
            other => other,
        }
    }
}
