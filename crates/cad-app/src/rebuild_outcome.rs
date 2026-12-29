use cad_kernel_adapter::{
    execute_solid, BooleanOp, SolidModeler, SolidOperation, SolidOutcome, SolidProduct,
    SolidRequest,
};

/// The final body plus the row values the rebuild actually used.
pub(crate) struct RebuildOutcome {
    pub(crate) brep: BrepData,
    pub(crate) values: Vec<(u32, Option<f64>)>,
}

fn profile_z(profile: &ExtrudeProfile) -> Option<f64> {
    match profile.curves.first()? {
        BrepCurve::Line { start, .. } => Some(start.z),
        BrepCurve::Circle { center, .. } => Some(center.z),
        BrepCurve::Arc { start, .. } => Some(start.z),
        _ => None,
    }
}

fn brep_z_bounds(brep: &BrepData) -> Option<(f64, f64)> {
    let mut min = f64::INFINITY;
    let mut max = f64::NEG_INFINITY;
    for shell in &brep.shells {
        for face in &shell.faces {
            for loop_ in &face.loops {
                for edge in &loop_.edges {
                    let (a, b) = match edge {
                        BrepCurve::Line { start, end } => (*start, *end),
                        BrepCurve::Circle { center, radius, .. } => (
                            Point3 {
                                x: center.x,
                                y: center.y,
                                z: center.z - radius,
                            },
                            Point3 {
                                x: center.x,
                                y: center.y,
                                z: center.z + radius,
                            },
                        ),
                        BrepCurve::Arc { start, end, .. } => (*start, *end),
                        _ => continue,
                    };
                    min = min.min(a.z).min(b.z);
                    max = max.max(a.z).max(b.z);
                }
            }
        }
    }
    (min.is_finite() && max.is_finite() && max > min).then_some((min, max))
}

fn extrude_brep(
    modeler: &dyn SolidModeler,
    stamp: &TaskStamp,
    profile: &ExtrudeProfile,
    distance: f64,
    symmetric: bool,
) -> CadResult<BrepData> {
    let (curves, direction, magnitude) = if symmetric {
        let total = distance.abs();
        (
            translate_curves_z(&profile.curves, -total * 0.5)?,
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            total,
        )
    } else {
        (
            profile.curves.clone(),
            Point3 {
                x: 0.0,
                y: 0.0,
                z: if distance > 0.0 { 1.0 } else { -1.0 },
            },
            distance.abs(),
        )
    };
    let result = execute_solid(
        modeler,
        &SolidRequest {
            stamp: stamp.clone(),
            operation: SolidOperation::ExtrudeProfile {
                profile: &curves,
                direction,
                distance: magnitude,
            },
        },
        &|| false,
    )?;
    match result.outcome {
        SolidOutcome::Success(SolidProduct::Body { brep, .. }) => Ok(brep),
        SolidOutcome::Unsupported { reason } => Err(CadError::Unsupported(format!(
            "{}: {}",
            reason.code, reason.detail
        ))),
        SolidOutcome::Failed { diagnostics } => Err(CadError::Unsupported(format!(
            "solid.kernel_failed: {}",
            crate::app_drawing::solids::kernel_failure_message(&diagnostics)
        ))),
        SolidOutcome::Success(SolidProduct::Mass(_)) => Err(CadError::Invariant(
            "feature.rebuild_mass: the modeler answered an extrusion with mass properties".into(),
        )),
    }
}

fn cut_brep(
    modeler: &dyn SolidModeler,
    stamp: &TaskStamp,
    body: &BrepData,
    profile: &ExtrudeProfile,
    requested: Option<f64>,
    symmetric: bool,
) -> CadResult<(BrepData, f64)> {
    let (min_z, max_z) = brep_z_bounds(body).ok_or_else(|| {
        invalid(
            "feature.rebuild_bounds",
            "the cut target has no finite z extent",
        )
    })?;
    let z = profile_z(profile).ok_or_else(|| {
        invalid(
            "feature.rebuild_profile",
            "the cut profile has no usable plane height",
        )
    })?;
    // A recorded blind depth or symmetric mid-plane width is a user parameter:
    // refuse an invalid historical value with the same rule and code
    // `EXTRUDECUT` uses before the kernel.
    if let Some(value) = requested {
        validate_extrude_cut_depth(value)?;
    }
    let scope = resolve_cut_scope(z, min_z, max_z, requested, symmetric);
    let distance = scope.distance;
    if !(distance.is_finite() && distance > 0.0) {
        return Err(invalid(
            "feature.rebuild_cut",
            format!("the cut distance {distance} is not positive and finite"),
        ));
    }
    let signed = if scope.direction_z > 0.0 {
        distance
    } else {
        -distance
    };
    let cutter = extrude_brep(modeler, stamp, profile, signed, symmetric)?;
    let result = execute_solid(
        modeler,
        &SolidRequest {
            stamp: stamp.clone(),
            operation: SolidOperation::Boolean {
                op: BooleanOp::Subtract,
                left: body,
                right: &cutter,
            },
        },
        &|| false,
    )?;
    let brep = match result.outcome {
        SolidOutcome::Success(SolidProduct::Body { brep, .. }) => brep,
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
        SolidOutcome::Success(SolidProduct::Mass(_)) => {
            return Err(CadError::Invariant(
                "feature.rebuild_mass: the modeler answered the subtract with mass properties"
                    .into(),
            ))
        }
    };
    Ok((brep, distance))
}
