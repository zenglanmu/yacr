//! Dependency-aware rebuild of one applied-body feature chain.
//!
//! The target body's applied history is a small ordered program: one base
//! EXTRUDE, REVOLVE, LOFT or SWEEP, then EXTRUDECUT/SHELL operations on the same body.
//! Editing any row re-runs the program from the base with the new value and
//! replays the downstream rows. A base REVOLVE row replays its recorded inputs
//! (profile geometry plus an optional construction-line axis) and angle through
//! the same `revolve_setup`/`revolve_brep` path the `REVOLVE` command uses; when
//! no construction line is among the inputs it uses the command's default world
//! X axis. A base LOFT row replays its recorded whole-entity profile inputs
//! through the same `app_loft_geom::loft_geometry` path the `LOFT` command uses
//! with the row's `loft_closed` flag (open or closed); the loft base needs no
//! solid modeler, and a legacy loft row without `loft_closed` refuses with
//! `feature.loft_closed_missing` instead of guessing. `FEATUREEDIT <order> LOFT
//! CLOSED|OPEN` edits the base loft row's flag and replays the chain; the
//! historical numeric form still refuses a loft row (`feature.edit_unsupported`),
//! and the chain edit commands (suppress/delete/reorder/rollback) replay it.
//! A base SWEEP row replays its recorded whole-entity
//! profile/path/guide inputs through the same `app_sweep_geom::place` path the
//! `SWEEP` command uses with the row's `sweep_twist` and `sweep_twist_law`
//! settings; a legacy sweep row missing either setting refuses with
//! `feature.sweep_settings_missing` instead of guessing the twist. A single
//! straight untwisted, unguided path extrudes through the kernel and needs the
//! modeler; multi-point, twisted, guided or sampled paths build analytically.
//! A face sub-element profile cannot be restored from a whole-entity id and
//! refuses with the shared plan's own stable `sweep.*` error. `FEATUREEDIT
//! <order> SWEEP TWIST <deg> LAW <0|1|2>` edits the base sweep row's settings
//! and replays the chain; the historical numeric form still refuses a sweep row
//! (`feature.edit_unsupported: sweep has no editable distance or angle`).
//! A `BooleanSubtract` row with `value = Some(depth)` and
//! `symmetric = false` is a blind cut: the recorded depth is kept and the
//! direction follows the current rebuilt body's centroid relative to the
//! profile plane. A row with `value = None` is through-all and recomputes its
//! reach from the current body. A symmetric row keeps its mid-plane cutter
//! (a requested value is the total width; without one the through length is
//! doubled). A shell row replays the opening face recorded on the row
//! (`opening`), falling back to the default `+Z` top opening when the row or a
//! pre-minor-98 archive carries none. The final B-rep replaces the body in one
//! transaction; the caller
//! updates the row values with [`RebuildOutcome::values`].
//!
//! This is deliberately **not** a general parametric evaluator: it understands
//! exactly the two downstream operations this build records, refuses a second
//! base (extrude, revolve, loft or sweep)/unknown row by name, and refuses a
//! shell whose current body is no longer an axis-aligned box. A chain with no
//! extrude, revolve, loft or sweep base refuses with `feature.rebuild_missing_base`.

use crate::app_extrude::{
    resolve_cut_scope, translate_curves_z, validate_extrude_cut_depth, validate_extrude_distance,
    ExtrudeProfile,
};
use crate::app_revolve::{revolve_brep, validate_revolve_angle, DEFAULT_REVOLVE_AXIS_CODE};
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
            .position(|row| {
                matches!(
                    row.operation,
                    cad_db::FeatureOperation::Extrude
                        | cad_db::FeatureOperation::Revolve
                        | cad_db::FeatureOperation::Loft
                        | cad_db::FeatureOperation::Sweep
                )
            })
            .ok_or_else(|| {
                invalid(
                    "feature.rebuild_missing_base",
                    format!(
                        "body {} has no applied extrude, revolve, loft or sweep base",
                        target.0
                    ),
                )
            })?;
        if rows[..base].iter().any(|row| {
            !matches!(
                row.operation,
                cad_db::FeatureOperation::Extrude
                    | cad_db::FeatureOperation::Revolve
                    | cad_db::FeatureOperation::Loft
                    | cad_db::FeatureOperation::Sweep
            )
        }) {
            return Err(CadError::Unsupported(
                "feature.rebuild_unsupported: rows before the base extrude, revolve, loft or \
                 sweep cannot be rebuilt"
                    .into(),
            ));
        }
        let base_row = rows[base].clone();
        if base_row.operation == cad_db::FeatureOperation::Loft {
            if base_row.loft_closed.is_none() {
                return Err(invalid(
                    "feature.loft_closed_missing",
                    format!(
                        "the loft base row {} has no loft_closed flag; refusing to guess \
                         whether the profiles were lofted open or closed",
                        base_row.order
                    ),
                ));
            }
            if base_row.symmetric {
                return Err(invalid(
                    "feature.rebuild_value",
                    "the loft base row cannot be symmetric",
                ));
            }
            if edit.is_some_and(|(order, _)| order == base_row.order) {
                return Err(CadError::Unsupported(
                    "feature.edit_unsupported: loft has no editable distance or angle".into(),
                ));
            }
        }
        if base_row.operation == cad_db::FeatureOperation::Sweep {
            if base_row.sweep_twist.is_none() || base_row.sweep_twist_law.is_none() {
                return Err(invalid(
                    "feature.sweep_settings_missing",
                    format!(
                        "the sweep base row {} has no sweep_twist and sweep_twist_law settings; \
                         refusing to guess the sweep twist",
                        base_row.order
                    ),
                ));
            }
            if base_row.symmetric {
                return Err(invalid(
                    "feature.rebuild_value",
                    "the sweep base row cannot be symmetric",
                ));
            }
            if edit.is_some_and(|(order, _)| order == base_row.order) {
                return Err(CadError::Unsupported(
                    "feature.edit_unsupported: sweep has no editable distance or angle".into(),
                ));
            }
        }
        let edited_base =
            edit.and_then(|(order, value)| (order == base_row.order).then_some(value));
        let base_value: Option<f64> = match base_row.operation {
            cad_db::FeatureOperation::Extrude => {
                let base_value = match edited_base {
                    Some(value) => value,
                    None => base_row.value.ok_or_else(|| {
                        invalid("feature.rebuild_value", "the extrude row has no distance")
                    })?,
                };
                let value = validate_extrude_distance(base_value)?;
                Some(if base_row.symmetric {
                    value.abs()
                } else {
                    value
                })
            }
            cad_db::FeatureOperation::Revolve => {
                let base_value = match edited_base {
                    Some(value) => value,
                    None => base_row.value.ok_or_else(|| {
                        invalid("feature.rebuild_value", "the revolve row has no angle")
                    })?,
                };
                if base_row.symmetric {
                    return Err(invalid(
                        "feature.rebuild_value",
                        "the revolve base row cannot be symmetric",
                    ));
                }
                Some(validate_revolve_angle(base_value)?)
            }
            cad_db::FeatureOperation::Loft => None,
            cad_db::FeatureOperation::Sweep => None,
            _ => unreachable!("the base row was found as an extrude, revolve, loft or sweep row"),
        };
        let modeler = self.solid_modeler.clone();
        // The loft base and the multi-station sweep base build their B-reps
        // analytically and need no modeler; an extrude/revolve base, a
        // single-segment sweep base (handled in its dispatch below) and every
        // downstream cut/shell keep the old eager refusal where they need one.
        if !matches!(
            base_row.operation,
            cad_db::FeatureOperation::Loft | cad_db::FeatureOperation::Sweep
        ) && modeler.is_none()
        {
            return Err(CadError::Unsupported(
                crate::app_drawing::solids::SOLID_MODELER_UNSUPPORTED.into(),
            ));
        }
        if self.solid_boolean_running() {
            return Err(CadError::Unsupported(
                "feature.rebuild_kernel_busy: a solid boolean is running".into(),
            ));
        }
        let stamp = TaskStamp::new(document, generation);
        let mut brep = match base_row.operation {
            cad_db::FeatureOperation::Extrude => {
                let modeler = require_modeler(&modeler)?;
                let distance = base_value.ok_or_else(|| {
                    invalid("feature.rebuild_value", "the extrude row has no distance")
                })?;
                let profile =
                    self.profile_from_refs(document, &refs_for(document, &base_row.inputs))?;
                extrude_brep(
                    modeler.as_ref(),
                    &stamp,
                    &profile,
                    distance,
                    base_row.symmetric,
                )?
            }
            cad_db::FeatureOperation::Revolve => {
                let modeler = require_modeler(&modeler)?;
                let angle = base_value.ok_or_else(|| {
                    invalid("feature.rebuild_value", "the revolve row has no angle")
                })?;
                let setup = self.revolve_setup(
                    document,
                    &refs_for(document, &base_row.inputs),
                    DEFAULT_REVOLVE_AXIS_CODE,
                )?;
                let (brep, _) = revolve_brep(modeler.as_ref(), &stamp, &setup, angle)?;
                brep
            }
            cad_db::FeatureOperation::Loft => {
                let closed = base_row.loft_closed.ok_or_else(|| {
                    invalid(
                        "feature.loft_closed_missing",
                        format!(
                            "the loft base row {} has no loft_closed flag; refusing to guess \
                             whether the profiles were lofted open or closed",
                            base_row.order
                        ),
                    )
                })?;
                let drawing = self.drawing(document)?;
                crate::app_loft_geom::rebuild_loft_brep(drawing, &base_row.inputs, closed)?
            }
            cad_db::FeatureOperation::Sweep => {
                let twist_degrees = base_row.sweep_twist.ok_or_else(|| {
                    invalid(
                        "feature.sweep_settings_missing",
                        format!(
                            "the sweep base row {} has no sweep_twist setting; refusing to \
                             guess the sweep twist",
                            base_row.order
                        ),
                    )
                })?;
                let law_number = base_row.sweep_twist_law.ok_or_else(|| {
                    invalid(
                        "feature.sweep_settings_missing",
                        format!(
                            "the sweep base row {} has no sweep_twist_law setting; refusing to \
                             guess the sweep twist law",
                            base_row.order
                        ),
                    )
                })?;
                let drawing = self.drawing(document)?;
                let placed = crate::app_sweep_geom::place(
                    drawing,
                    document,
                    &refs_for(document, &base_row.inputs),
                    twist_degrees,
                    law_number,
                )?;
                if placed.is_multi() {
                    placed.multi_brep()?.0
                } else {
                    let modeler = require_modeler(&modeler)?;
                    placed.single_brep(modeler.as_ref(), stamp.clone())?.0
                }
            }
            _ => unreachable!("the base row was found as an extrude, revolve, loft or sweep row"),
        };
        let mut values = if matches!(
            base_row.operation,
            cad_db::FeatureOperation::Loft | cad_db::FeatureOperation::Sweep
        ) {
            Vec::new()
        } else {
            vec![(base_row.order, base_value)]
        };
        for row in rows.iter().skip(base + 1) {
            let edited = edit
                .filter(|(order, _)| *order == row.order)
                .map(|(_, value)| value);
            match row.operation {
                cad_db::FeatureOperation::Extrude
                | cad_db::FeatureOperation::Revolve
                | cad_db::FeatureOperation::Loft
                | cad_db::FeatureOperation::Sweep => {
                    return Err(CadError::Unsupported(
                        "feature.rebuild_unsupported: a target with more than one base feature is not modelled"
                            .into(),
                    ))
                }
                cad_db::FeatureOperation::BooleanSubtract => {
                    let modeler = require_modeler(&modeler)?;
                    let profile = self.profile_from_refs(document, &refs_for(document, &row.inputs))?;
                    // A non-symmetric row's recorded value is the blind depth;
                    // a symmetric row's value is its mid-plane total width.
                    // `FEATUREEDIT` on the cut row overrides either one.
                    let requested = if row.symmetric {
                        edited
                    } else {
                        edited.or(row.value)
                    };
                    let (next, distance) = cut_brep(
                        modeler.as_ref(),
                        &stamp,
                        &brep,
                        &profile,
                        requested,
                        row.symmetric,
                    )?;
                    brep = next;
                    // Keep a through-all row as through-all (`None`) so a
                    // later rebuild recomputes its reach again; blind and
                    // symmetric rows keep their explicit distance.
                    let stored = if row.symmetric || requested.is_some() {
                        Some(distance)
                    } else {
                        None
                    };
                    values.push((row.order, stored));
                }
                cad_db::FeatureOperation::Shell => {
                    let modeler = require_modeler(&modeler)?;
                    let wall = edited.or(row.value).ok_or_else(|| {
                        invalid("feature.rebuild_value", "the shell row has no wall value")
                    })?;
                    if !(wall.is_finite() && wall > 0.0) {
                        return Err(invalid(
                            "feature.rebuild_shell",
                            format!("the shell wall {wall} is not a positive finite length"),
                        ));
                    }
                    let opening = match row.opening.as_deref() {
                        None => crate::app_shell::DEFAULT_OPENING,
                        Some(label) => {
                            crate::app_shell::parse_opening_label(label).ok_or_else(|| {
                                invalid(
                                    "feature.rebuild_shell_opening",
                                    format!("the shell row names unknown opening face {label:?}"),
                                )
                            })?
                        }
                    };
                    brep = crate::app_shell::rebuild_shell_brep(
                        modeler.as_ref(),
                        stamp.clone(),
                        &brep,
                        wall,
                        opening,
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

fn require_modeler(modeler: &Option<Arc<dyn SolidModeler>>) -> CadResult<Arc<dyn SolidModeler>> {
    modeler.clone().ok_or_else(|| {
        CadError::Unsupported(crate::app_drawing::solids::SOLID_MODELER_UNSUPPORTED.into())
    })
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
