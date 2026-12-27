//! `REVOLVE`: one selected closed planar profile revolved into a new exact solid.
//!
//! The profile selection and its validation are the same as `EXTRUDE`
//! (`Application::profile_from_refs`): a closed LINE chain, a closed straight
//! LWPOLYLINE or one CIRCLE in an XY-parallel plane. The axis is either:
//!
//! * **one selected construction LINE** (a centerline) in the same top-level
//!   model space and profile plane: its start is the axis origin and its
//!   direction is normalized to the unit axis; the selection must contain at
//!   most one such line (`revolve.axis_ambiguous` otherwise). When one is
//!   selected the `RevolveAxis` tool parameter is **ignored** (not even
//!   validated);
//! * otherwise the **world** X/Y/Z axis through the origin named by the
//!   `RevolveAxis` tool parameter (0/1/2), exactly as before.
//!
//! The angle is the session typed channel in degrees; the profile is revolved
//! right-handed. A construction axis must lie in the profile plane
//! (`revolve.axis_plane`), have finite distinct endpoints (`revolve.axis_invalid`)
//! and is otherwise passed to the kernel unchanged — whether an axis that
//! crosses the profile interior is accepted is the kernel's answer, not a
//! command-layer pre-check. The result is a new `AcDb3dSolid`; the profile rows
//! (including the construction LINE) stay exactly as they were.
//!
//! The modeler is asked for `SolidOperation::RevolveProfile`. A profile the kernel
//! cannot close/revolve is a named `Unsupported` from the seam, never an
//! approximate body. Evidence boundary: `cad-app` links no kernel, so the command
//! contracts use a fake modeler; the real revolution is
//! `cad-kernel-solidcore/tests/revolve_profile.rs`.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::app_extrude::profile_plane_z;
use cad_kernel_adapter::{execute_solid, SolidOperation, SolidOutcome, SolidProduct, SolidRequest};

/// Tolerance for the axis endpoints' Z against the profile plane's Z.
const AXIS_PLANE_TOLERANCE: f64 = 1e-9;

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

/// The valid revolve angle in degrees: `(0, 360]`.
pub(crate) fn validate_revolve_angle(value: f64) -> CadResult<f64> {
    if value.is_finite() && value > 0.0 && value <= 360.0 {
        return Ok(value);
    }
    Err(invalid(
        "revolve.angle_invalid",
        format!("the revolve angle must be finite and in (0, 360] degrees, got {value}"),
    ))
}

/// The world axis code used when no construction line is selected.
///
/// `REVOLVE` falls back to this code (X) when the `RevolveAxis` tool parameter
/// is unset; a feature-history rebuild uses the same default because the
/// persisted row stores only the inputs and the angle.
pub(crate) const DEFAULT_REVOLVE_AXIS_CODE: f64 = 0.0;

/// The world axis a code `0`/`1`/`2` names.
fn revolve_axis(code: f64) -> CadResult<Point3> {
    match code as i64 {
        0 => Ok(Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        }),
        1 => Ok(Point3 {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        }),
        2 => Ok(Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        }),
        _ => Err(invalid(
            "revolve.axis_invalid",
            format!("the revolve axis code must be 0 (X), 1 (Y) or 2 (Z), got {code}"),
        )),
    }
}

/// One selected top-level model-space construction LINE offered as the axis.
struct RevolveAxisCandidate {
    start: Point3,
    end: Point3,
}

/// The chosen revolution axis: a world parameter or a selected construction line.
enum RevolveAxisChoice {
    World(Point3),
    Construction {
        line: RevolveAxisCandidate,
        origin: Point3,
        direction: Point3,
    },
}

/// A construction LINE as `(origin, unit_direction)`.
///
/// A non-finite coordinate or a zero-length segment is the stable
/// `revolve.axis_invalid` refusal.
fn construction_axis(line: &RevolveAxisCandidate) -> CadResult<(Point3, Point3)> {
    let finite = [
        line.start.x,
        line.start.y,
        line.start.z,
        line.end.x,
        line.end.y,
        line.end.z,
    ]
    .into_iter()
    .all(|value| value.is_finite());
    let delta = Point3 {
        x: line.end.x - line.start.x,
        y: line.end.y - line.start.y,
        z: line.end.z - line.start.z,
    };
    let length = (delta.x * delta.x + delta.y * delta.y + delta.z * delta.z).sqrt();
    if !finite || !length.is_finite() || length <= 0.0 {
        return Err(invalid(
            "revolve.axis_invalid",
            "the selected construction line must have finite, distinct endpoints to serve as the \
             revolve axis",
        ));
    }
    Ok((
        line.start,
        Point3 {
            x: delta.x / length,
            y: delta.y / length,
            z: delta.z / length,
        },
    ))
}

/// The resolved geometry of one revolution: one closed XY-parallel profile and
/// its chosen axis.
///
/// [`Application::revolve_setup`] is the single place that turns selected rows
/// into this shape, so the `REVOLVE` command and the feature-history rebuild
/// apply exactly the same profile rules, construction-axis identification,
/// world-axis fallback and axis-in-profile-plane check.
pub(crate) struct RevolveSetup {
    pub(crate) profile: crate::app_extrude::ExtrudeProfile,
    pub(crate) origin: Point3,
    pub(crate) axis: Point3,
    /// True when a selected construction LINE supplied the axis; false for the
    /// world axis through the origin.
    pub(crate) construction: bool,
}

impl Application {
    /// The selected top-level model-space construction LINEs in `refs`.
    ///
    /// Only a construction `LINE` row of this document in the top-level model
    /// space is an axis candidate. Foreign-document, instance and sub-element
    /// references are left to `profile_from_refs`, which keeps its own rules
    /// and refusals for them; a construction row of another geometry kind is
    /// simply skipped by the profile builder and is not an axis either.
    fn revolve_axis_candidates(
        &self,
        document: DocumentId,
        refs: &[SelectionRef],
    ) -> Vec<RevolveAxisCandidate> {
        let Some(state) = self.workspace.documents.get(&document) else {
            return Vec::new();
        };
        let drawing = state.drawing.as_ref();
        let mut seen: Vec<EntityId> = Vec::new();
        let mut candidates = Vec::new();
        for reference in refs {
            if reference.document != document
                || !reference.instance.0.is_empty()
                || reference.sub_element.is_some()
                || seen.contains(&reference.entity)
            {
                continue;
            }
            seen.push(reference.entity);
            let Some(entity) = drawing.entity(reference.entity) else {
                continue;
            };
            if entity.space != SpaceId::Model
                || !drawing.entity_render_attributes(entity.id).construction
            {
                continue;
            }
            if let SemanticGeometry::Line { start, end } = &entity.geometry {
                candidates.push(RevolveAxisCandidate {
                    start: *start,
                    end: *end,
                });
            }
        }
        candidates
    }

    /// Resolve one selection into its closed profile and revolution axis.
    ///
    /// `world_axis_code` is the `0`/`1`/`2` world-axis parameter and is only
    /// consulted when the selection contains no construction LINE (a selected
    /// construction line overrides it, exactly like the command).
    pub(crate) fn revolve_setup(
        &self,
        document: DocumentId,
        refs: &[SelectionRef],
        world_axis_code: f64,
    ) -> CadResult<RevolveSetup> {
        let candidates = self.revolve_axis_candidates(document, refs);
        if candidates.len() > 1 {
            return Err(invalid(
                "revolve.axis_ambiguous",
                "select at most one construction line as the revolve axis",
            ));
        }
        let choice = match candidates.into_iter().next() {
            Some(line) => {
                let (origin, direction) = construction_axis(&line)?;
                RevolveAxisChoice::Construction {
                    line,
                    origin,
                    direction,
                }
            }
            None => RevolveAxisChoice::World(revolve_axis(world_axis_code)?),
        };
        let profile = self.profile_from_refs(document, refs)?;
        let (origin, axis, construction) = match choice {
            RevolveAxisChoice::Construction {
                line,
                origin,
                direction,
            } => {
                let Some(plane_z) = profile_plane_z(&profile) else {
                    return Err(invalid(
                        "revolve.axis_plane",
                        "the revolve axis must lie in the profile plane",
                    ));
                };
                if (line.start.z - plane_z).abs() > AXIS_PLANE_TOLERANCE
                    || (line.end.z - plane_z).abs() > AXIS_PLANE_TOLERANCE
                {
                    return Err(invalid(
                        "revolve.axis_plane",
                        "the revolve axis must lie in the profile plane",
                    ));
                }
                (origin, direction, true)
            }
            RevolveAxisChoice::World(axis) => (
                Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                },
                axis,
                false,
            ),
        };
        Ok(RevolveSetup {
            profile,
            origin,
            axis,
            construction,
        })
    }

    /// `REVOLVE`: revolve the selected closed profile about a world or
    /// construction-line axis.
    pub(crate) fn revolve_selected_profile(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let refs = match &command.payload {
            CommandPayload::ProfileRefs(refs) => refs.as_slice(),
            _ => {
                return Err(invalid(
                    "revolve.requires_profile",
                    "REVOLVE takes the host-built ProfileRefs payload; it is started by its \
                     pre-selection tool, never a bare typed line",
                ))
            }
        };
        let angle = validate_revolve_angle(
            session
                .tool_parameter(ToolParameter::RevolveAngle)
                .number()
                .unwrap_or(360.0),
        )?;
        let setup = self.revolve_setup(
            command.document,
            refs,
            session
                .tool_parameter(ToolParameter::RevolveAxis)
                .number()
                .unwrap_or(DEFAULT_REVOLVE_AXIS_CODE),
        )?;
        let Some(modeler) = self.solid_modeler.clone() else {
            return Err(CadError::Unsupported(
                crate::app_drawing::solids::SOLID_MODELER_UNSUPPORTED.into(),
            ));
        };
        if self.solid_boolean_running() {
            return Err(CadError::Unsupported(
                "revolve.kernel_busy: a solid boolean is running; wait for it to settle before \
                 revolving"
                    .into(),
            ));
        }
        let stamp = TaskStamp::new(command.document, session.generation);
        let (brep, kernel_diagnostics) = revolve_brep(modeler.as_ref(), &stamp, &setup, angle)?;
        let body = crate::app_drawing::solids::solid_body(brep, self.solid_tessellator.as_deref())?;
        let mut outcome = self.commit_new_entity_typed(
            session,
            command,
            SemanticGeometry::Body3d(Box::new(body)),
            crate::app_drawing::solids::SOLID_TYPE_KEY,
            "revolve profile",
        )?;
        outcome.diagnostics.extend(kernel_diagnostics);
        if let Some(object) = outcome.objects.first() {
            let inputs: Vec<cad_domain::EntityId> =
                refs.iter().map(|reference| reference.entity).collect();
            crate::feature_history::record(
                &mut session.feature_history,
                cad_db::FeatureOperation::Revolve,
                cad_domain::EntityId(object.0),
                inputs,
                Some(angle),
            );
        }
        let axis_label = if setup.construction {
            "the selected construction line"
        } else {
            "the world axis"
        };
        outcome.diagnostics.push(Diagnostic {
            object: outcome.objects.first().copied(),
            code: "revolve.applied".into(),
            message: format!(
                "REVOLVE: revolved the selected {} profile by {angle} degrees about {axis_label}",
                setup.profile.description,
            ),
        });
        Ok(outcome)
    }
}

/// Run one `RevolveProfile` request and map the kernel outcome to an exact
/// body plus the kernel's non-fatal diagnostics.
///
/// Shared by the `REVOLVE` command and the feature-history rebuild so both send
/// the same request shape and translate kernel refusals identically.
pub(crate) fn revolve_brep(
    modeler: &dyn cad_kernel_adapter::SolidModeler,
    stamp: &TaskStamp,
    setup: &RevolveSetup,
    angle_deg: f64,
) -> CadResult<(BrepData, Vec<Diagnostic>)> {
    let radians = angle_deg.to_radians().min(std::f64::consts::TAU);
    let request = SolidRequest {
        stamp: stamp.clone(),
        operation: SolidOperation::RevolveProfile {
            profile: &setup.profile.curves,
            origin: setup.origin,
            axis: setup.axis,
            angle: radians,
        },
    };
    let result = execute_solid(modeler, &request, &|| false)?;
    match result.outcome {
        SolidOutcome::Success(SolidProduct::Body { brep, diagnostics }) => Ok((brep, diagnostics)),
        SolidOutcome::Success(SolidProduct::Mass(_)) => Err(CadError::Invariant(
            "revolve.unexpected_mass: the modeler answered a revolution with mass properties"
                .into(),
        )),
        SolidOutcome::Unsupported { reason } => Err(CadError::Unsupported(format!(
            "{}: {}",
            reason.code, reason.detail
        ))),
        SolidOutcome::Failed { diagnostics } => Err(CadError::Unsupported(format!(
            "solid.kernel_failed: {}",
            crate::app_drawing::solids::kernel_failure_message(&diagnostics)
        ))),
    }
}
