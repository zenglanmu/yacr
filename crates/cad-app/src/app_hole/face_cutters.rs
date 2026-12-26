//! Shared `CBORE`/`CSINK` validation and the local-frame face-normal cutters.
//!
//! The explicit-centre, `POINT` and `FACE` forms share one validation pass, so
//! a directly built payload carrying both options, a counterbore/countersink
//! that is not wider than the main hole, or a feature that is too deep for a
//! blind hole refuses by the same stable code before any kernel work. A `FACE`
//! feature cutter is built in the same local frame as the plain face hole:
//! circle or cone at the origin with the cut along local `-Z`, mapped by
//! `T = translation(centroid) * rotation_between((0, 0, -1), inward)` and
//! subtracted. The counterbore cylinder or countersink cone is cut first, then
//! the main cylinder.

use super::*;

/// The validated optional feature pair shared by all `HOLE` forms.
pub(super) struct HoleFeatures {
    pub(super) counterbore: Option<HoleCounterbore>,
    pub(super) countersink: Option<HoleCountersink>,
    pub(super) countersink_height: Option<f64>,
}

/// Validate `counterbore`/`countersink` (mutually exclusive, wider than the
/// main hole, positive/in-bounds, shallower than a blind hole). The exact
/// refusal codes and messages are the ones the explicit-centre form already
/// used; the `FACE` form calls the same pass before selecting the face or
/// touching the modeler.
pub(super) fn validate_features(input: HoleInput) -> CadResult<HoleFeatures> {
    if input.counterbore.is_some() && input.countersink.is_some() {
        return Err(invalid(
            "hole.counterbore_csink",
            "CBORE and CSINK are mutually exclusive; give at most one",
        ));
    }
    if let Some(counterbore) = input.counterbore {
        if !(counterbore.diameter.is_finite() && counterbore.diameter > input.diameter) {
            return Err(invalid(
                "hole.counterbore_diameter",
                format!(
                    "the counterbore diameter must be finite and larger than the hole \
                     diameter {}, got {}",
                    input.diameter, counterbore.diameter
                ),
            ));
        }
        if !(counterbore.depth.is_finite()
            && counterbore.depth > 0.0
            && counterbore.depth <= MAX_EXTRUDE_DISTANCE)
        {
            return Err(invalid(
                "hole.counterbore_depth",
                format!(
                    "the counterbore depth must be finite, positive and at most \
                     {MAX_EXTRUDE_DISTANCE}, got {}",
                    counterbore.depth
                ),
            ));
        }
        if let Some(depth) = input.depth {
            if counterbore.depth >= depth {
                return Err(invalid(
                    "hole.counterbore_depth",
                    "the counterbore must be shallower than the blind hole",
                ));
            }
        }
    }
    let countersink_height = if let Some(countersink) = input.countersink {
        if !countersink.diameter.is_finite() || countersink.diameter <= input.diameter {
            return Err(invalid(
                "hole.countersink_diameter",
                format!(
                    "the countersink diameter must be finite and larger than the hole \
                     diameter {}, got {}",
                    input.diameter, countersink.diameter
                ),
            ));
        }
        if !countersink.angle.is_finite() || countersink.angle <= 0.0 || countersink.angle >= 180.0
        {
            return Err(invalid(
                "hole.countersink_angle",
                format!(
                    "the countersink angle must be finite and strictly between 0 and 180 \
                     degrees, got {}",
                    countersink.angle
                ),
            ));
        }
        let half_angle = (countersink.angle * 0.5).to_radians();
        let height = (countersink.diameter * 0.5 - input.diameter * 0.5) / half_angle.tan();
        if !height.is_finite() || height <= 0.0 || height > MAX_EXTRUDE_DISTANCE {
            return Err(invalid(
                "hole.countersink_depth",
                format!(
                    "the countersink depth {height} must be finite, positive and at most \
                     {MAX_EXTRUDE_DISTANCE} (check the angle {})",
                    countersink.angle
                ),
            ));
        }
        if let Some(depth) = input.depth {
            if height >= depth {
                return Err(invalid(
                    "hole.countersink_depth",
                    "the countersink must be shallower than the blind hole",
                ));
            }
        }
        Some(height)
    } else {
        None
    };
    Ok(HoleFeatures {
        counterbore: input.counterbore,
        countersink: input.countersink,
        countersink_height,
    })
}

/// `T = translation(centroid) * rotation_between((0, 0, -1), inward)` shared by
/// every face-normal cutter. A degenerate rotation reuses the face-selection
/// refusal, exactly like the plain face hole.
fn face_transform(centroid: Point3, inward: Point3) -> CadResult<Transform3> {
    let rotation = crate::assembly::rotation_between(
        Point3 {
            x: 0.0,
            y: 0.0,
            z: -1.0,
        },
        inward,
    )
    .ok_or_else(face_selection_refusal)?;
    Ok(Transform3::translation(centroid).matrix_mul(&rotation))
}

/// Subtract one face-normal cylinder from `base`: build the cylinder in the
/// local frame (circle at the origin, normal `+Z`, extruded along local `-Z`),
/// map it through `face_transform`, then subtract the mapped cutter.
pub(super) fn subtract_face_cutter(
    modeler: &dyn SolidModeler,
    stamp: &TaskStamp,
    base: &BrepData,
    centroid: Point3,
    inward: Point3,
    radius: f64,
    distance: f64,
) -> CadResult<(BrepData, Vec<Diagnostic>)> {
    let profile = [BrepCurve::Circle {
        center: Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        normal: Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
        u_dir: Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
        radius,
    }];
    let extrusion = execute_solid(
        modeler,
        &SolidRequest {
            stamp: stamp.clone(),
            operation: SolidOperation::ExtrudeProfile {
                profile: &profile,
                direction: Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: -1.0,
                },
                distance,
            },
        },
        &|| false,
    )?;
    let (cutter_local, mut diagnostics) = body_answer(extrusion.outcome, "an extrusion")?;
    let transform = face_transform(centroid, inward)?;
    let transformed = execute_solid(
        modeler,
        &SolidRequest {
            stamp: stamp.clone(),
            operation: SolidOperation::Transform {
                brep: &cutter_local,
                transform: &transform,
            },
        },
        &|| false,
    )?;
    let (cutter_world, extra) = body_answer(transformed.outcome, "the transform")?;
    diagnostics.extend(extra);
    let (result, extra) = subtract_body(modeler, stamp, base, &cutter_world)?;
    diagnostics.extend(extra);
    Ok((result, diagnostics))
}

/// Subtract one face-normal cone frustum from `base`: build the frustum in the
/// local frame with its bottom at `(0, 0, -height)` (bottom radius `radius_bottom`
/// = main hole radius, top radius `radius_top` = countersink mouth radius), map
/// it through `face_transform`, then subtract the mapped cutter.
pub(super) fn subtract_face_cone(
    modeler: &dyn SolidModeler,
    stamp: &TaskStamp,
    base: &BrepData,
    centroid: Point3,
    inward: Point3,
    radius_bottom: f64,
    radius_top: f64,
    height: f64,
) -> CadResult<(BrepData, Vec<Diagnostic>)> {
    let primitive = execute_solid(
        modeler,
        &SolidRequest {
            stamp: stamp.clone(),
            operation: SolidOperation::Primitive {
                spec: PrimitiveSpec::Cone {
                    origin: Point3 {
                        x: 0.0,
                        y: 0.0,
                        z: -height,
                    },
                    radius_bottom,
                    radius_top,
                    height,
                },
            },
        },
        &|| false,
    )?;
    let (cutter_local, mut diagnostics) = body_answer(primitive.outcome, "the primitive")?;
    let transform = face_transform(centroid, inward)?;
    let transformed = execute_solid(
        modeler,
        &SolidRequest {
            stamp: stamp.clone(),
            operation: SolidOperation::Transform {
                brep: &cutter_local,
                transform: &transform,
            },
        },
        &|| false,
    )?;
    let (cutter_world, extra) = body_answer(transformed.outcome, "the transform")?;
    diagnostics.extend(extra);
    let (result, extra) = subtract_body(modeler, stamp, base, &cutter_world)?;
    diagnostics.extend(extra);
    Ok((result, diagnostics))
}
