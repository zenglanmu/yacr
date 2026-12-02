#![allow(unused_imports, unused_macros)]
use super::*;

/// Which primitive family a [`PrimitiveSpec`] is, for capability probes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrimitiveKind {
    /// `BOX`: an axis-aligned cuboid.
    Box,
    /// `WEDGE`: a right triangular prism.
    Wedge,
    /// `PYRAMID`: a square or regular n-gon base tapering to a point, or a
    /// truncated pyramid whose top is a smaller parallel ring.
    Pyramid,
    /// `CYLINDER`.
    Cylinder,
    /// `SPHERE`.
    Sphere,
    /// `CONE` (full cone, or a frustum when both radii are positive).
    Cone,
    /// `TORUS`.
    Torus,
}
impl PrimitiveKind {
    /// Stable tag for diagnostics and capability reporting (never localised).
    pub fn as_str(self) -> &'static str {
        match self {
            PrimitiveKind::Box => "box",
            PrimitiveKind::Wedge => "wedge",
            PrimitiveKind::Pyramid => "pyramid",
            PrimitiveKind::Cylinder => "cylinder",
            PrimitiveKind::Sphere => "sphere",
            PrimitiveKind::Cone => "cone",
            PrimitiveKind::Torus => "torus",
        }
    }
}
/// The primitive bodies a modeler can create from dimensions alone.
///
/// All lengths are model-space (drawing units); no unit conversion happens in
/// the seam (`cad-db` owns the unit context). `origin` is the primitive's
/// local anchor exactly as the corresponding command supplies it: the corner of
/// a box/wedge, the base centre of a pyramid/cone/cylinder, the centre of a
/// sphere/torus.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PrimitiveSpec {
    Box {
        origin: Point3,
        length: f64,
        width: f64,
        height: f64,
    },
    Wedge {
        origin: Point3,
        length: f64,
        width: f64,
        height: f64,
    },
    Pyramid {
        base_center: Point3,
        length: f64,
        height: f64,
    },
    /// A pyramid with a **regular `sides`-gon base** (AutoCAD's
    /// `PYRAMID <sides> …` construction): the base ring is centred on
    /// `base_center` in the plane `z = base_center.z`, its first vertex at
    /// `rotation` radians about `+Z`, every vertex at the same `radius`, and the
    /// apex `height` above the centre.
    ///
    /// `radius` is the **vertex (circumscribed-circle) radius**, the value the
    /// `POLYGON` construction's own ring uses; the command layer converts a
    /// circumscribed (tangent-circle) radius to it, so both spellings produce the
    /// same ring the `POLYGON` command would.
    PyramidNgon {
        base_center: Point3,
        radius: f64,
        sides: u32,
        rotation: f64,
        height: f64,
    },
    /// A **truncated** regular `sides`-gon pyramid (AutoCAD's `Top radius`
    /// construction): two parallel, concentric rings in the planes
    /// `z = base_center.z` and `z = base_center.z + height`, both at the same
    /// `rotation`, the bottom one with vertex radius `radius` and the top one
    /// with the strictly smaller vertex radius `top_radius`.
    ///
    /// Both radii are **vertex (circumscribed-circle) radii** of the same ring
    /// construction [`PrimitiveSpec::PyramidNgon`] uses, so the command layer's
    /// inscribed/circumscribed choice scales both rings identically. This is a
    /// single authored planar B-rep: the side faces are trapezoids in exactly the
    /// planes the apex form's side triangles lie in, never a second geometry
    /// path. `top_radius == radius` is a straight prism, which this seam has no
    /// primitive for and the command refuses by name; `top_radius == 0` is the
    /// apex form and belongs to [`PrimitiveSpec::PyramidNgon`].
    PyramidNgonFrustum {
        base_center: Point3,
        radius: f64,
        top_radius: f64,
        sides: u32,
        rotation: f64,
        height: f64,
    },
    Cylinder {
        origin: Point3,
        radius: f64,
        height: f64,
    },
    Sphere {
        origin: Point3,
        radius: f64,
    },
    /// A (possibly truncated) circular cone. `radius_top == 0.0` is a full cone
    /// whose apex is `height` above `origin`; both radii are never zero.
    Cone {
        origin: Point3,
        radius_bottom: f64,
        radius_top: f64,
        height: f64,
    },
    Torus {
        origin: Point3,
        major_radius: f64,
        minor_radius: f64,
    },
}
impl PrimitiveSpec {
    pub fn kind(&self) -> PrimitiveKind {
        match self {
            PrimitiveSpec::Box { .. } => PrimitiveKind::Box,
            PrimitiveSpec::Wedge { .. } => PrimitiveKind::Wedge,
            PrimitiveSpec::Pyramid { .. } => PrimitiveKind::Pyramid,
            PrimitiveSpec::PyramidNgon { .. } => PrimitiveKind::Pyramid,
            PrimitiveSpec::PyramidNgonFrustum { .. } => PrimitiveKind::Pyramid,
            PrimitiveSpec::Cylinder { .. } => PrimitiveKind::Cylinder,
            PrimitiveSpec::Sphere { .. } => PrimitiveKind::Sphere,
            PrimitiveSpec::Cone { .. } => PrimitiveKind::Cone,
            PrimitiveSpec::Torus { .. } => PrimitiveKind::Torus,
        }
    }

    /// Reject non-finite or out-of-range dimensions and non-finite anchors.
    ///
    /// Every length/radius must be finite and strictly positive (`Cone::radius_top`
    /// may be exactly zero for an apex, while `PyramidNgonFrustum::top_radius` must
    /// be strictly inside `(0, radius)` because `0` *is* the apex form). A
    /// non-finite origin/base centre is a bad
    /// input, not an unsupported operation. Degenerate-but-finite combinations
    /// that a kernel must judge (for example a torus whose minor radius exceeds
    /// its major radius) are left to the kernel: it reports
    /// [`crate::SolidOutcome::Failed`] rather than this validator inventing a rule.
    pub fn validate(&self) -> Result<(), SolidInputError> {
        match *self {
            PrimitiveSpec::Box {
                origin,
                length,
                width,
                height,
            }
            | PrimitiveSpec::Wedge {
                origin,
                length,
                width,
                height,
            } => {
                require_finite_point("origin", origin)?;
                require_positive("length", length)?;
                require_positive("width", width)?;
                require_positive("height", height)
            }
            PrimitiveSpec::Pyramid {
                base_center,
                length,
                height,
            } => {
                require_finite_point("base_center", base_center)?;
                require_positive("length", length)?;
                require_positive("height", height)
            }
            PrimitiveSpec::PyramidNgon {
                base_center,
                radius,
                sides,
                rotation,
                height,
            } => {
                require_ngon_ring(base_center, radius, sides, rotation)?;
                require_positive("height", height)
            }
            PrimitiveSpec::PyramidNgonFrustum {
                base_center,
                radius,
                top_radius,
                sides,
                rotation,
                height,
            } => {
                require_ngon_ring(base_center, radius, sides, rotation)?;
                // Both rings are vertex radii of the same construction, so the
                // truncated body exists only strictly between the apex (`0`) and
                // the straight prism (`radius`). `0` is the apex form and must be
                // sent as `PyramidNgon`; a value at or above the base radius has
                // no top ring this spec can draw.
                if !top_radius.is_finite() || top_radius <= 0.0 || top_radius >= radius {
                    return Err(SolidInputError {
                        code: codes::SOLID_INVALID_DIMENSION,
                        message: format!(
                            "top_radius must be finite and strictly between 0 and the base \
                             radius {radius}, got {top_radius}"
                        ),
                    });
                }
                require_positive("height", height)
            }
            PrimitiveSpec::Cylinder {
                origin,
                radius,
                height,
            } => {
                require_finite_point("origin", origin)?;
                require_positive("radius", radius)?;
                require_positive("height", height)
            }
            PrimitiveSpec::Sphere { origin, radius } => {
                require_finite_point("origin", origin)?;
                require_positive("radius", radius)
            }
            PrimitiveSpec::Cone {
                origin,
                radius_bottom,
                radius_top,
                height,
            } => {
                require_finite_point("origin", origin)?;
                require_positive("radius_bottom", radius_bottom)?;
                if !radius_top.is_finite() || radius_top < 0.0 {
                    return Err(SolidInputError {
                        code: codes::SOLID_INVALID_DIMENSION,
                        message: format!(
                            "radius_top must be finite and non-negative, got {radius_top}"
                        ),
                    });
                }
                require_positive("height", height)
            }
            PrimitiveSpec::Torus {
                origin,
                major_radius,
                minor_radius,
            } => {
                require_finite_point("origin", origin)?;
                require_positive("major_radius", major_radius)?;
                require_positive("minor_radius", minor_radius)
            }
        }
    }
}
/// The boolean operation to apply to two closed bodies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BooleanOp {
    /// `UNION`.
    Union,
    /// `SUBTRACT`: `left` minus `right`.
    Subtract,
    /// `INTERSECT`.
    Intersect,
}
impl BooleanOp {
    /// Stable tag for diagnostics (never localised).
    pub fn as_str(self) -> &'static str {
        match self {
            BooleanOp::Union => "union",
            BooleanOp::Subtract => "subtract",
            BooleanOp::Intersect => "intersect",
        }
    }
}
/// The operation family, independent of its operands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SolidOperationFamily {
    Primitive,
    Boolean,
    Chamfer,
    Fillet,
    /// Move one selected face of a solid along its outward normal.
    OffsetFace,
    /// Extrude one closed planar profile into a new solid.
    ExtrudeProfile,
    RevolveProfile,
    Transform,
    MassProperties,
}
impl SolidOperationFamily {
    /// Stable tag for diagnostics and [`crate::SolidUnsupportedReason`].
    pub fn as_str(self) -> &'static str {
        match self {
            SolidOperationFamily::Primitive => "primitive",
            SolidOperationFamily::Boolean => "boolean",
            SolidOperationFamily::Chamfer => "chamfer",
            SolidOperationFamily::Fillet => "fillet",
            SolidOperationFamily::OffsetFace => "offset_face",
            SolidOperationFamily::ExtrudeProfile => "extrude_profile",
            SolidOperationFamily::RevolveProfile => "revolve_profile",
            SolidOperationFamily::Transform => "transform",
            SolidOperationFamily::MassProperties => "mass_properties",
        }
    }
}
impl std::fmt::Display for SolidOperationFamily {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
/// The smallest regular n-gon base a `PyramidNgon` may have (a triangle).
pub const MIN_PYRAMID_NGON_SIDES: u32 = 3;
/// The largest regular n-gon base a `PyramidNgon` may have.
///
/// This is the seam's sanity bound, not a new capability claim: it mirrors the
/// `POLYGON` command's `POLYSIDES` ceiling so a corrupted side count is refused
/// before any kernel work instead of building an unbounded face ring.
pub const MAX_PYRAMID_NGON_SIDES: u32 = 1024;
/// A seam-level sanity bound on a chamfer set-back.
///
/// This is **not** a geometric claim and not a copy of a kernel limit: it exists
/// so a caller's unit mistake (or an absurd dimension) is rejected before any
/// kernel work. Within the bound the kernel still decides whether the size fits
/// the faces it cuts, and may refuse it (`solid.chamfer_failed`).
pub const MAX_CHAMFER_DISTANCE: f64 = 1e6;
pub const MAX_FILLET_RADIUS: f64 = 1e6;
/// A seam-level sanity bound on a face-offset distance, in drawing units.
///
/// Like [`MAX_CHAMFER_DISTANCE`] this is **not** a geometric claim: it exists so
/// a caller's unit mistake is rejected before any kernel work. The kernel still
/// decides whether the move fits the body and reports
/// `solid.offset_face_failed` when it does not.
pub const MAX_OFFSET_FACE_DISTANCE: f64 = 1e6;
/// A seam-level sanity bound on an extrusion distance, in drawing units.
///
/// Like [`MAX_CHAMFER_DISTANCE`] this is **not** a geometric claim: it rejects a
/// unit mistake before any kernel work. The kernel still decides whether the
/// profile is a closed loop it can extrude and reports
/// `solid.extrude_profile_failed` when it cannot.
pub const MAX_EXTRUDE_DISTANCE: f64 = 1e6;
pub const MAX_REVOLVE_ANGLE: f64 = std::f64::consts::TAU;
/// How a modeler picks the single edge a [`SolidOperation::Chamfer`] cuts.
///
/// P2.0 deliberately keeps the seam free of kernel record ids: a caller that
/// only has the neutral B-rep names a point, and the modeler resolves it against
/// the body it lifted. A record-id selector would leak a kernel-side numbering
/// that `BrepData` does not carry.
/// How a modeler picks the single face an [`SolidOperation::OffsetFace`] moves.
///
/// Like [`SolidEdgeSelector`] this stays free of kernel record ids: the caller
/// names a model-space point and the modeler resolves it against the **trimmed**
/// faces of the body it lifted (a point on the surface of one face but outside
/// its trim is not on that face).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SolidFaceSelector {
    /// The trimmed face nearest to this model-space point, within the modeler's
    /// pick tolerance (`max(1e-9, 1e-3 · bounding-box diagonal)`).
    ///
    /// A point farther than that from every face is refused with the stable
    /// reason `solid.face_not_found` instead of moving an unrelated face.
    NearestToPoint(Point3),
}
impl SolidFaceSelector {
    /// The model-space pick point.
    pub fn point(self) -> Point3 {
        match self {
            SolidFaceSelector::NearestToPoint(point) => point,
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SolidEdgeSelector {
    /// The edge whose curve is nearest to this model-space point.
    ///
    /// The modeler accepts the nearest edge only when it lies within a small
    /// tolerance of the point (a fraction of the body's bounding-box diagonal);
    /// otherwise the request is refused with the stable reason
    /// `solid.edge_not_found` instead of chamfering an unrelated edge.
    NearestToPoint(Point3),
}
impl SolidEdgeSelector {
    /// The model-space point this selector names.
    pub fn point(self) -> Point3 {
        match self {
            SolidEdgeSelector::NearestToPoint(point) => point,
        }
    }
}
