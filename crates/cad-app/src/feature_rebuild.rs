//! Dependency-aware rebuild of one applied-body feature chain.
//!
//! The target body's applied history is a small ordered program: one base
//! EXTRUDE, then EXTRUDECUT/SHELL operations on the same body. Editing any row
//! re-runs the program from the base with the new value and recomputes the
//! downstream rows (cut reach from the current body, shell wall from the row).
//! The final B-rep replaces the body in one transaction; the caller updates the
//! row values with [`RebuildOutcome::values`].
//!
//! This is deliberately **not** a general parametric evaluator: it understands
//! exactly the three operations this build records, refuses a second base
//! extrude/unknown row by name, and refuses a shell whose current body is no
//! longer an axis-aligned box.

use crate::app_extrude::{translate_curves_z, validate_extrude_distance, ExtrudeProfile};
use crate::*;
use cad_domain::{BrepCurve, BrepData, EntityId, Point3, SelectionRef, TaskStamp};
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
    let center = (min_z + max_z) * 0.5;
    let up = z <= center;
    let margin = ((max_z - min_z).abs() * 0.25).max(1.0);
    let distance = if symmetric {
        requested.unwrap_or_else(|| {
            let reach = (max_z - z).abs().max((z - min_z).abs());
            2.0 * (reach + margin)
        })
    } else {
        let reach = if up {
            (max_z - z).abs()
        } else {
            (z - min_z).abs()
        };
        requested.unwrap_or(reach + margin)
    };
    if !(distance.is_finite() && distance > 0.0) {
        return Err(invalid(
            "feature.rebuild_cut",
            format!("the cut distance {distance} is not positive and finite"),
        ));
    }
    let cutter = extrude_brep(
        modeler,
        stamp,
        profile,
        if symmetric {
            distance
        } else if up {
            distance
        } else {
            -distance
        },
        symmetric,
    )?;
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

impl Application {
    /// Re-run the applied chain for one target with an optional edited row.
    pub(crate) fn rebuild_feature_chain(
        &self,
        document: DocumentId,
        target: EntityId,
        source_rows: &[crate::FeatureHistoryRow],
        edit: Option<(u32, f64)>,
        limit: Option<u32>,
        generation: u64,
    ) -> CadResult<RebuildOutcome> {
        let mut rows: Vec<crate::FeatureHistoryRow> = source_rows
            .iter()
            .filter(|row| row.target == target)
            .filter(|row| limit.is_none_or(|limit| row.order <= limit))
            .cloned()
            .collect();
        rows.sort_by_key(|row| row.order);
        let base = rows
            .iter()
            .position(|row| row.operation == cad_db::FeatureOperation::Extrude)
            .ok_or_else(|| {
                invalid(
                    "feature.rebuild_missing_base",
                    format!("body {} has no applied extrude base", target.0),
                )
            })?;
        if rows[..base]
            .iter()
            .any(|row| row.operation != cad_db::FeatureOperation::Extrude)
        {
            return Err(CadError::Unsupported(
                "feature.rebuild_unsupported: rows before the base extrude cannot be rebuilt"
                    .into(),
            ));
        }
        let base_row = rows[base].clone();
        let base_value = match edit {
            Some((order, value)) if order == base_row.order => value,
            _ => base_row.value.ok_or_else(|| {
                invalid("feature.rebuild_value", "the extrude row has no distance")
            })?,
        };
        let base_value = validate_extrude_distance(base_value)?;
        let base_value = if base_row.symmetric {
            base_value.abs()
        } else {
            base_value
        };
        let modeler = self.solid_modeler.clone().ok_or_else(|| {
            CadError::Unsupported(crate::app_drawing::solids::SOLID_MODELER_UNSUPPORTED.into())
        })?;
        if self.solid_boolean_running() {
            return Err(CadError::Unsupported(
                "feature.rebuild_kernel_busy: a solid boolean is running".into(),
            ));
        }
        let stamp = TaskStamp::new(document, generation);
        let profile = self.profile_from_refs(document, &refs_for(document, &base_row.inputs))?;
        let mut brep = extrude_brep(
            modeler.as_ref(),
            &stamp,
            &profile,
            base_value,
            base_row.symmetric,
        )?;
        let mut values = vec![(base_row.order, Some(base_value))];
        for row in rows.iter().skip(base + 1) {
            let edited = edit
                .filter(|(order, _)| *order == row.order)
                .map(|(_, value)| value);
            match row.operation {
                cad_db::FeatureOperation::Extrude => {
                    return Err(CadError::Unsupported(
                        "feature.rebuild_unsupported: a target with more than one base extrude is not modelled"
                            .into(),
                    ))
                }
                cad_db::FeatureOperation::BooleanSubtract => {
                    let profile = self.profile_from_refs(document, &refs_for(document, &row.inputs))?;
                    let (next, distance) =
                        cut_brep(modeler.as_ref(), &stamp, &brep, &profile, edited, row.symmetric)?;
                    brep = next;
                    values.push((row.order, Some(distance)));
                }
                cad_db::FeatureOperation::Shell => {
                    let wall = edited.or(row.value).ok_or_else(|| {
                        invalid("feature.rebuild_value", "the shell row has no wall value")
                    })?;
                    if !(wall.is_finite() && wall > 0.0) {
                        return Err(invalid(
                            "feature.rebuild_shell",
                            format!("the shell wall {wall} is not a positive finite length"),
                        ));
                    }
                    brep = crate::app_shell::rebuild_shell_brep(
                        modeler.as_ref(),
                        stamp.clone(),
                        &brep,
                        wall,
                    )?;
                    values.push((row.order, Some(wall)));
                }
                other => {
                    return Err(CadError::Unsupported(format!(
                        "feature.rebuild_unsupported: {} has no rebuild evaluator",
                        other.as_token()
                    )))
                }
            }
        }
        Ok(RebuildOutcome { brep, values })
    }
}

fn refs_for(document: DocumentId, ids: &[EntityId]) -> Vec<SelectionRef> {
    ids.iter()
        .map(|entity| SelectionRef {
            document,
            entity: *entity,
            instance: cad_domain::InstancePath::default(),
            sub_element: None,
        })
        .collect()
}

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}
