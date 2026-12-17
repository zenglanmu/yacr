//! User coordinate system commands: `UCS`, `UCSMAN`, `PLAN` and `UCSICON`.
//!
//! The active UCS is the active viewport's [`WorkPlane`]. These commands are
//! session/view state only: they never write `cad-db`, bump a revision, record
//! a `cad-history` entry or schedule a `ChangeSet`, so they are Viewer-legal.
//! Named UCS definitions and the bounded `UCS Previous` stack live in
//! `SessionState::ucs`; the status projection exposes the current name/axes/icon
//! so the UI can draw the UCS icon.

use super::*;
use crate::command_payload::{PlanCommand, UcsCommand, UcsIconCommand};

fn ucs_diag(code: &str, message: impl Into<String>) -> CommandOutcome {
    CommandOutcome {
        objects: Vec::new(),
        changes: None,
        diagnostics: vec![Diagnostic {
            object: None,
            code: code.into(),
            message: message.into(),
        }],
        measurement: None,
        point_report: None,
    }
}

fn plane_is_world(plane: &WorkPlane) -> bool {
    plane.is_world_xy()
        && plane.origin.x.abs() <= 1e-12
        && plane.origin.y.abs() <= 1e-12
        && plane.origin.z.abs() <= 1e-12
}

fn plane_name(session: &SessionState, plane: &WorkPlane) -> String {
    if plane_is_world(plane) {
        return "World".to_string();
    }
    session
        .ucs
        .matching_name(plane)
        .map(str::to_string)
        .unwrap_or_else(|| "*UNNAMED*".to_string())
}

impl Application {
    /// Dispatch `UCS` / `UCSMAN` (extended command wrapper).
    pub(crate) fn ucs_command(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        manage: bool,
    ) -> CadResult<CommandOutcome> {
        let name = if manage { "UCSMAN" } else { "UCS" };
        let payload = match &command.payload {
            CommandPayload::None => None,
            CommandPayload::Ucs(payload) => Some(payload.clone()),
            _ => {
                return Err(CadError::InvalidInput(format!(
                    "ucs.invalid_payload: {name} takes no payload or a typed Ucs option; nothing \
                     was changed"
                )))
            }
        };
        if manage {
            return match payload {
                None | Some(UcsCommand::List) => self.ucs_report(session, command, name),
                Some(UcsCommand::Restore(target)) => self.ucs_restore(session, command, &target),
                Some(UcsCommand::Delete(target)) => self.ucs_delete(session, &target),
                Some(_) => Err(CadError::InvalidInput(
                    "ucsman.invalid_payload: UCSMAN accepts LIST, RESTORE <name> or DELETE <name>"
                        .into(),
                )),
            };
        }
        match payload {
            None | Some(UcsCommand::List) => self.ucs_report(session, command, name),
            Some(UcsCommand::World) => self.ucs_set_world(session, command),
            Some(UcsCommand::Origin(origin)) => self.ucs_set_origin(session, command, origin),
            Some(UcsCommand::Rotate { axis, degrees }) => {
                self.ucs_rotate(session, command, axis, degrees)
            }
            Some(UcsCommand::ThreePoint {
                origin,
                x_point,
                y_point,
            }) => self.ucs_three_point(session, command, origin, x_point, y_point),
            Some(UcsCommand::Save(target)) => self.ucs_save(session, command, &target),
            Some(UcsCommand::Restore(target)) => self.ucs_restore(session, command, &target),
            Some(UcsCommand::Delete(target)) => self.ucs_delete(session, &target),
            Some(UcsCommand::Previous) => self.ucs_previous(session, command),
        }
    }

    fn current_ucs_plane(&self, command: &Command) -> CadResult<WorkPlane> {
        self.workspace
            .viewports
            .get(&command.viewport)
            .map(|viewport| viewport.work_plane)
            .ok_or_else(|| CadError::InvalidInput("unknown viewport".into()))
    }

    fn set_ucs_plane(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        next: WorkPlane,
    ) -> CadResult<()> {
        next.validate()?;
        let viewport = self
            .workspace
            .viewports
            .get_mut(&command.viewport)
            .ok_or_else(|| CadError::InvalidInput("unknown viewport".into()))?;
        viewport.work_plane = next;
        if let Some(name) = session.ucs.matching_name(&next) {
            session.ucs.mark_named(name.to_string());
        } else if plane_is_world(&next) {
            session.ucs.reset_world();
        } else {
            session.ucs.mark_unnamed();
        }
        Ok(())
    }

    fn ucs_report(
        &self,
        session: &SessionState,
        command: &Command,
        name: &str,
    ) -> CadResult<CommandOutcome> {
        let plane = self.current_ucs_plane(command)?;
        let n = plane.normal().unwrap_or(Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        });
        let names: Vec<String> = session
            .ucs
            .named()
            .iter()
            .map(|row| row.name.clone())
            .collect();
        let saved = if names.is_empty() {
            "(none)".to_string()
        } else {
            names.join(", ")
        };
        let current = plane_name(session, &plane);
        Ok(ucs_diag(
            "ucs.report",
            format!(
                "{name}: current UCS `{current}` origin ({:.6}, {:.6}, {:.6}) X ({:.6}, {:.6}, \
                 {:.6}) Y ({:.6}, {:.6}, {:.6}) Z ({:.6}, {:.6}, {:.6}); saved: {saved}",
                plane.origin.x,
                plane.origin.y,
                plane.origin.z,
                plane.u.x,
                plane.u.y,
                plane.u.z,
                plane.v.x,
                plane.v.y,
                plane.v.z,
                n.x,
                n.y,
                n.z
            ),
        ))
    }

    fn ucs_set_world(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let current = self.current_ucs_plane(command)?;
        if plane_is_world(&current) {
            session.ucs.reset_world();
            return Ok(ucs_diag(
                "ucs.world",
                "UCS: the current UCS is already World; nothing changed",
            ));
        }
        session.ucs.push_previous(current);
        self.set_ucs_plane(session, command, WorkPlane::world_xy(0.0))?;
        Ok(ucs_diag(
            "ucs.world",
            "UCS: current UCS is World (origin 0,0,0; X +X; Y +Y)",
        ))
    }

    fn ucs_set_origin(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        local_origin: Point3,
    ) -> CadResult<CommandOutcome> {
        if !is_finite_point(local_origin) {
            return Err(CadError::InvalidInput(
                "ucs.invalid_origin: the UCS origin must be finite".into(),
            ));
        }
        let current = self.current_ucs_plane(command)?;
        // Translation by a local point is relative to the current origin (the
        // local coordinate's own origin component is the delta, not an absolute
        // basis point).
        let normal = current.normal().ok_or_else(|| {
            CadError::InvalidInput("ucs.degenerate: the current UCS has no valid normal".into())
        })?;
        let next = WorkPlane {
            origin: add3(
                add3(
                    add3(current.origin, scale3(current.u, local_origin.x)),
                    scale3(current.v, local_origin.y),
                ),
                scale3(normal, local_origin.z),
            ),
            u: current.u,
            v: current.v,
        };
        session.ucs.push_previous(current);
        self.set_ucs_plane(session, command, next)?;
        Ok(ucs_diag(
            "ucs.origin",
            format!(
                "UCS: origin set to ({:.6}, {:.6}, {:.6}) in world coordinates",
                next.origin.x, next.origin.y, next.origin.z
            ),
        ))
    }

    fn ucs_rotate(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        axis: WorldAxis,
        degrees: f64,
    ) -> CadResult<CommandOutcome> {
        if !degrees.is_finite() {
            return Err(CadError::InvalidInput(
                "ucs.invalid_angle: the rotation angle must be finite".into(),
            ));
        }
        let current = self.current_ucs_plane(command)?;
        let next = current.rotated_local(axis, degrees.to_radians())?;
        session.ucs.push_previous(current);
        self.set_ucs_plane(session, command, next)?;
        Ok(ucs_diag(
            "ucs.rotate",
            format!(
                "UCS: rotated {}° about the local {} axis",
                degrees,
                axis.token()
            ),
        ))
    }

    fn ucs_three_point(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        origin: Point3,
        x_point: Point3,
        y_point: Point3,
    ) -> CadResult<CommandOutcome> {
        let next = WorkPlane::from_three_points(origin, x_point, y_point)?;
        let current = self.current_ucs_plane(command)?;
        session.ucs.push_previous(current);
        self.set_ucs_plane(session, command, next)?;
        Ok(ucs_diag(
            "ucs.three_point",
            format!(
                "UCS: set from 3 points; origin ({:.6}, {:.6}, {:.6})",
                origin.x, origin.y, origin.z
            ),
        ))
    }

    fn ucs_save(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        target: &str,
    ) -> CadResult<CommandOutcome> {
        let plane = self.current_ucs_plane(command)?;
        session.ucs.save(target, plane)?;
        Ok(ucs_diag(
            "ucs.saved",
            format!("UCS: saved current UCS as `{}`", target.trim()),
        ))
    }

    fn ucs_restore(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        target: &str,
    ) -> CadResult<CommandOutcome> {
        let current = self.current_ucs_plane(command)?;
        let next = session.ucs.restore(target)?;
        session.ucs.push_previous(current);
        self.set_ucs_plane(session, command, next)?;
        Ok(ucs_diag(
            "ucs.restored",
            format!("UCS: restored named UCS `{}`", target.trim()),
        ))
    }

    fn ucs_delete(
        &mut self,
        session: &mut SessionState,
        target: &str,
    ) -> CadResult<CommandOutcome> {
        if session.ucs.delete(target) {
            Ok(ucs_diag(
                "ucs.deleted",
                format!("UCS: deleted named UCS `{}`", target.trim()),
            ))
        } else {
            Ok(ucs_diag(
                "ucs.not_found",
                format!(
                    "UCS: no named UCS `{}` exists; nothing deleted",
                    target.trim()
                ),
            ))
        }
    }

    fn ucs_previous(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let Some(previous) = session.ucs.pop_previous() else {
            return Ok(ucs_diag(
                "ucs.previous_empty",
                "UCS: no previous UCS is recorded; nothing changed",
            ));
        };
        self.set_ucs_plane(session, command, previous)?;
        Ok(ucs_diag("ucs.previous", "UCS: restored the previous UCS"))
    }

    /// `UCSICON [ON|OFF|TOGGLE]`: the session icon visibility flag. The status
    /// block carries it to the UI, which draws the live axes indicator.
    pub(crate) fn ucsicon_command(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let next = match &command.payload {
            CommandPayload::None => session.drafting_extras.toggle_ucsicon(),
            CommandPayload::UcsIcon(UcsIconCommand::Toggle) => {
                session.drafting_extras.toggle_ucsicon()
            }
            CommandPayload::UcsIcon(UcsIconCommand::On) => {
                session.drafting_extras.set_ucsicon(true);
                true
            }
            CommandPayload::UcsIcon(UcsIconCommand::Off) => {
                session.drafting_extras.set_ucsicon(false);
                false
            }
            _ => {
                return Err(CadError::InvalidInput(
                    "ucsicon.invalid_payload: UCSICON takes no payload or ON|OFF|TOGGLE".into(),
                ))
            }
        };
        Ok(ucs_diag(
            "ucsicon.toggled",
            format!(
                "UCSICON: UCS icon is now {} (session state only)",
                if next { "ON" } else { "OFF" }
            ),
        ))
    }

    /// `PLAN [CURRENT|UCS|WORLD]`: display the XY plan of the current UCS (or
    /// world XY). World-oriented horizontal planes keep the exact 2D plan path;
    /// a tilted/rotated UCS uses the 3D perspective camera aligned with the UCS
    /// normal because the renderer's 3D path is perspective-only, and reports
    /// `plan.perspective_fallback` instead of claiming orthographic pixels.
    pub(crate) fn plan_aligned_view(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let target = match &command.payload {
            CommandPayload::None => PlanCommand::Current,
            CommandPayload::Plan(target) => *target,
            _ => {
                return Err(CadError::InvalidInput(
                    "plan.invalid_payload: PLAN takes CURRENT/UCS or WORLD".into(),
                ))
            }
        };
        let viewport = self
            .workspace
            .viewports
            .get(&command.viewport)
            .ok_or_else(|| CadError::InvalidInput("unknown viewport".into()))?;
        let plane = match target {
            PlanCommand::Current => viewport.work_plane,
            PlanCommand::World => WorkPlane::world_xy(0.0),
        };
        let logical_size = viewport.logical_size;
        let old_camera = viewport.camera;
        let old_mode = viewport.view_mode;
        if plane.is_world_xy() {
            // Keep the historical top/plan path byte-for-byte (including the
            // existing no-op and ZOOM PREVIOUS semantics).
            let plan_noop = old_mode.kind() == ProjectionKind::TwoD;
            if plan_noop {
                return Ok(CommandOutcome::none());
            }
            self.push_view_snapshot(&command.viewport)?;
            self.apply_standard_view(session, command, StandardView::Top)?;
            return Ok(CommandOutcome::none());
        }
        let normal = plane.normal().ok_or_else(|| {
            CadError::InvalidInput("ucs.degenerate: the current UCS has no valid normal".into())
        })?;
        let bounds_center = self
            .workspace
            .documents
            .get(&command.document)
            .and_then(|document| document.drawing.bounds())
            .map(|(min, max)| Point3 {
                x: (min.x + max.x) * 0.5,
                y: (min.y + max.y) * 0.5,
                z: (min.z + max.z) * 0.5,
            })
            .unwrap_or(plane.origin);
        // Project the framing centre onto the UCS plane so the plane is centred
        // in the viewport.
        let local = plane.local_point(bounds_center);
        let center = plane.world_point(Point3 {
            x: local.x,
            y: local.y,
            z: 0.0,
        });
        let width = logical_size[0].max(1.0);
        let height = logical_size[1].max(1.0);
        let distance = match old_camera.projection {
            Projection::Orthographic { scale } => {
                let world_height = scale * height;
                let fov = camera::DEFAULT_PERSPECTIVE_FOV_RADIANS;
                (world_height * 0.5 / (fov * 0.5).tan()).max(1.0)
            }
            Projection::Perspective { .. } => old_camera.distance().max(1.0),
        };
        let eye = add3(center, scale3(normal, distance));
        let camera = Camera {
            eye,
            target: center,
            up: plane.v,
            projection: Projection::Perspective {
                vertical_fov_radians: camera::DEFAULT_PERSPECTIVE_FOV_RADIANS,
            },
        };
        camera.validate()?;
        let viewport = self.viewport_mut(command)?;
        viewport.push_view_snapshot();
        viewport.camera = camera;
        let saved_2d = old_mode.saved_2d_camera();
        viewport.view_mode = ViewMode2d3d::ThreeD { saved_2d };
        let _ = (width, height);
        Ok(ucs_diag(
            "plan.perspective_fallback",
            "PLAN: the current UCS plane is not world XY; displayed from its normal with a \
             perspective camera (orthographic 3D is not supported by this renderer)",
        ))
    }
}

fn is_finite_point(point: Point3) -> bool {
    point.x.is_finite() && point.y.is_finite() && point.z.is_finite()
}

fn add3(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x + b.x,
        y: a.y + b.y,
        z: a.z + b.z,
    }
}

fn scale3(v: Point3, factor: f64) -> Point3 {
    Point3 {
        x: v.x * factor,
        y: v.y * factor,
        z: v.z * factor,
    }
}
