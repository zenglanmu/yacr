
impl HostCore {
    /// Arm a grip drag if `logical` lands on a handle of the current selection.
    ///
    /// Returns whether a drag was armed; the gates are listed in the module doc.
    /// On success the drag starts with `to == from`, so nothing has moved yet and
    /// the marker preview is identical to the static handle.
    pub(super) fn arm_grip_at(&self, logical: [f64; 2]) -> bool {
        if self.mode_is_3d() || self.capturing() || self.grip_drag_active() {
            return false;
        }
        let tool_allows_selection = {
            let c = self.controller.borrow();
            matches!(&c.session.tool, ToolState::Idle | ToolState::Selecting)
        };
        if !tool_allows_selection {
            return false;
        }
        let Some(grip) = self.grip_at(logical) else {
            return false;
        };
        *self.navigation.grip_drag.borrow_mut() = Some(GripDrag {
            id: grip.id,
            from: grip.position,
            to: grip.position,
        });
        // The dragged marker is the preview: an idle hover tint must not compete
        // with it (the press already cleared hover, this keeps the invariant
        // local to the arming decision).
        self.clear_hover();
        true
    }

    /// Whether a grip drag is currently armed.
    ///
    /// Visible crate-wide so the interaction dispatcher can demote a grip-drag
    /// frame to an overlay-only change and the synthetic contracts can observe
    /// the armed state. It is **public** because `cad-ui-core` projects it onto
    /// `cad_status.gripDrag`: the desktop UI has to know a drag owns the pointer
    /// to route Escape to `CANCEL`, and the host is the only authority for that
    /// fact (`cad-ui-core` must not keep a second copy of a gesture).
    pub fn grip_drag_active(&self) -> bool {
        self.navigation.grip_drag.borrow().is_some()
    }

    /// Track the armed drag to `logical`.
    ///
    /// Returns whether a drag is armed, so the pointer path can stop before its
    /// capture / modal-pan / box / threshold branches. An armed drag whose target
    /// cannot be resolved (a degenerate projection, a non-finite point) keeps its
    /// last finite target and still reports `true`: the pointer belongs to the
    /// drag either way, and a fabricated target is never stored.
    pub(super) fn track_grip_drag(&self, logical: [f64; 2]) -> bool {
        let Some(target) = self.drag_target(logical) else {
            return self.grip_drag_active();
        };
        let mut drag = self.navigation.grip_drag.borrow_mut();
        match drag.as_mut() {
            Some(drag) => {
                drag.to = target;
                true
            }
            None => false,
        }
    }

    /// Finish the armed drag: a **click** makes the handle hot, a **drag**
    /// commits in the session's mode.
    ///
    /// The press armed the drag (the press is the one gesture arbiter), so this
    /// release is the first place the gesture can be classified. `release` is the
    /// released canvas-local logical position and `anchor` the press position the
    /// gesture recorded (absent when the host has none, which counts as a click):
    ///
    /// * **the pointer never moved** — the release pixel is the press pixel, or
    ///   the tracked target is still the handle itself — is a **click**: the
    ///   handle becomes **hot** ([`HostCore::begin_grip_session`]) and **nothing
    ///   is written** (no command, no transaction, no revision, no undo entry, no
    ///   status). That is the documented click behaviour: a click selects a grip,
    ///   it does not edit the geometry. The caller still swallows the session's
    ///   follow-up `SelectAt`, because a click on a handle must not re-select the
    ///   object whose grips are being shown. With `Shift` held **and a session
    ///   already open** the click toggles that handle in the hot set instead
    ///   ([`HostCore::toggle_grip_session`]): an absent handle is added, an
    ///   already hot one is removed. `Shift` with **no** session never arms a
    ///   grip drag (the press gate keeps ordinary selection semantics), so the
    ///   shift-selection click runs unchanged.
    /// * **any movement** is a drag, and commits in the hot session's active mode
    ///   ([`HostCore::commit_grip_drag_in_mode`]): `Stretch` is the existing
    ///   single `GripStretch`, `Move` is one `Move` of the whole selection, and
    ///   the preview-less transform modes refuse by name. With no session (a drag
    ///   that began without a prior click) the behaviour is exactly the
    ///   single-handle stretch it always was.
    ///
    /// The classification is *movement*, not the selection box's
    /// `DRAG_THRESHOLD_LOGICAL_PX`: a zoomed-in view resolves a few logical pixels
    /// into many world units, and a handle that visibly moved must commit (that is
    /// the contract the drafting-switch tests pin). A gesture with no movement at
    /// all is the click, and it is the only one that writes nothing.
    pub(super) fn commit_grip_drag(
        &self,
        release: [f64; 2],
        anchor: Option<[f64; 2]>,
        shift: bool,
    ) -> CadResult<()> {
        let Some(drag) = self.navigation.grip_drag.borrow_mut().take() else {
            return Ok(());
        };
        let still = anchor == Some(release) || drag.to == drag.from;
        if still {
            // A click on a handle: the handle becomes hot (or, with Shift in an
            // open session, toggles in the hot set) and the drawing is untouched.
            let grip = Grip {
                id: drag.id,
                position: drag.from,
            };
            if shift {
                self.toggle_grip_session(grip);
            } else {
                self.begin_grip_session(grip);
            }
            return Ok(());
        }
        self.commit_grip_drag_in_mode(drag)
    }

    /// Drop an armed drag without writing anything.
    ///
    /// Nothing is stored before the release commit, so this is a pure state drop
    /// (used by a cancel, a stale `Up`/`Cancel`, a document/metrics/config
    /// change, and a second contact taking the pointer).
    pub(crate) fn cancel_grip_drag(&self) {
        *self.navigation.grip_drag.borrow_mut() = None;
    }

    /// Drop the whole grip gesture: the armed drag, the **hot session** and any
    /// pending click swallow.
    ///
    /// Every terminal path that is not a release commit uses this one entry, so
    /// a dropped gesture can never leave a stale latch behind to swallow a later
    /// click, and no hot session outlives the selection/document gesture it
    /// belonged to. Pure state: nothing was written before the commit, and a
    /// session that already committed its edits leaves them in the drawing's own
    /// undo history.
    pub(crate) fn reset_grip_gesture(&self) {
        self.cancel_grip_drag();
        self.dismiss_grip_session();
        self.navigation.suppress_click.set(false);
    }

    /// The marker positions reaching `OverlayInputs::grip_markers`.
    ///
    /// One entry per grip of the visible selected entities, in selection order
    /// and then handle-index order, with the **dragged** handle's entry replaced
    /// by the current drag target — the moved marker is the drag preview. It is
    /// empty when nothing is selected, when the selected entities expose no grip
    /// (see the refusal list in `cad_app::grips`), and when a selected entity is
    /// hidden under the session's layer overrides.
    ///
    /// Only a `Stretch` or `Move` drag moves its marker: those modes move a
    /// handle with the pointer. `Rotate`/`Scale`/`Mirror` have no ghost preview,
    /// so their markers stay on the real geometry while the drag is armed — a
    /// marker that slid with the pointer while the drawing stayed put would
    /// promise a preview this build does not draw. A drag of a **non-hot** handle
    /// is its own single-handle stretch, so it still moves its marker even while
    /// the session sits in a transform mode.
    ///
    /// The display limits apply here exactly as they do to arming (see the
    /// module doc): a selection over `GRIPOBJLIMIT` produces no markers at all,
    /// and a locked-layer entity contributes none while an unlocked one in the
    /// same selection still does.
    pub(crate) fn grip_marker_positions(&self) -> Vec<Point3> {
        let entities = self.grip_candidates();
        if entities.is_empty() {
            return Vec::new();
        }
        let drag = *self.navigation.grip_drag.borrow();
        // Whether the armed drag should surface as a moved marker. A transform
        // mode on its own hot handle has no ghost channel: keep the real handle
        // position until the release commits.
        let transforms_stay_put = {
            let session = self.navigation.grip_session.borrow();
            match (drag, session.as_ref()) {
                (Some(drag), Some(session)) if session.contains(drag.id) => matches!(
                    session.mode(),
                    GripMode::Rotate | GripMode::Scale | GripMode::Mirror
                ),
                _ => false,
            }
        };
        let mut positions = Vec::new();
        for entity in &entities {
            for grip in grips_for_entity(entity) {
                positions.push(match drag {
                    Some(drag) if drag.id == grip.id && !transforms_stay_put => drag.to,
                    _ => grip.position,
                });
            }
        }
        positions
    }

    /// The **hot** handle positions reaching `OverlayInputs::hot_grip_markers`.
    ///
    /// One entry per hot handle of the open session that is still a grip of the
    /// visible selection, so every hot handle (single or `Shift`-selected) is
    /// drawn in the hot marker channel. A dragged hot handle is substituted with
    /// the current drag target in `Stretch`/`Move` (the same moved-marker preview
    /// [`Self::grip_marker_positions`] emits), while `Rotate`/`Scale`/`Mirror`
    /// keep it on the real geometry. No session means an empty list: the hot
    /// channel is only a highlight of the session's own members, never a second
    /// guess of what is hot.
    pub(crate) fn hot_grip_marker_positions(&self) -> Vec<Point3> {
        let session = self.navigation.grip_session.borrow();
        let Some(session) = session.as_ref() else {
            return Vec::new();
        };
        let entities = self.grip_candidates();
        if entities.is_empty() {
            return Vec::new();
        }
        let drag = *self.navigation.grip_drag.borrow();
        let transforms_stay_put = match drag {
            Some(drag) if session.contains(drag.id) => matches!(
                session.mode(),
                GripMode::Rotate | GripMode::Scale | GripMode::Mirror
            ),
            _ => false,
        };
        let mut positions = Vec::new();
        for entity in &entities {
            for grip in grips_for_entity(entity) {
                if !session.contains(grip.id) {
                    continue;
                }
                positions.push(match drag {
                    Some(drag) if drag.id == grip.id && !transforms_stay_put => drag.to,
                    _ => grip.position,
                });
            }
        }
        positions
    }

    /// The effective grip display limit (`view.grip.objLimit`, `GRIPOBJLIMIT`).
    ///
    /// Read per marker build and per press from the effective configuration, so
    /// an Options write is live on the next selection without reopening the
    /// document; `0` is the system variable's "no limit" value.
    pub fn grip_obj_limit(&self) -> u32 {
        self.viewer_config.borrow().effective().view.grip.obj_limit
    }

    /// The effective grip square size in logical pixels (`view.grip.size`,
    /// `GRIPSIZE`, default `5`, valid `1..=255`).
    ///
    /// Read per marker build and per press from the effective configuration, so
    /// an Options write is live on the next selection — the same one preference
    /// sizes the drawn square ([`HostCore::grip_marker_positions`]'s consumer)
    /// and the press hit radius ([`HostCore::grip_at`]).
    pub fn grip_size(&self) -> u32 {
        self.viewer_config.borrow().effective().view.grip.size
    }

    /// The grip suppression facts for the current selection, or `None` when
    /// every selected object draws its grips.
    ///
    /// This is the readable half of the two display rules: `cad-ui-core`
    /// projects it onto `cad_status.gripSuppression` so a status viewer can say
    /// *why* handles are missing (the object limit hid all of them, or N locked
    /// objects lost theirs) instead of leaving the user with a silent blank. It
    /// is derived from the same [`Self::grip_selection`] walk the markers and
    /// arming use, never a second count.
    pub fn grip_suppression(&self) -> Option<GripSuppression> {
        let (entities, locked) = self.grip_selection();
        let locked_count = locked.into_iter().filter(|locked| *locked).count();
        cad_app::grips::grip_suppression(entities.len(), locked_count, self.grip_obj_limit())
    }

    /// The world point the armed drag currently names.
    ///
    /// The pointer resolves on the work plane (`screen_to_world`) and keeps the
    /// dragged handle's own `z`: a plan-view drag moves the handle in x/y only.
    /// The session drafting switches then apply through the **same** helper the
    /// point-capture path uses ([`SessionState::constrained_point`]), so there is
    /// one constraint implementation: grid snap first, then `ORTHO` (see the
    /// module doc).
    ///
    /// Object snap is resolved **before** that helper, by the capture path's one
    /// resolver (`HostController::resolve_snap`): a candidate inside the
    /// configured aperture replaces the raw x/y, so the constraint step sees the
    /// snapped point exactly as a captured point entry does. Two things are
    /// deliberately not adopted from the candidate: its `z` (the handle keeps its
    /// own elevation — 3D grip editing is NOT IMPLEMENTED) and its identity (the
    /// drag target stays one `Point3`; nothing here records snap provenance).
    ///
    /// A non-finite result — the raw point, the snapped x/y or the constrained
    /// target — is refused rather than stored, and a snap resolution failure is
    /// not turned into a silent raw success: it yields no target, so the caller
    /// keeps the drag's last finite target.
    fn drag_target(&self, logical: [f64; 2]) -> Option<Point3> {
        let from = self.navigation.grip_drag.borrow().as_ref()?.from;
        let c = self.controller.borrow();
        let viewport = c.application.workspace.viewports.get(&c.viewport_id)?;
        let world = viewport.screen_to_world(logical, viewport.logical_size)?;
        let raw = Point3 {
            x: world.x,
            y: world.y,
            z: from.z,
        };
        if !is_finite_point(raw) {
            return None;
        }
        // Object snap, through the capture path's one resolver: same candidate
        // generator, same `snap_enabled` gate, same aperture policy and same
        // "best candidate" rule. `Ok(None)` is "nothing to snap to" (disabled,
        // or no candidate inside the aperture) and leaves the raw point alone.
        let snapped = match c.resolve_snap(raw) {
            Ok(Some(candidate)) => Point3 {
                x: candidate.point.x,
                y: candidate.point.y,
                // The handle's elevation, never the candidate's: a plan-view drag
                // must not move the geometry out of its plane.
                z: from.z,
            },
            Ok(None) => raw,
            // An unusable snap input (a non-finite point, a degenerate
            // `world_per_px`) is not a candidate: no target is fabricated.
            Err(_) => return None,
        };
        if !is_finite_point(snapped) {
            return None;
        }
        // `from` is the grip's **original** position, not the last pointer
        // position: the ORTHO axis passes through the handle being dragged.
        // While both switches are off this is `snapped` verbatim.
        let target = c.session.constrained_point(Some(from), snapped);
        is_finite_point(target).then_some(target)
    }

    /// The grip under `logical`, through the model's plan-view hit rule.
    ///
    /// The tolerance is the **grip square** in world units —
    /// `cad_app::grips::grip_hit_half_extent_world(grip_size, world_per_px)`, the
    /// one derivation `render_scene::grip_marker_overlay` draws the square with
    /// (see the module doc). It is deliberately not the pickbox: the drawn
    /// handle is the target, so what the user sees is what a press grabs. A
    /// degenerate view (no positive `world_per_px`) and a derived radius of zero
    /// are explicit non-hits, never a fallback tolerance. No second projection
    /// exists: the pointer still resolves through `screen_to_world`.
    fn grip_at(&self, logical: [f64; 2]) -> Option<Grip> {
        // No `metrics()` call here: the logical position was already validated
        // against the current metrics revision by `pointer_logical`, and
        // `metrics()` may drop in-flight gestures on a metrics change — it must
        // never run between arming and the first move.
        let entities = self.grip_candidates();
        if entities.is_empty() {
            return None;
        }
        let (world, tolerance) = {
            let c = self.controller.borrow();
            let viewport = c.application.workspace.viewports.get(&c.viewport_id)?;
            let world = viewport.screen_to_world(logical, viewport.logical_size)?;
            let tolerance = cad_app::grips::grip_hit_half_extent_world(
                self.grip_size(),
                viewport.world_per_px(),
            );
            if !tolerance.is_finite() || tolerance <= 0.0 {
                return None;
            }
            (world, tolerance)
        };
        grip_hit_planar(entities.iter(), world, tolerance)
    }

    /// The selected entities grips may be drawn for and armed from, each with
    /// its locked-layer flag.
    ///
    /// Only refs of the **current document** that address an entity directly are
    /// candidates: a `GripId` carries no instance path and no sub-element, so a
    /// block-member instance (reachable only through an `INSERT`) and an
    /// entity-level sub-element can never be expressed as a grip. Visibility
    /// reuses `cad_app::picking::ref_is_visible` — the exact predicate the click
    /// and hover picks apply — so a grip on a hidden layer neither appears nor
    /// arms.
    ///
    /// The locked flag is the database's own attribute row
    /// ([`cad_db::DrawingDatabase::layer_locked`]), i.e. the same fact the write
    /// choke point enforces; it is reported separately so the caller can count
    /// lock-suppressed objects without inventing a second visibility rule. A
    /// missing attribute row reads as unlocked, exactly like the database.
    fn grip_selection(&self) -> (Vec<DbEntity>, Vec<bool>) {
        let c = self.controller.borrow();
        let Some(drawing) = c.drawing() else {
            return (Vec::new(), Vec::new());
        };
        let document = c.document_id;
        let mut entities = Vec::new();
        let mut locked = Vec::new();
        for reference in c.session.selection.refs() {
            if reference.document != document
                || !reference.instance.0.is_empty()
                || reference.sub_element.is_some()
                || !cad_app::picking::ref_is_visible(
                    &drawing,
                    &c.session.layer_overrides,
                    &c.session.hidden_entities,
                    reference,
                )
            {
                continue;
            }
            let Some(entity) = drawing.entity(reference.entity) else {
                continue;
            };
            locked.push(drawing.layer_locked(entity.layer));
            entities.push(entity.clone());
        }
        (entities, locked)
    }

    /// The selected entities grips may be drawn for and armed from.
    ///
    /// Applies the two display rules on top of [`Self::grip_selection`]: the
    /// object limit hides **every** handle of an over-limit selection, and a
    /// locked-layer entity is dropped from a mixed selection while the unlocked
    /// ones stay. Returning an empty vector is the single way both rules suppress
    /// display **and** arming, so the marker list and the press gate cannot
    /// drift apart.
    fn grip_candidates(&self) -> Vec<DbEntity> {
        let (entities, locked) = self.grip_selection();
        if selection_exceeds_grip_limit(entities.len(), self.grip_obj_limit()) {
            return Vec::new();
        }
        entities
            .into_iter()
            .zip(locked)
            .filter(|(_, locked)| !*locked)
            .map(|(entity, _)| entity)
            .collect()
    }
}

/// Whether a world point is storable (no `NaN`, no infinity).
fn is_finite_point(point: Point3) -> bool {
    point.x.is_finite() && point.y.is_finite() && point.z.is_finite()
}
