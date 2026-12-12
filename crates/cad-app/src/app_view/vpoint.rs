#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// `VPOINT`: set the camera viewing direction without touching the model.
    pub(crate) fn vpoint(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::VPoint(input) = command.payload else {
            return Err(CadError::InvalidInput(
                "VPOINT needs <x> <y> <z> or TOP, BOTTOM, FRONT, BACK, LEFT, RIGHT".into(),
            ));
        };
        match input {
            VPointInput::Standard(view) => {
                let plan_noop = view.is_plan() && self.view_state_is_2d(&command.viewport);
                if !plan_noop {
                    self.push_view_snapshot(&command.viewport)?;
                }
                self.apply_standard_view(session, command, view)?;
                Ok(view_outcome(
                    "vpoint.standard",
                    format!(
                        "VPOINT: applied the {} standard view (the model is unchanged)",
                        view.key()
                    ),
                ))
            }
            VPointInput::Vector(vector) => self.vpoint_vector(command, vector),
        }
    }

    /// Apply a `VPOINT x y z` direction: a 3D observation from that eye vector.
    fn vpoint_vector(&mut self, command: &Command, vector: Point3) -> CadResult<CommandOutcome> {
        if !crate::camera::is_finite_point(vector) {
            return Err(CadError::InvalidInput(
                "vpoint.invalid_vector: VPOINT needs three finite numbers".into(),
            ));
        }
        let Some(direction) = normalize3(vector) else {
            return Err(CadError::InvalidInput(
                "vpoint.invalid_vector: VPOINT refuses the zero vector; give a non-zero viewing \
                 direction"
                    .into(),
            ));
        };
        let bounds = self.document_bounds(command.document);
        let viewport = self.viewport_mut(command)?;
        let entering_from_plan = viewport.view_mode.kind() == ProjectionKind::TwoD;
        // Entering 3D from the plan takes the fitted target as well as the
        // distance: the plan target's `z = 0` is not the model's centre, so a
        // VPOINT orbit would otherwise turn about a point below/above the solid.
        // An existing 3D observation keeps its own target and distance.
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
        // A top/bottom direction needs a non-Z up hint; every other direction
        // uses world +Z. `ViewBasis` would correct a parallel hint anyway, but
        // choosing here keeps the resulting frame stable and predictable.
        let up = if dot3(
            direction,
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
        )
        .abs()
            > 1.0 - 1e-9
        {
            Point3 {
                x: 0.0,
                y: 1.0,
                z: 0.0,
            }
        } else {
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            }
        };
        let projection = if viewport.camera.projection.is_orthographic() {
            Projection::perspective(camera::DEFAULT_PERSPECTIVE_FOV_RADIANS)?
        } else {
            viewport.camera.projection
        };
        let camera = Camera {
            eye: add(target, scale3(direction, distance)),
            target,
            up,
            projection,
        };
        camera.validate()?;
        viewport.push_view_snapshot();
        viewport.camera = camera;
        let saved = viewport.view_mode.saved_2d_camera();
        viewport.view_mode = ViewMode2d3d::ThreeD { saved_2d: saved };
        Ok(view_outcome(
            "vpoint.vector",
            format!(
                "VPOINT: set the viewing direction to ({:.4}, {:.4}, {:.4}); the model is unchanged",
                direction.x, direction.y, direction.z
            ),
        ))
    }

    /// Restore one saved view by name (the shared `VIEW RESTORE`/`VIEWGO` path).
    pub(crate) fn restore_named_view(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        name: &str,
    ) -> CadResult<CommandOutcome> {
        let name = checked_view_name(name)?;
        let Some(saved) = self
            .drawing(command.document)?
            .named_views()
            .resolve(&name)
            .cloned()
        else {
            return Err(unknown_view(&name));
        };
        let snapshot = ViewSnapshot::from_named_view(&saved)?;
        // A saved paper space must still be drawable in the current drawing.
        let drawing = &self
            .workspace
            .documents
            .get(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing;
        crate::space::validate_space_id(drawing, &saved.space)?;
        // Only whole top-level entities the document still has are applied; a
        // stale id from a deleted entity is dropped rather than inserted.
        let hidden_kept: Option<Vec<cad_domain::EntityId>> = saved.hidden.as_ref().map(|hidden| {
            hidden
                .iter()
                .copied()
                .filter(|entity| drawing.entity(*entity).is_some())
                .collect()
        });
        let viewport = self
            .workspace
            .viewports
            .get(&command.viewport)
            .ok_or_else(|| CadError::InvalidInput("unknown viewport".into()))?;
        let changed = ViewSnapshot::capture(viewport) != snapshot
            || session.active_space != saved.space
            || viewport.view_range != saved.view_range;
        if changed {
            self.push_view_snapshot(&command.viewport)?;
        }
        session.active_space = saved.space;
        snapshot.restore(self.viewport_mut(command)?);
        self.viewport_mut(command)?.view_range = saved.view_range;
        let hidden_note = match &hidden_kept {
            Some(hidden) => {
                crate::app_scene::apply_scene_hidden(session, command.document, hidden);
                format!(", {} hidden top-level entity/entities", hidden.len())
            }
            // A pre-61 row did not capture visibility; keep the current set.
            None => String::new(),
        };
        Ok(view_outcome(
            "view.restored",
            format!(
                "VIEW RESTORE: applied named view `{name}` from the drawing (camera, mode, work \
                 plane, space{hidden_note})"
            ),
        ))
    }
}
impl Application {
    /// `VIEWSOURCE <id>`: open an imported source view through its derived 2D
    /// camera and work plane.
    ///
    /// The camera is derived by the importer from the source view's own plane
    /// and crop; this path never writes the document and never invents a named
    /// view. The source view range, crop clipping and V/G overrides are not
    /// applied, so the message says so.
    pub(crate) fn view_source(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::ViewSource(id) = &command.payload else {
            return Err(CadError::InvalidInput(
                "VIEWSOURCE needs one imported source view id".into(),
            ));
        };
        let id = *id;
        let (name, view) = {
            let row = self
                .drawing(command.document)?
                .source_surfaces()
                .resolve(id)
                .ok_or_else(|| {
                    CadError::InvalidInput(format!(
                        "view.source.unknown: there is no imported source view with id {id}"
                    ))
                })?;
            (row.name.clone(), row.view)
        };
        let Some(view) = view else {
            return Err(CadError::Unsupported(format!(
                "view.source.no_camera: imported source view `{name}` ({id}) has no derived \
                 camera; only plan/section/drafting views with a readable plane and crop are \
                 restorable"
            )));
        };
        let derived = cad_domain::NamedView {
            name: name.clone(),
            camera: view.camera,
            is_3d: false,
            saved_2d_camera: view.camera,
            work_plane: view.work_plane,
            space: cad_domain::SpaceId::Model,
            view_range: None,
            // An imported source view has no visibility override row here; the
            // existing hidden set is left untouched (the message says so).
            hidden: None,
        };
        let snapshot = ViewSnapshot::from_named_view(&derived)?;
        let changed = {
            let viewport = self
                .workspace
                .viewports
                .get(&command.viewport)
                .ok_or_else(|| CadError::InvalidInput("unknown viewport".into()))?;
            ViewSnapshot::capture(viewport) != snapshot
        };
        if changed {
            self.push_view_snapshot(&command.viewport)?;
        }
        session.active_space = cad_domain::SpaceId::Model;
        snapshot.restore(self.viewport_mut(command)?);
        self.ensure_plan_view_range(command);
        Ok(view_outcome(
            "view.source.restored",
            format!(
                "VIEWSOURCE: applied imported source view `{name}` with a derived 2D camera; \
                 the source view range, crop clipping and V/G overrides are not applied"
            ),
        ))
    }
}
/// Reject a caller-supplied payload on a payload-free view command.
pub(crate) fn payload_free(command: &Command, name: &str) -> CadResult<()> {
    if matches!(command.payload, CommandPayload::None) {
        Ok(())
    } else {
        Err(CadError::InvalidInput(format!("{name} needs no payload")))
    }
}
/// A trimmed, non-empty name, or the stable named refusal.
pub(crate) fn checked_view_name(name: &str) -> CadResult<String> {
    let name = name.trim();
    if name.is_empty() {
        return Err(CadError::InvalidInput(
            "view.name_required: a named view needs a non-empty name".into(),
        ));
    }
    Ok(name.to_string())
}
pub(crate) fn unknown_view(name: &str) -> CadError {
    CadError::InvalidInput(format!(
        "view.unknown: there is no saved view named `{name}` in this session"
    ))
}
pub(crate) fn view_outcome(code: &str, message: String) -> CommandOutcome {
    CommandOutcome {
        objects: Vec::new(),
        changes: None,
        diagnostics: vec![Diagnostic {
            object: None,
            code: code.into(),
            message,
        }],
        measurement: None,
        point_report: None,
    }
}
impl Application {
    /// `CAMERA`: place a perspective viewpoint from the captured eye and target.
    ///
    /// This is SketchUp's Position Camera: the eye is the captured first point,
    /// the second point is what it looks at. Up is world `+Z` (world `+Y` for a
    /// vertical look, the same rule VPOINT uses), the field of view is the
    /// viewport's current perspective lens (or the documented default when the
    /// view is still orthographic), and the 2D camera is saved so switching back
    /// to plan restores it.
    ///
    /// View-only: no document write, no revision, no undo step (a
    /// `ZOOM PREVIOUS` snapshot is recorded, exactly like VPOINT/RESETVIEW).
    /// Refusals: `camera.invalid_point` (non-finite input),
    /// `camera.eye_target_coincident` (the two points coincide, so there is no
    /// viewing direction) and `camera.invalid_frame` (the constructed camera is
    /// degenerate). Two-point perspective and walk mode are refused at the typed
    /// line (`camera.two_point_not_implemented` / `camera.walk_not_implemented`)
    /// rather than silently placed here.
    pub(crate) fn position_camera(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let (eye, target) = match command.payload {
            CommandPayload::PositionCamera { eye, target } => (eye, target),
            CommandPayload::PositionCameraTwoPoint => {
                return self.two_point_camera(session, command);
            }
            _ => {
                return Err(CadError::InvalidInput(
                    "camera.payload: CAMERA needs the captured eye and target points".into(),
                ));
            }
        };
        if !crate::camera::is_finite_point(eye) || !crate::camera::is_finite_point(target) {
            return Err(CadError::InvalidInput(
                "camera.invalid_point: CAMERA needs two finite points".into(),
            ));
        }
        let direction = Point3 {
            x: target.x - eye.x,
            y: target.y - eye.y,
            z: target.z - eye.z,
        };
        let Some(direction) = normalize3(direction) else {
            return Err(CadError::InvalidInput(
                "camera.eye_target_coincident: the eye and the target must be different points"
                    .into(),
            ));
        };
        let up = if dot3(
            direction,
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
        )
        .abs()
            > 1.0 - 1e-9
        {
            Point3 {
                x: 0.0,
                y: 1.0,
                z: 0.0,
            }
        } else {
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            }
        };
        let viewport = self.viewport_mut(command)?;
        let projection = if viewport.camera.projection.is_orthographic() {
            Projection::perspective(camera::DEFAULT_PERSPECTIVE_FOV_RADIANS)?
        } else {
            viewport.camera.projection
        };
        let camera = Camera {
            eye,
            target,
            up,
            projection,
        };
        camera.validate().map_err(|error| {
            CadError::InvalidInput(format!(
                "camera.invalid_frame: the captured points cannot define a camera frame ({error})"
            ))
        })?;
        viewport.push_view_snapshot();
        viewport.camera = camera;
        let saved = viewport.view_mode.saved_2d_camera();
        viewport.view_mode = ViewMode2d3d::ThreeD { saved_2d: saved };
        Ok(view_outcome(
            "camera.positioned",
            format!(
                "CAMERA: eye ({:.4}, {:.4}, {:.4}) looking at ({:.4}, {:.4}, {:.4}); the model is \
                 unchanged",
                eye.x, eye.y, eye.z, target.x, target.y, target.z
            ),
        ))
    }
}
/// Rotate `v` about the unit `axis` by `angle` radians (Rodrigues).
pub(crate) fn rotate_about(v: Point3, axis: Point3, angle: f64) -> Point3 {
    let cos = angle.cos();
    let sin = angle.sin();
    add(
        add(scale3(v, cos), scale3(cross(axis, v), sin)),
        scale3(axis, dot3(axis, v) * (1.0 - cos)),
    )
}
/// The up hint for a view direction: world `+Z`, or `+Y` for a vertical look.
pub(crate) fn up_for(forward: Point3) -> Point3 {
    let z = Point3 {
        x: 0.0,
        y: 0.0,
        z: 1.0,
    };
    if dot3(forward, z).abs() > 1.0 - 1e-9 {
        Point3 {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        }
    } else {
        z
    }
}
pub(crate) fn camera_refusal(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}
