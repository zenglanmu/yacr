//! `REVOLVE`: one selected closed planar profile revolved into a new exact solid.
//!
//! The profile selection and its validation are the same as `EXTRUDE`
//! (`Application::profile_from_refs`): a closed LINE chain, a closed straight
//! LWPOLYLINE or one CIRCLE in an XY-parallel plane. The axis is a **world** X/Y/Z
//! through the origin and the angle is the session typed channel in degrees; the
//! profile is revolved right-handed. The result is a new `AcDb3dSolid`; the
//! profile rows stay exactly as they were.
//!
//! The modeler is asked for `SolidOperation::RevolveProfile`. A profile the kernel
//! cannot close/revolve is a named `Unsupported` from the seam, never an
//! approximate body. Evidence boundary: `cad-app` links no kernel, so the command
//! contracts use a fake modeler; the real revolution is
//! `cad-kernel-solidcore/tests/revolve_profile.rs`.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_kernel_adapter::{execute_solid, SolidOperation, SolidOutcome, SolidProduct, SolidRequest};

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

impl Application {
    /// `REVOLVE`: revolve the selected closed profile about a world axis.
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
        let axis = revolve_axis(
            session
                .tool_parameter(ToolParameter::RevolveAxis)
                .number()
                .unwrap_or(0.0),
        )?;
        let profile = self.profile_from_refs(command.document, refs)?;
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
        let radians = angle.to_radians().min(std::f64::consts::TAU);
        let request = SolidRequest {
            stamp: TaskStamp::new(command.document, session.generation),
            operation: SolidOperation::RevolveProfile {
                profile: &profile.curves,
                origin: Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                },
                axis,
                angle: radians,
            },
        };
        let result = execute_solid(modeler.as_ref(), &request, &|| false)?;
        let (brep, kernel_diagnostics) = match result.outcome {
            SolidOutcome::Success(SolidProduct::Body { brep, diagnostics }) => (brep, diagnostics),
            SolidOutcome::Success(SolidProduct::Mass(_)) => {
                return Err(CadError::Invariant(
                    "revolve.unexpected_mass: the modeler answered a revolution with mass \
                     properties"
                        .into(),
                ))
            }
            SolidOutcome::Unsupported { reason } => {
                return Err(CadError::Unsupported(format!(
                    "{}: {}",
                    reason.code, reason.detail
                )))
            }
            SolidOutcome::Failed { diagnostics } => {
                return Err(CadError::Unsupported(format!(
                    "solid.kernel_failed: {}",
                    crate::app_drawing::solids::kernel_failure_message(&diagnostics)
                )))
            }
        };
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
        outcome.diagnostics.push(Diagnostic {
            object: outcome.objects.first().copied(),
            code: "revolve.applied".into(),
            message: format!(
                "REVOLVE: revolved the selected {} profile by {angle} degrees about the world axis",
                profile.description
            ),
        });
        Ok(outcome)
    }
}
