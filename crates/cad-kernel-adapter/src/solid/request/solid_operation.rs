#![allow(unused_imports, unused_macros)]
use super::*;

/// One modelling operation.
///
/// Operands are borrowed: the modeler reads a snapshot and returns a new body,
/// it never mutates the caller's B-rep and never keeps a handle after the call
/// (ADR-0036 D1).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SolidOperation<'a> {
    /// Create a primitive body.
    Primitive { spec: PrimitiveSpec },
    /// Combine two closed bodies.
    Boolean {
        op: BooleanOp,
        left: &'a BrepData,
        right: &'a BrepData,
    },
    /// Cut one edge with a straight chamfer.
    ///
    /// `distance` is the set-back along the face the kernel picks (the edge's
    /// primary use); `second` is the set-back along the other face and defaults
    /// to the same distance, giving the symmetric 45° chamfer. P2.0 is a
    /// **planar** capability: a body whose lift needs NURBS surfaces or pcurves
    /// is refused with `solid.lift_requires_planar`, never approximated.
    Chamfer {
        brep: &'a BrepData,
        selector: SolidEdgeSelector,
        distance: f64,
        second: Option<f64>,
    },
    Fillet {
        brep: &'a BrepData,
        selector: SolidEdgeSelector,
        radius: f64,
    },
    /// Move one face of a body along its outward normal (SketchUp Push/Pull's
    /// atomic operation).
    ///
    /// `distance` is **signed**: positive moves the face outward (the body gains
    /// the swept volume), negative inward (the body loses it). Zero is refused by
    /// [`SolidRequest::validate`], never executed as a no-op. The kernel keeps the
    /// body valid by extending or trimming the adjacent faces; a move it cannot
    /// build (no room, a collapsing offset, a wall folding) is
    /// `SolidOutcome::Unsupported` with `solid.offset_face_failed`, never an
    /// approximation.
    OffsetFace {
        brep: &'a BrepData,
        selector: SolidFaceSelector,
        distance: f64,
    },
    /// Extrude one closed planar profile into a new solid.
    ///
    /// `profile` is the loop in traversal order (lines, arcs and a lone circle),
    /// all in one plane; `direction` is the extrusion direction (any non-zero
    /// length, square to the plane) and `distance` is strictly positive along it
    /// — a caller that wants the other side negates `direction` instead of
    /// passing a negative distance, so the kernel call is never ambiguous. The
    /// produced body is capped on both ends. A profile the kernel cannot close
    /// or extrude is `SolidOutcome::Unsupported` with
    /// `solid.extrude_profile_failed`, never an approximate body.
    ExtrudeProfile {
        profile: &'a [cad_domain::BrepCurve],
        direction: Point3,
        distance: f64,
    },
    RevolveProfile {
        profile: &'a [cad_domain::BrepCurve],
        origin: Point3,
        axis: Point3,
        angle: f64,
    },
    /// Map a body through a transform.
    ///
    /// Only a **similarity** (uniform scale + rotation/reflection + translation)
    /// can be folded into [`cad_domain::BrepPlacement`]; a non-similarity is a
    /// capability refusal (`SolidOutcome::Unsupported`), never a silently
    /// non-uniform bake (ADR-0036 D4).
    Transform {
        brep: &'a BrepData,
        transform: &'a Transform3,
    },
    /// Compute mass properties of a body for the given density.
    MassProperties { brep: &'a BrepData, density: f64 },
}
impl SolidOperation<'_> {
    pub fn family(&self) -> SolidOperationFamily {
        match self {
            SolidOperation::Primitive { .. } => SolidOperationFamily::Primitive,
            SolidOperation::Boolean { .. } => SolidOperationFamily::Boolean,
            SolidOperation::Chamfer { .. } => SolidOperationFamily::Chamfer,
            SolidOperation::Fillet { .. } => SolidOperationFamily::Fillet,
            SolidOperation::OffsetFace { .. } => SolidOperationFamily::OffsetFace,
            SolidOperation::ExtrudeProfile { .. } => SolidOperationFamily::ExtrudeProfile,
            SolidOperation::RevolveProfile { .. } => SolidOperationFamily::RevolveProfile,
            SolidOperation::Transform { .. } => SolidOperationFamily::Transform,
            SolidOperation::MassProperties { .. } => SolidOperationFamily::MassProperties,
        }
    }

    /// The primitive kind, when this is a `Primitive` operation.
    pub fn primitive_kind(&self) -> Option<PrimitiveKind> {
        match self {
            SolidOperation::Primitive { spec } => Some(spec.kind()),
            _ => None,
        }
    }
}
/// A single solid modelling request.
///
/// The stamp identifies the originating task so a late result can be rejected
/// as stale before it is committed. The seam does not compare it: the caller
/// checks it against the current stamp with [`TaskStamp::validate`] at commit
/// time, because the modeler deliberately has no database access.
#[derive(Debug, Clone, PartialEq)]
pub struct SolidRequest<'a> {
    pub stamp: TaskStamp,
    pub operation: SolidOperation<'a>,
}
impl SolidRequest<'_> {
    /// Pre-flight validation, run before any kernel work.
    ///
    /// Rejects malformed primitives (non-finite/non-positive dimensions),
    /// empty boolean/transform/mass/chamfer operands, a non-finite
    /// chamfer distance or selector point, a non-finite, non-affine or
    /// singular transform, and a non-positive mass density. It deliberately does
    /// **not** reject a non-similarity transform (that is a capability refusal,
    /// `Unsupported`), a non-identity [`cad_domain::BrepPlacement`] (also a
    /// capability refusal in phase B1), or a stale stamp (only the caller knows
    /// the current stamp; there is no independent "invalid stamp" predicate in
    /// `cad-domain`, and inventing one would reject legitimate zero-generation
    /// stamps).
    pub fn validate(&self) -> Result<(), SolidInputError> {
        match &self.operation {
            SolidOperation::Primitive { spec } => spec.validate(),
            SolidOperation::Boolean { left, right, .. } => {
                require_operand("left", left)?;
                require_operand("right", right)
            }
            SolidOperation::Chamfer {
                brep,
                selector,
                distance,
                second,
            } => {
                require_operand("brep", brep)?;
                require_chamfer_distance("distance", *distance)?;
                if let Some(second) = second {
                    require_chamfer_distance("second", *second)?;
                }
                require_finite_point("selector point", selector.point())
            }
            SolidOperation::Fillet {
                brep,
                selector,
                radius,
            } => {
                require_operand("brep", brep)?;
                require_fillet_radius(*radius)?;
                require_finite_point("selector point", selector.point())
            }
            SolidOperation::OffsetFace {
                brep,
                selector,
                distance,
            } => {
                require_operand("brep", brep)?;
                require_face_offset_distance(*distance)?;
                require_finite_point("selector point", selector.point())
            }
            SolidOperation::ExtrudeProfile {
                profile,
                direction,
                distance,
            } => {
                require_profile(profile)?;
                require_finite_point("direction", *direction)?;
                if direction.x == 0.0 && direction.y == 0.0 && direction.z == 0.0 {
                    return Err(SolidInputError {
                        code: codes::SOLID_INVALID_POINT,
                        message: "extrusion direction must be non-zero".into(),
                    });
                }
                require_positive("extrude distance", *distance)?;
                if *distance > MAX_EXTRUDE_DISTANCE {
                    return Err(SolidInputError {
                        code: codes::SOLID_INVALID_DIMENSION,
                        message: format!(
                            "extrude distance must be at most {MAX_EXTRUDE_DISTANCE}, got {distance}"
                        ),
                    });
                }
                Ok(())
            }
            SolidOperation::RevolveProfile {
                profile,
                origin,
                axis,
                angle,
            } => {
                require_profile(profile)?;
                require_finite_point("origin", *origin)?;
                require_finite_point("axis", *axis)?;
                if axis.x == 0.0 && axis.y == 0.0 && axis.z == 0.0 {
                    return Err(SolidInputError {
                        code: codes::SOLID_INVALID_POINT,
                        message: "revolve axis must be non-zero".into(),
                    });
                }
                require_revolve_angle(*angle)
            }
            SolidOperation::Transform { brep, transform } => {
                require_operand("brep", brep)?;
                validate_transform(transform)
            }
            SolidOperation::MassProperties { brep, density } => {
                require_operand("brep", brep)?;
                if !density.is_finite() || *density <= 0.0 {
                    return Err(SolidInputError {
                        code: codes::SOLID_INVALID_DENSITY,
                        message: format!("density must be finite and positive, got {density}"),
                    });
                }
                Ok(())
            }
        }
    }
}
/// A validated-input failure raised before any kernel work starts.
///
/// Mirrors [`crate::TessellationInputError`]: the `code` is a stable
/// [`codes`] value and `message` is for diagnostics only, never parsed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SolidInputError {
    /// Stable [`codes`] value (`solid.invalid_*` / `solid.empty_operand`).
    pub code: &'static str,
    pub message: String,
}
impl std::fmt::Display for SolidInputError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}
impl std::error::Error for SolidInputError {}
pub(crate) fn require_positive(name: &str, value: f64) -> Result<(), SolidInputError> {
    if !value.is_finite() || value <= 0.0 {
        return Err(SolidInputError {
            code: codes::SOLID_INVALID_DIMENSION,
            message: format!("{name} must be finite and positive, got {value}"),
        });
    }
    Ok(())
}
/// The shared ring rules every regular n-gon pyramid form obeys: a finite
/// base centre, a positive vertex radius, a side count inside the `POLYGON`
/// ceiling and a finite first-vertex angle.
pub(crate) fn require_ngon_ring(
    base_center: Point3,
    radius: f64,
    sides: u32,
    rotation: f64,
) -> Result<(), SolidInputError> {
    require_finite_point("base_center", base_center)?;
    require_positive("radius", radius)?;
    if !(MIN_PYRAMID_NGON_SIDES..=MAX_PYRAMID_NGON_SIDES).contains(&sides) {
        return Err(SolidInputError {
            code: codes::SOLID_INVALID_DIMENSION,
            message: format!(
                "sides must be between {MIN_PYRAMID_NGON_SIDES} and \
                 {MAX_PYRAMID_NGON_SIDES}, got {sides}"
            ),
        });
    }
    if !rotation.is_finite() {
        return Err(SolidInputError {
            code: codes::SOLID_INVALID_DIMENSION,
            message: format!("rotation must be finite, got {rotation}"),
        });
    }
    Ok(())
}
pub(crate) fn require_finite_point(name: &str, point: Point3) -> Result<(), SolidInputError> {
    for (axis, value) in [("x", point.x), ("y", point.y), ("z", point.z)] {
        if !value.is_finite() {
            return Err(SolidInputError {
                code: codes::SOLID_INVALID_POINT,
                message: format!("{name}.{axis} must be finite, got {value}"),
            });
        }
    }
    Ok(())
}
/// A chamfer set-back: finite, strictly positive and at most
/// [`MAX_CHAMFER_DISTANCE`] (a seam sanity bound, not a kernel limit). Zero is a
/// no-op and is rejected rather than executed as one.
pub(crate) fn require_chamfer_distance(name: &str, value: f64) -> Result<(), SolidInputError> {
    if !value.is_finite() || value <= 0.0 || value > MAX_CHAMFER_DISTANCE {
        return Err(SolidInputError {
            code: codes::SOLID_INVALID_DIMENSION,
            message: format!(
                "{name} must be finite and in (0, {MAX_CHAMFER_DISTANCE}], got {value}"
            ),
        });
    }
    Ok(())
}
pub(crate) fn require_fillet_radius(value: f64) -> Result<(), SolidInputError> {
    if !value.is_finite() || value <= 0.0 || value > MAX_FILLET_RADIUS {
        return Err(SolidInputError {
            code: codes::SOLID_INVALID_DIMENSION,
            message: format!("radius must be finite and in (0, {MAX_FILLET_RADIUS}], got {value}"),
        });
    }
    Ok(())
}
pub(crate) fn require_revolve_angle(value: f64) -> Result<(), SolidInputError> {
    if !value.is_finite() || value <= 0.0 || value > MAX_REVOLVE_ANGLE + 1e-9 {
        return Err(SolidInputError {
            code: codes::SOLID_INVALID_DIMENSION,
            message: format!("revolve angle must be in (0, {MAX_REVOLVE_ANGLE}]",),
        });
    }
    Ok(())
}
/// A face-offset distance: finite, non-zero and within
/// [`MAX_OFFSET_FACE_DISTANCE`]. Either sign is meaningful (outward/inward), so
/// only zero and non-finite values are refused.
pub(crate) fn require_face_offset_distance(value: f64) -> Result<(), SolidInputError> {
    if !value.is_finite() || value == 0.0 || value.abs() > MAX_OFFSET_FACE_DISTANCE {
        return Err(SolidInputError {
            code: codes::SOLID_INVALID_DIMENSION,
            message: format!(
                "face offset distance must be finite, non-zero and at most \
                 {MAX_OFFSET_FACE_DISTANCE} in magnitude, got {value}"
            ),
        });
    }
    Ok(())
}
/// A profile: at least one curve, and every curve a family this seam can carry
/// (a line, a proper arc or a full circle — never [`cad_domain::BrepCurve::Unsupported`]).
pub(crate) fn require_profile(profile: &[cad_domain::BrepCurve]) -> Result<(), SolidInputError> {
    if profile.is_empty() {
        return Err(SolidInputError {
            code: codes::SOLID_EMPTY_OPERAND,
            message: "profile carries no curve".into(),
        });
    }
    for curve in profile {
        if matches!(curve, cad_domain::BrepCurve::Unsupported { .. }) {
            return Err(SolidInputError {
                code: codes::SOLID_INVALID_DIMENSION,
                message: "profile carries an unsupported curve".into(),
            });
        }
    }
    Ok(())
}
pub(crate) fn require_operand(name: &str, brep: &BrepData) -> Result<(), SolidInputError> {
    if brep.is_empty() {
        return Err(SolidInputError {
            code: codes::SOLID_EMPTY_OPERAND,
            message: format!("{name} operand carries no B-rep face"),
        });
    }
    Ok(())
}
/// Reject a transform the affine placement cannot represent.
///
/// Only finiteness, the affine bottom row and a non-zero determinant are input
/// rules. Whether the linear part is a *similarity* is a capability question and
/// is answered during execution (`Unsupported`, ADR-0036 D4).
pub(crate) fn validate_transform(transform: &Transform3) -> Result<(), SolidInputError> {
    let matrix = &transform.matrix;
    if let Some(value) = matrix.iter().flatten().find(|v| !v.is_finite()) {
        return Err(SolidInputError {
            code: codes::SOLID_INVALID_TRANSFORM,
            message: format!("transform matrix contains a non-finite coefficient {value}"),
        });
    }
    if matrix[3] != [0.0, 0.0, 0.0, 1.0] {
        return Err(SolidInputError {
            code: codes::SOLID_INVALID_TRANSFORM,
            message: "transform matrix is not affine (last row must be [0, 0, 0, 1])".into(),
        });
    }
    let determinant = transform.determinant();
    if !determinant.is_finite() || determinant == 0.0 {
        return Err(SolidInputError {
            code: codes::SOLID_INVALID_TRANSFORM,
            message: format!("transform must be non-singular, determinant {determinant}"),
        });
    }
    Ok(())
}
