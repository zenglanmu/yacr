#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// Apply a zoom factor anchored at a logical cursor in both projections.
    ///
    /// Outside an explicit navigation gesture a real zoom is a **discrete** view
    /// change, so the pre-zoom view is recorded as one `ZOOM PREVIOUS` step
    /// ([`crate::zoom_history`]) after the factor is validated and before the
    /// camera moves; a refused factor records nothing. Inside a bracketed
    /// gesture (`navigation_gesture_open`, e.g. one pinch's pan + zoom stream) the
    /// first real change records the pre-gesture view and later samples merge
    /// into that same step.
    pub(crate) fn zoom_at(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        factor: f64,
        cursor: [f64; 2],
    ) -> CadResult<CommandOutcome> {
        if factor <= 0.0 || !factor.is_finite() {
            return Err(CadError::InvalidInput(
                "zoom.factor.invalid: the zoom factor must be positive and finite".into(),
            ));
        }
        // A perspective zoom is floored against the document's own bounding
        // sphere, not the absolute `MIN_3D_DISTANCE`: a wheel burst must not be
        // able to collapse a metre-scale model's camera into its centre (the
        // near plane then clips everything and the viewport reads as frozen).
        let min_distance = self.min_3d_distance_for_command(command);
        let viewport = self.viewport_mut(command)?;
        let size = viewport.logical_size;
        // The gesture bracket owns one history step: the first camera-changing
        // sample records the view the whole gesture started from, and the rest
        // merge. Outside a gesture every zoom records its own step (the legacy
        // discrete rule; the host's continuous wheel path discards that step).
        let record = if session.navigation_gesture_open() {
            session.begin_navigation_change(NavigationStepKind::Pinch)
        } else {
            true
        };
        if record {
            viewport.push_view_snapshot();
        }
        viewport
            .camera
            .zoom_at_with_min_distance(factor, cursor, size, min_distance)?;
        if let ViewMode2d3d::TwoD { .. } = viewport.view_mode {
            viewport.view_mode = ViewMode2d3d::TwoD {
                saved: viewport.camera,
            };
        }
        Ok(CommandOutcome::none())
    }

    /// Apply one `cad_set_view` placement.
    ///
    /// Two forms share one rule set:
    ///
    /// * a **preset** is framed from the active space bounds (`overview` and the
    ///   four elevations are 3D perspective observations; `plan` is the 2D
    ///   orthographic top view);
    /// * an **absolute camera** is applied as given after the same validation
    ///   every other camera transition uses. `mode` must agree with the
    ///   projection (2D ⇒ orthographic, 3D ⇒ perspective, because the 3D renderer
    ///   is perspective-only).
    ///
    /// A real change records one `ZOOM PREVIOUS` step; an identical placement is
    /// a no-op and records none. The document, its revision, history and work
    /// plane are untouched.
    pub(crate) fn set_view(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::SetView(placement) = command.payload else {
            return Err(CadError::InvalidInput(
                "SetView needs a placement payload".into(),
            ));
        };
        let (logical_size, current_camera, current_mode) = {
            let viewport = self
                .workspace
                .viewports
                .get(&command.viewport)
                .ok_or_else(|| CadError::InvalidInput("unknown viewport".into()))?;
            (viewport.logical_size, viewport.camera, viewport.view_mode)
        };
        let (camera, mode, code) = match placement {
            ViewPlacement::Preset(preset) => self.fitted_view_placement(
                session,
                preset,
                logical_size,
                current_camera,
                current_mode,
            )?,
            ViewPlacement::Camera { camera, mode } => {
                camera.validate().map_err(|error| {
                    CadError::InvalidInput(format!("view.set.invalid_camera: {error}"))
                })?;
                match (mode, camera.projection.is_orthographic()) {
                    (ViewModeRequest::Plan, true) | (ViewModeRequest::ThreeD, false) => {}
                    (ViewModeRequest::Plan, false) => {
                        return Err(CadError::InvalidInput(
                            "view.set.mode_projection_mismatch: a 2D placement needs an                              orthographic projection"
                                .into(),
                        ))
                    }
                    (ViewModeRequest::ThreeD, true) => {
                        return Err(CadError::InvalidInput(
                            "view.set.mode_projection_mismatch: a 3D placement needs a                              perspective projection"
                                .into(),
                        ))
                    }
                }
                let view_mode = match mode {
                    ViewModeRequest::Plan => ViewMode2d3d::TwoD { saved: camera },
                    ViewModeRequest::ThreeD => ViewMode2d3d::ThreeD {
                        saved_2d: current_mode.saved_2d_camera(),
                    },
                };
                (camera, view_mode, "view.set.camera")
            }
        };
        let viewport = self.viewport_mut(command)?;
        if viewport.camera == camera && viewport.view_mode == mode {
            return Ok(CommandOutcome::none());
        }
        // One discrete view change = one `ZOOM PREVIOUS` step.
        viewport.push_view_snapshot();
        viewport.camera = camera;
        viewport.view_mode = mode;
        let enters_plan = viewport.view_mode.kind() == ProjectionKind::TwoD;
        if enters_plan {
            self.ensure_plan_view_range(command);
        }
        Ok(CommandOutcome {
            objects: Vec::new(),
            changes: None,
            diagnostics: vec![Diagnostic {
                object: None,
                code: code.into(),
                message: code.into(),
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// Resolve one fitted preset into a camera and its observation mode.
    ///
    /// The active space is the one `FIT` frames (model bounds, or the sheet in
    /// paper space). An empty space is a named refusal, not a fallback camera.
    fn fitted_view_placement(
        &self,
        session: &SessionState,
        preset: ViewPreset,
        logical_size: [f64; 2],
        current: Camera,
        current_mode: ViewMode2d3d,
    ) -> CadResult<(Camera, ViewMode2d3d, &'static str)> {
        let Some((min, max)) = self.active_space_rect(session)? else {
            return Err(CadError::InvalidInput(
                "view.set.empty: the active space has no measurable extent".into(),
            ));
        };
        if preset == ViewPreset::Plan {
            let (centre, scale) = Self::framing_rect(min, max, logical_size, FIT_MARGIN);
            let camera = Self::plan_camera(centre, scale, current.eye.z);
            return Ok((
                camera,
                ViewMode2d3d::TwoD { saved: camera },
                "view.set.plan",
            ));
        }
        let view = preset.standard_view();
        // `enter_3d` supplies the fitted target and distance at the documented
        // 3D FOV; the preset then only replaces the eye direction and up hint,
        // keeping that framing.
        let fitted = current.enter_3d(Some((min, max)), camera::DEFAULT_PERSPECTIVE_FOV_RADIANS)?;
        let camera = Camera {
            eye: camera::add(
                fitted.target,
                camera::scale3(view.eye_offset(), fitted.distance()),
            ),
            target: fitted.target,
            up: view.up_hint(),
            projection: fitted.projection,
        };
        camera
            .validate()
            .map_err(|error| CadError::InvalidInput(format!("view.set.invalid_camera: {error}")))?;
        Ok((
            camera,
            ViewMode2d3d::ThreeD {
                saved_2d: current_mode.saved_2d_camera(),
            },
            "view.set.preset",
        ))
    }

    /// Apply a named standard view to the current target.
    ///
    /// The plan (top) view is the canonical 2D view: it restores the 2D camera
    /// snapshotted when the 3D observation was entered — the same camera
    /// [`Application::switch_2d3d`] restores — so a standard-view round trip
    /// never loses the 2D framing. While already in 2D that snapshot is the
    /// current camera, so the plan view is a re-orientation no-op.
    ///
    /// Every other standard view is a 3D observation: the camera is placed at
    /// `target + offset * distance`, where `offset` is the standard view's unit
    /// eye direction. Entering 3D **from the plan** derives the distance *and*
    /// the target from the document bounds ([`Camera::enter_3d`]), exactly like
    /// the other 3D entry points: the plan camera's fixed eye height (1000 world
    /// units) says nothing about the model's size, so a small model would be a
    /// speck and a large one would put the eye inside the geometry, and its
    /// `z = 0` target would orbit about a point outside a solid that does not
    /// straddle the plane. From an existing 3D observation the current target
    /// and distance are kept — a standard view re-orients, it does not reset the
    /// user's zoom or pivot. The resulting basis is right-handed and orthonormal
    /// ([`Camera::view_basis`]).
    pub(crate) fn apply_standard_view(
        &mut self,
        _session: &mut SessionState,
        command: &Command,
        view: StandardView,
    ) -> CadResult<()> {
        let bounds = self.document_bounds(command.document);
        let viewport = self.viewport_mut(command)?;
        if view.is_plan() {
            let saved = viewport.view_mode.saved_2d_camera();
            viewport.camera = saved;
            viewport.view_mode = ViewMode2d3d::TwoD { saved };
            self.ensure_plan_view_range(command);
            return Ok(());
        }

        let entering_from_plan = matches!(viewport.view_mode.kind(), ProjectionKind::TwoD);
        // Entering 3D from the plan takes **both** the fitted distance and the
        // fitted target: `enter_3d` sets the target to the bounds centre (z
        // included), so an isometric/front/… pivot sits in the middle of the
        // model instead of on the plan target's `z = 0` plane point. An existing
        // 3D observation keeps its own target and distance — a standard view
        // re-orients, it does not reset the user's zoom or pivot.
        let (target, distance) = if entering_from_plan {
            let fitted = viewport
                .camera
                .enter_3d(bounds, camera::DEFAULT_PERSPECTIVE_FOV_RADIANS)?;
            (fitted.target, fitted.distance())
        } else {
            let d = viewport.camera.distance();
            let distance = if d.is_finite() && d > 1e-6 { d } else { 1000.0 };
            (viewport.camera.target, distance)
        };
        let offset = camera::scale3(view.eye_offset(), distance);
        let eye = camera::add(target, offset);
        let camera = Camera {
            eye,
            target,
            up: view.up_hint(),
            projection: viewport.camera.projection,
        };
        camera.validate()?;
        viewport.camera = camera;

        // A non-plan standard view is a 3D observation.
        if viewport.camera.projection.is_orthographic() {
            viewport.camera.projection =
                Projection::perspective(camera::DEFAULT_PERSPECTIVE_FOV_RADIANS)?;
        }
        let saved = viewport.view_mode.saved_2d_camera();
        viewport.view_mode = ViewMode2d3d::ThreeD { saved_2d: saved };
        Ok(())
    }
}
