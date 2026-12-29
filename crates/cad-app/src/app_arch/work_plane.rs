//! BIM work-plane session commands: `WORKPLANESET` and `WORKPLANESHOW`.
//!
//! `WORKPLANESET <X|Y|Z> <offset>` sets the active viewport's authoritative
//! [`WorkPlane`] to a world-axis-aligned plane:
//!
//! * `Z`: origin `(0, 0, offset)`, U `+X`, V `+Y` (normal `+Z`);
//! * `X`: origin `(offset, 0, 0)`, U `+Y`, V `+Z` (normal `+X`);
//! * `Y`: origin `(0, offset, 0)`, U `+X`, V `+Z` (normal `-Y`).
//!
//! The `Y` basis is right-handed (`U × V = -Y`); the plane is a *work plane*,
//! not a named UCS, so its local Z points along `-Y`.
//!
//! `WORKPLANESHOW [ON|OFF|TOGGLE]` flips the session-only flag projected as
//! `cad_status.ucs.workPlaneVisible`; the UI draws the work-plane grid from
//! the active viewport's work plane and the live camera, so the flag has a real
//! display consumer rather than being a dead bit.
//!
//! Both commands are session/view state only: they never write `cad-db`, bump
//! a revision, record undo or schedule a `ChangeSet`, so Viewer mode admits
//! them. A failed validation changes nothing.

use crate::command_payload::WorkPlaneShowInput;

use super::*;

fn invalid_work_plane(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

fn work_plane_outcome(code: &str, message: String) -> CommandOutcome {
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WorkPlaneAxis {
    X,
    Y,
    Z,
}

impl WorkPlaneAxis {
    fn parse(axis: &str) -> CadResult<Self> {
        match axis.trim().to_ascii_uppercase().as_str() {
            "X" => Ok(Self::X),
            "Y" => Ok(Self::Y),
            "Z" => Ok(Self::Z),
            other => Err(invalid_work_plane(
                "workplaneset.argument",
                format!("the axis must be X, Y or Z, got {other:?}"),
            )),
        }
    }

    fn token(self) -> &'static str {
        match self {
            Self::X => "X",
            Self::Y => "Y",
            Self::Z => "Z",
        }
    }

    /// The world-axis-aligned work plane at `offset` along this axis.
    fn plane(self, offset: f64) -> WorkPlane {
        let origin = match self {
            Self::X => Point3 {
                x: offset,
                y: 0.0,
                z: 0.0,
            },
            Self::Y => Point3 {
                x: 0.0,
                y: offset,
                z: 0.0,
            },
            Self::Z => Point3 {
                x: 0.0,
                y: 0.0,
                z: offset,
            },
        };
        let (u, v) = match self {
            Self::X => (
                Point3 {
                    x: 0.0,
                    y: 1.0,
                    z: 0.0,
                },
                Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 1.0,
                },
            ),
            // Right-handed: U × V = -Y.
            Self::Y => (
                Point3 {
                    x: 1.0,
                    y: 0.0,
                    z: 0.0,
                },
                Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 1.0,
                },
            ),
            Self::Z => (
                Point3 {
                    x: 1.0,
                    y: 0.0,
                    z: 0.0,
                },
                Point3 {
                    x: 0.0,
                    y: 1.0,
                    z: 0.0,
                },
            ),
        };
        WorkPlane { origin, u, v }
    }
}

fn is_origin_zero(plane: &WorkPlane) -> bool {
    plane.origin.x.abs() <= 1e-12 && plane.origin.y.abs() <= 1e-12 && plane.origin.z.abs() <= 1e-12
}

/// Keep the session UCS display name in step with the new active plane.
///
/// The plane itself is authoritative on the viewport; the name is display /
/// `UCS`-report metadata only. A plane matching a saved UCS takes its name,
/// world XY at the origin is `World`, and any other axis plane is `*UNNAMED*`.
fn sync_ucs_name(session: &mut SessionState, plane: &WorkPlane) {
    if let Some(name) = session.ucs.matching_name(plane).map(str::to_string) {
        session.ucs.mark_named(name);
    } else if plane.is_world_xy() && is_origin_zero(plane) {
        session.ucs.reset_world();
    } else {
        session.ucs.mark_unnamed();
    }
}

impl Application {
    /// `WORKPLANESET <X|Y|Z> <offset>`.
    pub(crate) fn work_plane_set_command(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::WorkPlaneSet(input)) => input,
            _ => {
                return Err(invalid_work_plane(
                    "workplaneset.argument",
                    "WORKPLANESET takes <X|Y|Z> <offset>",
                ));
            }
        };
        let axis = WorkPlaneAxis::parse(&input.axis)?;
        if !input.offset.is_finite() {
            return Err(invalid_work_plane(
                "workplaneset.offset",
                format!("the offset must be finite, got {}", input.offset),
            ));
        }
        let next = axis.plane(input.offset);
        // The axis-construction above is always an orthonormal right-handed
        // frame; validate before touching the viewport so a future edit cannot
        // commit a degenerate plane.
        next.validate()?;
        let current = self
            .workspace
            .viewports
            .get(&command.viewport)
            .map(|viewport| viewport.work_plane)
            .ok_or_else(|| CadError::InvalidInput("unknown viewport".into()))?;
        if current != next {
            session.ucs.push_previous(current);
        }
        let viewport = self
            .workspace
            .viewports
            .get_mut(&command.viewport)
            .ok_or_else(|| CadError::InvalidInput("unknown viewport".into()))?;
        viewport.work_plane = next;
        sync_ucs_name(session, &next);
        let normal = next.normal().unwrap_or(Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        });
        Ok(work_plane_outcome(
            "workplaneset.applied",
            format!(
                "WORKPLANESET: axis {} offset {:.6} set the active viewport work plane to \
                 origin ({:.6}, {:.6}, {:.6}), U ({:.6}, {:.6}, {:.6}), V ({:.6}, {:.6}, {:.6}), \
                 N ({:.6}, {:.6}, {:.6}); session/view state only (no entity change)",
                axis.token(),
                input.offset,
                next.origin.x,
                next.origin.y,
                next.origin.z,
                next.u.x,
                next.u.y,
                next.u.z,
                next.v.x,
                next.v.y,
                next.v.z,
                normal.x,
                normal.y,
                normal.z,
            ),
        ))
    }

    /// `WORKPLANESHOW [ON|OFF|TOGGLE]` (bare = toggle).
    pub(crate) fn work_plane_show_command(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let visible = match &command.payload {
            CommandPayload::None => session.view_extras.toggle_work_plane_visible(),
            CommandPayload::Architecture(ArchCommand::WorkPlaneShow(WorkPlaneShowInput::On)) => {
                session.view_extras.set_work_plane_visible(true);
                true
            }
            CommandPayload::Architecture(ArchCommand::WorkPlaneShow(WorkPlaneShowInput::Off)) => {
                session.view_extras.set_work_plane_visible(false);
                false
            }
            CommandPayload::Architecture(ArchCommand::WorkPlaneShow(
                WorkPlaneShowInput::Toggle,
            )) => session.view_extras.toggle_work_plane_visible(),
            _ => {
                return Err(invalid_work_plane(
                    "workplaneshow.argument",
                    "WORKPLANESHOW takes ON, OFF or TOGGLE (bare toggles)",
                ));
            }
        };
        Ok(work_plane_outcome(
            "workplaneshow.applied",
            format!(
                "WORKPLANESHOW: work plane grid is now {} (session state only; the UI projects \
                 the active work plane from cad_status.ucs)",
                if visible { "ON" } else { "OFF" }
            ),
        ))
    }
}
