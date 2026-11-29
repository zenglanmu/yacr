#![allow(unused_imports, unused_macros)]
use super::*;

/// What a face needs from the surface writer.
#[derive(Debug)]
pub(crate) enum Written {
    /// A plane: the loop writer projects into `frame`, and the `(u, v)` box comes
    /// from the boundary corners.
    Plane { surface: Surface, frame: PlaneFrame },
    /// A labelled curved surface (`Cylinder`/`Cone`/`Sphere`/`Torus`): the record
    /// label, whose `nurbs` form the caller builds over [`label_box`].
    Labelled {
        label: Surface,
        /// Which family, for the box and the refusal text.
        kind: CurvedKind,
    },
    /// A **form** surface: the record's `Spline`/`RationalSpline` label, whose own
    /// parameters are the face's `(u, v)` (so no separate `nurbs` is written).
    Form { label: Surface },
}
/// The four analytic families a labelled curved face can be.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CurvedKind {
    Cylinder,
    Cone,
    Sphere,
    Torus,
}
impl CurvedKind {
    /// The name used in refusals.
    pub(crate) fn name(self) -> &'static str {
        match self {
            CurvedKind::Cylinder => "cylinder",
            CurvedKind::Cone => "cone",
            CurvedKind::Sphere => "sphere",
            CurvedKind::Torus => "torus",
        }
    }
}
/// The right-handed record frame `(origin, x, z)` with `y = z × x`.
pub(crate) fn frame(origin: Point3, x_axis: Point3, z_axis: Point3) -> Option<Frame> {
    let z = normalize(z_axis);
    let x = normalize(sub(x_axis, mul(z, dot(x_axis, z))));
    if !is_axis(x) || !is_axis(z) || !finite_point(origin) {
        return None;
    }
    let y = normalize(cross(z, x));
    if !is_axis(y) {
        return None;
    }
    Some(Frame {
        origin: record_point(origin),
        x_axis: record_point(x),
        y_axis: record_point(y),
    })
}
/// A record frame's `(origin, x, z)` back in the neutral model.
pub(crate) fn frame_fields(f: &Frame) -> (Point3, Point3, Point3) {
    let origin = super::super::units::point(f.origin);
    let x = normalize(super::super::units::point(f.x_axis));
    let z = normalize(cross(
        super::super::units::point(f.x_axis),
        super::super::units::point(f.y_axis),
    ));
    (origin, x, z)
}
/// One neutral surface as the record holds it, or the named refusal.
pub(crate) fn write(face: &BrepFace) -> Result<Written, LiftRefusal> {
    match &face.surface {
        BrepSurface::Plane {
            origin,
            normal,
            u_dir,
        } => {
            let normal = normalize(*normal);
            if !is_axis(normal) || !finite_point(*origin) {
                return Err(LiftRefusal::placement(format!(
                    "face {} has a degenerate plane frame",
                    face.id
                )));
            }
            let surface = super::super::surface::record_plane(*origin, normal, *u_dir)?;
            let (u_axis, v_axis) = match &surface {
                Surface::Plane { u_axis, v_axis, .. } => (*u_axis, *v_axis),
                _ => {
                    return Err(LiftRefusal::unsupported(
                        "an internal plane record lost its kind",
                    ))
                }
            };
            Ok(Written::Plane {
                surface,
                frame: PlaneFrame {
                    origin: *origin,
                    u_axis: super::super::units::point(u_axis),
                    v_axis: super::super::units::point(v_axis),
                },
            })
        }
        BrepSurface::Cylinder {
            origin,
            axis,
            ref_dir,
            radius,
        } => {
            require_domain(face, CurvedKind::Cylinder)?;
            if !radius.is_finite() || *radius <= 0.0 {
                return Err(LiftRefusal::unsupported(format!(
                    "face {} is a cylinder with radius {radius}; it must be finite and positive",
                    face.id
                )));
            }
            let frame = frame(*origin, *ref_dir, *axis).ok_or_else(|| {
                LiftRefusal::placement(format!("face {} has a degenerate cylinder frame", face.id))
            })?;
            Ok(Written::Labelled {
                label: Surface::Cylinder {
                    frame,
                    radius: *radius,
                },
                kind: CurvedKind::Cylinder,
            })
        }
        BrepSurface::Cone {
            origin,
            axis,
            ref_dir,
            radius,
            sin_half_angle,
            cos_half_angle,
        } => {
            require_domain(face, CurvedKind::Cone)?;
            if !radius.is_finite() || *radius <= 0.0 {
                return Err(LiftRefusal::unsupported(format!(
                    "face {} is a cone with radius {radius}; it must be finite and positive",
                    face.id
                )));
            }
            let half_angle = sin_half_angle.atan2(*cos_half_angle);
            if !half_angle.is_finite() || half_angle.abs() >= std::f64::consts::FRAC_PI_2 {
                return Err(LiftRefusal::unsupported(format!(
                    "face {} is a cone with half angle {half_angle}; it must be finite and below \
                     a right angle",
                    face.id
                )));
            }
            let frame = frame(*origin, *ref_dir, *axis).ok_or_else(|| {
                LiftRefusal::placement(format!("face {} has a degenerate cone frame", face.id))
            })?;
            Ok(Written::Labelled {
                label: Surface::Cone {
                    frame,
                    radius_at_origin: *radius,
                    half_angle,
                },
                kind: CurvedKind::Cone,
            })
        }
        BrepSurface::Sphere {
            center,
            radius,
            u_dir,
            pole,
        } => {
            require_domain(face, CurvedKind::Sphere)?;
            if !radius.is_finite() || *radius <= 0.0 {
                return Err(LiftRefusal::unsupported(format!(
                    "face {} is a sphere with radius {radius}; it must be finite and positive",
                    face.id
                )));
            }
            let frame = frame(*center, *u_dir, *pole).ok_or_else(|| {
                LiftRefusal::placement(format!("face {} has a degenerate sphere frame", face.id))
            })?;
            Ok(Written::Labelled {
                label: Surface::Sphere {
                    frame,
                    radius: *radius,
                },
                kind: CurvedKind::Sphere,
            })
        }
        BrepSurface::Torus {
            center,
            normal,
            major_radius,
            minor_radius,
            u_dir,
        } => {
            require_domain(face, CurvedKind::Torus)?;
            if !major_radius.is_finite()
                || !minor_radius.is_finite()
                || *minor_radius <= 0.0
                || *major_radius <= *minor_radius
            {
                return Err(LiftRefusal::unsupported(format!(
                    "face {} is a torus with major radius {major_radius} and minor radius \
                     {minor_radius}; the record's torus label needs a ring torus",
                    face.id
                )));
            }
            let frame = frame(*center, *u_dir, *normal).ok_or_else(|| {
                LiftRefusal::placement(format!("face {} has a degenerate torus frame", face.id))
            })?;
            Ok(Written::Labelled {
                label: Surface::Torus {
                    frame,
                    major_radius: *major_radius,
                    minor_radius: *minor_radius,
                    tube_start: 0.0,
                },
                kind: CurvedKind::Torus,
            })
        }
        BrepSurface::Nurbs {
            u_knots,
            v_knots,
            points,
        } => {
            // A form surface has no analytic label to fall back on, so its box is
            // the producer's and cannot be derived from a label.
            if face.domain.is_none() {
                return Err(LiftRefusal::unsupported(format!(
                    "face {} is a NURBS surface with no (u, v) domain; the record writer does not \
                     invent a parameter box for a form surface",
                    face.id
                )));
            }
            Ok(Written::Form {
                label: form_surface(face, u_knots, v_knots, points)?,
            })
        }
        BrepSurface::Unsupported { type_key } => Err(LiftRefusal::unsupported(format!(
            "face {} is an unsupported surface '{type_key}', which this build cannot write",
            face.id
        ))),
    }
}
/// A curved face must state its `(u, v)` box: without it the face is not
/// distinguishable from an untrimmed primitive, and this writer will not invent
/// one.
pub(crate) fn require_domain(face: &BrepFace, kind: CurvedKind) -> Result<(), LiftRefusal> {
    let Some(domain) = face.domain else {
        return Err(LiftRefusal::unsupported(format!(
            "face {} is a {} surface without its (u, v) domain; the record writer does not invent \
             a parameter box for a curved face",
            face.id,
            kind.name()
        )));
    };
    // The numbers are the producer's parameterisation and are not read (see the
    // module docs), but a box that is not a box is not a statement about a patch
    // either, so it is refused rather than ignored.
    if domain.iter().flatten().any(|value| !value.is_finite())
        || domain[0][1] <= domain[0][0]
        || domain[1][1] <= domain[1][0]
    {
        return Err(LiftRefusal::unsupported(format!(
            "face {} states a {} (u, v) domain {domain:?} that is not a positive finite box",
            face.id,
            kind.name()
        )));
    }
    Ok(())
}
/// A neutral NURBS net as the record's `Spline` (all weights exactly `1.0`) or
/// `RationalSpline`.
///
/// The net is copied bit-for-bit: knots, weights and the degree (which stays
/// implicit as `knots.len() - points.len() - 1`). A weight that is not finite and
/// positive is refused by name — `Spline` cannot carry it and `RationalSpline`
/// would divide by it.
pub(crate) fn form_surface(
    face: &BrepFace,
    u_knots: &[f64],
    v_knots: &[f64],
    points: &[Vec<[f64; 4]>],
) -> Result<Surface, LiftRefusal> {
    let mut unit_weights = true;
    for (row_index, row) in points.iter().enumerate() {
        for (column_index, point) in row.iter().enumerate() {
            let weight = point[3];
            if !weight.is_finite() || weight < 1e-12 {
                return Err(LiftRefusal::unsupported(format!(
                    "face {} has a NURBS weight {weight} at ({row_index}, {column_index}); it must \
                     be finite and at least 1e-12",
                    face.id
                )));
            }
            if weight != 1.0 {
                unit_weights = false;
            }
        }
    }
    if unit_weights {
        let points = points
            .iter()
            .map(|row| row.iter().map(|p| [p[0], p[1], p[2]]).collect())
            .collect();
        Ok(Surface::Spline {
            u_knots: u_knots.to_vec(),
            v_knots: v_knots.to_vec(),
            points,
        })
    } else {
        Ok(Surface::RationalSpline {
            u_knots: u_knots.to_vec(),
            v_knots: v_knots.to_vec(),
            homogeneous: points.to_vec(),
        })
    }
}
/// The `(u, v)` box a labelled curved face spans, **in the label's parameters**
/// (an angle in radians, a height in lengths) — the input `eval::form::surface`
/// takes, not the box the record stores.
///
/// The **u** direction is the full turn `[0, 2π]` for every labelled curved
/// family: their `u` is an angle about the axis, and a face's boundary is either a
/// closed circle (the whole turn) or a set of arcs inside it. Taking the whole
/// turn gives a **bounding** box — wider than the patch by construction, not a
/// claim about how much of the surface the face uses: it contains every trim, it
/// needs no unwrapping of angles that can sit anywhere on the circle, and it is
/// what lets a seam use sit a whole period from its twin. **Never tighten it**: a
/// sphere's seam loop is a zero-area bigon only because the box is the full turn
/// (the pole jump places its second use exactly one period away).
///
/// The **v** direction is the boundary's own extent: the axial height of every
/// boundary point for a cylinder or cone. A sphere's latitude and a torus's tube
/// angle are whole ranges too (the reader maps only untrimmed sphere/torus faces,
/// so their v extent *is* the full surface). `None` when there is no boundary to
/// measure (an untrimmed cylinder/cone, whose face is not a body) or the extent is
/// not a positive finite interval.
pub(crate) fn label_box(face: &BrepFace, label: &Surface) -> Option<[[f64; 2]; 2]> {
    const TURN: f64 = std::f64::consts::TAU;
    match label {
        Surface::Cylinder { frame, .. } | Surface::Cone { frame, .. } => {
            let (origin, _, z) = frame_fields(frame);
            let (mut v_min, mut v_max) = (f64::INFINITY, f64::NEG_INFINITY);
            let mut sampled = false;
            for loop_ in &face.loops {
                for curve in &loop_.edges {
                    for point in samples(curve) {
                        let axial = dot(sub(point, origin), z);
                        v_min = v_min.min(axial);
                        v_max = v_max.max(axial);
                        sampled = true;
                    }
                    if let BrepCurve::Circle { center, .. } = curve {
                        let axial = dot(sub(*center, origin), z);
                        v_min = v_min.min(axial);
                        v_max = v_max.max(axial);
                        sampled = true;
                    }
                    // A full cone's apex is a boundary point with no curve: the
                    // v extent must reach it, or the form stops short of the face.
                    if matches!(curve, BrepCurve::Unsupported { type_key } if type_key == super::super::loops::APEX_WITHOUT_CURVE)
                    {
                        if let Surface::Cone { half_angle, .. } = label {
                            if let Some(apex) =
                                super::super::curved::apex_point(origin, z, *half_angle, label)
                            {
                                let axial = dot(sub(apex, origin), z);
                                v_min = v_min.min(axial);
                                v_max = v_max.max(axial);
                                sampled = true;
                            }
                        }
                    }
                }
            }
            if !sampled || !v_min.is_finite() || !v_max.is_finite() || v_max <= v_min {
                return None;
            }
            Some([[0.0, TURN], [v_min, v_max]])
        }
        Surface::Sphere { .. } => Some([
            [0.0, TURN],
            [-std::f64::consts::FRAC_PI_2, std::f64::consts::FRAC_PI_2],
        ]),
        Surface::Torus { .. } => Some([[0.0, TURN], [0.0, TURN]]),
        _ => None,
    }
}
