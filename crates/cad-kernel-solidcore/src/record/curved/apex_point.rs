#![allow(unused_imports, unused_macros)]
use super::*;

/// A cone's apex, from its label: `origin + axis·(−r₀/tan(half angle))`.
///
/// `None` when the label has no slope (a cylinder, or a half angle of zero) or the
/// point is not finite.
pub(crate) fn apex_point(
    origin: Point3,
    axis: Point3,
    half_angle: f64,
    label: &Surface,
) -> Option<Point3> {
    let Surface::Cone {
        radius_at_origin, ..
    } = label
    else {
        return None;
    };
    let slope = half_angle.tan();
    if !slope.is_finite() || slope.abs() < 1e-12 {
        return None;
    }
    let apex = add(origin, mul(axis, -radius_at_origin / slope));
    if super::super::finite_point(apex) {
        Some(apex)
    } else {
        None
    }
}
/// The point a full circle's single vertex sits at: `u_dir`'s radius direction.
pub(crate) fn seam_point(center: Point3, radius: f64, curve: &BrepCurve) -> Option<Point3> {
    let BrepCurve::Circle { normal, u_dir, .. } = curve else {
        return None;
    };
    let normal = normalize(*normal);
    let x = normalize(sub(*u_dir, mul(normal, dot(*u_dir, normal))));
    if !is_axis(normal) || !is_axis(x) {
        return None;
    }
    Some(add(center, mul(x, radius)))
}
/// A full sphere's seam: the meridian at longitude zero, south pole to north
/// pole, used once in each direction (the reader maps the loop-less face back
/// to a full sphere).
pub(crate) fn sphere_seam(
    record: &mut Record,
    vertex_of: &mut HashMap<[u64; 3], u32>,
    edge_of: &mut HashMap<([u64; 3], [u64; 3]), u32>,
    arcs: &mut Vec<ArcEdge>,
    circles: &mut Vec<CircleEdge>,
    face: &BrepFace,
    label: &Surface,
) -> Result<Vec<Vec<RawUse>>, LiftRefusal> {
    let Surface::Sphere { frame, radius } = label else {
        return Err(LiftRefusal::unsupported(
            "an internal sphere record lost its kind",
        ));
    };
    let (origin, x, z) = frame_fields(frame);
    let y = normalize(cross(z, x));
    // From the north pole to the south pole through the frame's `x`: the half
    // meridian at longitude zero, which is the one a sphere face's `(u, v)` can
    // trim (the other half is the longitude `pi` meridian).
    let seam = BrepCurve::Arc {
        center: origin,
        normal: y,
        u_dir: z,
        radius: *radius,
        start: add(origin, mul(z, *radius)),
        end: sub(origin, mul(z, *radius)),
    };
    let authored = authored_segment(record, vertex_of, edge_of, arcs, circles, &seam, face.id)?;
    Ok(vec![vec![
        RawUse {
            edge: authored.edge,
            forward: true,
            segment: Segment::Arc,
        },
        RawUse {
            edge: authored.edge,
            forward: false,
            segment: Segment::Arc,
        },
    ]])
}
/// A full torus's seam: its tube circle at longitude zero and its outer equator,
/// each used once in each direction (the reader maps the loop-less face back to
/// a full torus).
pub(crate) fn torus_seam(
    record: &mut Record,
    vertex_of: &mut HashMap<[u64; 3], u32>,
    edge_of: &mut HashMap<([u64; 3], [u64; 3]), u32>,
    arcs: &mut Vec<ArcEdge>,
    circles: &mut Vec<CircleEdge>,
    face: &BrepFace,
    label: &Surface,
) -> Result<Vec<Vec<RawUse>>, LiftRefusal> {
    let Surface::Torus {
        frame,
        major_radius,
        minor_radius,
        ..
    } = label
    else {
        return Err(LiftRefusal::unsupported(
            "an internal torus record lost its kind",
        ));
    };
    let (origin, x, z) = frame_fields(frame);
    let y = normalize(cross(z, x));
    // The one point both circles pass through, computed **once**: the tube
    // circle's seam is `(origin + x·R) + x·r` and the equator's is
    // `origin + x·(R + r)`, and those two expressions differ by a rounding step
    // for most inputs. Vertices dedup on exact bits, so computing them
    // separately would leave the loop unchained (measured: 32 % of axis-aligned
    // and 70 % of general unit frames disagree on the last bit).
    let seam = add(origin, mul(x, major_radius + minor_radius));
    let tube = BrepCurve::Circle {
        center: add(origin, mul(x, *major_radius)),
        // The tube's own normal at longitude zero, so its seam point is the
        // equator point both circles share.
        normal: mul(y, -1.0),
        u_dir: x,
        radius: *minor_radius,
    };
    let equator = BrepCurve::Circle {
        center: origin,
        normal: z,
        u_dir: x,
        radius: major_radius + minor_radius,
    };
    let tube = authored_with_seam(
        record,
        vertex_of,
        edge_of,
        arcs,
        circles,
        &tube,
        face.id,
        Some(seam),
    )?;
    let equator = authored_with_seam(
        record,
        vertex_of,
        edge_of,
        arcs,
        circles,
        &equator,
        face.id,
        Some(seam),
    )?;
    Ok(vec![vec![
        RawUse {
            edge: tube.edge,
            forward: false,
            segment: Segment::Circle,
        },
        RawUse {
            edge: equator.edge,
            forward: true,
            segment: Segment::Circle,
        },
        RawUse {
            edge: tube.edge,
            forward: true,
            segment: Segment::Circle,
        },
        RawUse {
            edge: equator.edge,
            forward: false,
            segment: Segment::Circle,
        },
    ]])
}
/// A frame's `(origin, x, z)` back in the neutral model (see
/// [`surfaces`](super::super::surfaces)).
pub(crate) fn frame_fields(f: &Frame) -> (Point3, Point3, Point3) {
    let origin = point(f.origin);
    let x = normalize(point(f.x_axis));
    let z = normalize(cross(point(f.x_axis), point(f.y_axis)));
    (origin, x, z)
}
/// Rewrite every boundary circle/arc that lies on a labelled curved face so its
/// label's `x` is that face's `x`.
///
/// # Why this is load-bearing
///
/// `solidcore`'s exact-pcurve call writes a circle-about-the-axis pcurve as
/// `u = u0 + sign·t`, where `u0` is the angle from the **surface's** `x` axis to
/// the **circle's** own `x` axis — a **radian** offset applied to the face's form
/// parameter. That is exact only when the two axes coincide (`u0 = 0`), which
/// holds for the shapes this build constructs but not for a body whose rim circles
/// are labelled on another frame (a SAT import keeps ACIS's `u_dir` while the
/// surface's `ref_dir` is, say, the major axis). Such a body used to be refused
/// with a record-level "geometry disagrees with its topology", which names nothing
/// a caller can act on.
///
/// Only the **label** moves: `BrepCurve::Circle`'s `u_dir` is "the radius
/// direction at parameter zero" and `BrepCurve::Arc`'s is the frame's `x`
/// ([`cad_domain::BrepCurve`]), so replacing it changes no point of the boundary —
/// it picks the same points with the same traversal, parameterised from the face's
/// axis.
///
/// The relabel is done here, on the neutral body, rather than with
/// `solidcore::eval::form::on_frame` after the record exists: `on_frame` shifts an
/// **angle** interval, and the record requires a use's pcurve to span exactly the
/// edge's `interval`, so a shifted circle could not be written without also moving
/// its seam vertex. Aligning the label first gives the same circle on the face's
/// frame with the interval the record expects.
///
/// Only a parallel of a **cylinder or a cone** is aligned: their `u` is the only
/// angle and their `v` is a length, so `u0 = 0` is what makes the closed form
/// exact. A sphere's or torus's angular `v` speaks in radians in that same code,
/// so aligning a parallel there would not help; this build never writes such a face
/// (the reader maps only untrimmed spheres and tori, whose seams we build
/// ourselves, already on the face's frame).
pub(crate) fn align_curved_frames(brep: &mut BrepData) -> Result<(), LiftRefusal> {
    let mut axes: Vec<Axis> = Vec::new();
    for shell in &brep.shells {
        for face in &shell.faces {
            if let Some(axis) = Axis::of(&face.surface) {
                axes.push(axis);
            }
        }
    }
    if axes.is_empty() {
        return Ok(());
    }
    for shell in &mut brep.shells {
        for face in &mut shell.faces {
            for loop_ in &mut face.loops {
                for curve in &mut loop_.edges {
                    align_curve(curve, &axes);
                }
            }
        }
    }
    Ok(())
}
/// A labelled curved surface's axis, as [`align_curved_frames`] needs it.
pub(crate) enum Axis {
    Cylinder {
        origin: Point3,
        x: Point3,
        z: Point3,
        radius: f64,
    },
    Cone {
        origin: Point3,
        x: Point3,
        z: Point3,
        radius_at_origin: f64,
        slope: f64,
    },
}
impl Axis {
    pub(crate) fn of(surface: &BrepSurface) -> Option<Self> {
        match surface {
            BrepSurface::Cylinder {
                origin,
                axis,
                ref_dir,
                radius,
            } => Some(Axis::Cylinder {
                origin: *origin,
                x: normalize(*ref_dir),
                z: normalize(*axis),
                radius: *radius,
            }),
            BrepSurface::Cone {
                origin,
                axis,
                ref_dir,
                radius,
                sin_half_angle,
                cos_half_angle,
            } => {
                if cos_half_angle.abs() < 1e-12 {
                    return None;
                }
                Some(Axis::Cone {
                    origin: *origin,
                    x: normalize(*ref_dir),
                    z: normalize(*axis),
                    radius_at_origin: *radius,
                    slope: sin_half_angle / cos_half_angle,
                })
            }
            _ => None,
        }
    }

    fn frame(&self) -> (Point3, Point3, Point3) {
        match self {
            Axis::Cylinder { origin, x, z, .. } | Axis::Cone { origin, x, z, .. } => {
                (*origin, *x, *z)
            }
        }
    }

    /// Whether `(center, radius)` is a **parallel** of this axis: the circle's
    /// plane is square to it, its centre is on it and its radius is the surface's
    /// radius there. Anything else keeps its own label.
    fn carries(&self, center: Point3, radius: f64, normal: Point3, tol: f64) -> bool {
        let (origin, _, z) = self.frame();
        if !is_axis(z) || dot(normalize(normal), z).abs() < 1.0 - 1e-9 {
            return false;
        }
        let offset = sub(center, origin);
        let height = dot(offset, z);
        if length(sub(offset, mul(z, height))) > tol {
            return false;
        }
        let expected = match self {
            Axis::Cylinder { radius: r, .. } => *r,
            Axis::Cone {
                radius_at_origin,
                slope,
                ..
            } => radius_at_origin + height * slope,
        };
        (expected - radius).abs() <= tol.max(1e-9 * expected.abs().max(radius))
    }
}
/// Relabel one curve onto the first axis that carries it (see
/// [`align_curved_frames`]).
pub(crate) fn align_curve(curve: &mut BrepCurve, axes: &[Axis]) {
    let (center, normal, radius) = match curve {
        BrepCurve::Circle {
            center,
            normal,
            radius,
            ..
        }
        | BrepCurve::Arc {
            center,
            normal,
            radius,
            ..
        } => (*center, *normal, *radius),
        _ => return,
    };
    let tol = 1e-6 * (1.0 + radius + length(center));
    for axis in axes {
        if !axis.carries(center, radius, normal, tol) {
            continue;
        }
        let (_, x, _) = axis.frame();
        if !is_axis(x) {
            return;
        }
        match curve {
            BrepCurve::Circle { u_dir, .. } | BrepCurve::Arc { u_dir, .. } => *u_dir = x,
            _ => {}
        }
        return;
    }
}
