#![allow(unused_imports, unused_macros)]
use super::*;

/// Whether the session's `extrudeSymmetric` flag asks for a mid-plane result.
///
/// `0` (the default) keeps the one-sided, signed-distance behaviour; `1` builds
/// the total length symmetrically about the profile plane. Any other stored
/// value is refused by name instead of being folded onto one side.
pub(crate) fn extrude_symmetric(session: &SessionState) -> CadResult<bool> {
    let value = match session.tool_parameter(ToolParameter::ExtrudeSymmetric) {
        ToolValue::Number(value) => value,
        _ => {
            return Err(invalid(
                "extrude.symmetric_invalid",
                "the extrude symmetry flag must be 0 (one side) or 1 (both sides)",
            ))
        }
    };
    if value.is_finite() && (value == 0.0 || value == 1.0) {
        Ok(value == 1.0)
    } else {
        Err(invalid(
            "extrude.symmetric_invalid",
            "the extrude symmetry flag must be 0 (one side) or 1 (both sides)",
        ))
    }
}

/// The profile curves moved `dz` along the profile-plane normal (world Z).
///
/// The accepted profiles are XY-parallel ([`Application::profile_from_refs`]),
/// so the plane normal is world `+Z` for every curve family the builders emit.
/// A curve this seam cannot evaluate is refused rather than silently kept at its
/// old height.
pub(crate) fn translate_curves_z(curves: &[BrepCurve], dz: f64) -> CadResult<Vec<BrepCurve>> {
    let mut shifted = Vec::with_capacity(curves.len());
    for curve in curves {
        shifted.push(match curve {
            BrepCurve::Line { start, end } => BrepCurve::Line {
                start: Point3 {
                    z: start.z + dz,
                    ..*start
                },
                end: Point3 {
                    z: end.z + dz,
                    ..*end
                },
            },
            BrepCurve::Circle {
                center,
                normal,
                u_dir,
                radius,
            } => BrepCurve::Circle {
                center: Point3 {
                    z: center.z + dz,
                    ..*center
                },
                normal: *normal,
                u_dir: *u_dir,
                radius: *radius,
            },
            BrepCurve::Arc {
                center,
                normal,
                u_dir,
                radius,
                start,
                end,
            } => BrepCurve::Arc {
                center: Point3 {
                    z: center.z + dz,
                    ..*center
                },
                normal: *normal,
                u_dir: *u_dir,
                radius: *radius,
                start: Point3 {
                    z: start.z + dz,
                    ..*start
                },
                end: Point3 {
                    z: end.z + dz,
                    ..*end
                },
            },
            BrepCurve::Unsupported { type_key } => {
                return Err(invalid(
                    "extrude.profile_unsupported",
                    format!(
                        "curve type {type_key} cannot be translated along the profile plane normal"
                    ),
                ))
            }
        });
    }
    Ok(shifted)
}

/// Apply `extrudeSymmetric` to one extrusion request.
///
/// One-sided keeps the caller's direction and magnitude. Symmetric ignores the
/// sign of `signed_distance`, shifts the profile by half the total along `-Z`
/// and extrudes the total along `+Z`, so the result spans `± total/2` about the
/// profile plane. The caller validates the distance first; this helper only
/// performs the placement change.
pub(crate) fn symmetric_extrusion(
    curves: &[BrepCurve],
    one_sided_direction: Point3,
    signed_distance: f64,
    symmetric: bool,
) -> CadResult<(Vec<BrepCurve>, Point3, f64)> {
    if !symmetric {
        return Ok((curves.to_vec(), one_sided_direction, signed_distance.abs()));
    }
    let total = signed_distance.abs();
    let shifted = translate_curves_z(curves, -total * 0.5)?;
    Ok((
        shifted,
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
        total,
    ))
}
