#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) struct Pending {
    pub(crate) surface: Surface,
    pub(crate) nurbs: Option<Surface>,
    pub(crate) domain: [[f64; 2]; 2],
    /// The plane frame the `(u, v)` pcurves are projected into; `None` for a
    /// non-planar face, whose pcurves the kernel computes.
    pub(crate) plane: Option<PlaneFrame>,
    pub(crate) raw: Vec<Vec<RawUse>>,
}
impl Pending {
    /// The surface whose parameters this face's `(u, v)` are in: its form when it
    /// has one, else its label (`record::Face::parameters`).
    pub(crate) fn parameters(&self) -> &Surface {
        self.nurbs.as_ref().unwrap_or(&self.surface)
    }
}
/// Write one face's surface, `(u, v)` box and loop **geometry** (no pcurves).
#[allow(clippy::too_many_arguments)] // the two edge/figure maps and the two dedup lists are all mutable borrows of the record walk
pub(crate) fn write_face_geometry(
    record: &mut Record,
    vertex_of: &mut HashMap<[u64; 3], u32>,
    edge_of: &mut HashMap<([u64; 3], [u64; 3]), u32>,
    arcs: &mut Vec<ArcEdge>,
    circles: &mut Vec<CircleEdge>,
    face: &BrepFace,
    written: Written,
) -> Result<Pending, LiftRefusal> {
    match written {
        Written::Plane { surface, frame } => {
            let (raw, corners) = write_loops(record, vertex_of, edge_of, arcs, circles, face)?;
            let domain = domain(frame.origin, frame.u_axis, frame.v_axis, &corners);
            Ok(Pending {
                surface,
                nurbs: None,
                domain,
                plane: Some(frame),
                raw,
            })
        }
        Written::Labelled { label, kind } => {
            let raw = labelled_loops(
                record, vertex_of, edge_of, arcs, circles, face, &label, kind,
            )?;
            let box_ = surfaces::label_box(face, &label).ok_or_else(|| {
                LiftRefusal::unsupported(format!(
                    "face {} is a {} surface whose boundary does not pin a positive (u, v) box, \
                     so no exact form can be written for it",
                    face.id,
                    kind.name()
                ))
            })?;
            let (nurbs, domain) = surfaces::form_of(face, &label, box_)?;
            Ok(Pending {
                surface: label,
                nurbs: Some(nurbs),
                domain,
                plane: None,
                raw,
            })
        }
        Written::Form { label } => {
            let domain = face.domain.ok_or_else(|| {
                LiftRefusal::unsupported(format!(
                    "face {} is a NURBS surface with no (u, v) domain",
                    face.id
                ))
            })?;
            let (raw, _) = write_loops(record, vertex_of, edge_of, arcs, circles, face)?;
            Ok(Pending {
                surface: label,
                nurbs: None,
                domain,
                plane: None,
                raw,
            })
        }
    }
}
/// The loop geometry of a labelled curved face.
///
/// A **ring** face (a cylinder's or a cone's side) is written as the record's
/// band: one loop of `[lower circle, seam, upper circle, seam]`, the seam being
/// the generator at the circles' own reference direction, traversed up one side
/// and down the other. The reader normalises exactly this shape back into one
/// full-circle loop per boundary (which is what the display tessellator needs),
/// so the neutral body never carries the seam; the seam is reconstructed here
/// from the two circles. Any other boundary (an arc-bounded patch) is written
/// literally, one record edge per authored curve.
///
/// An untrimmed **sphere** or **torus** has no loops at all (the reader drops
/// its seam), so its seam is reconstructed: the sphere's meridian from the south
/// pole to the north pole, used twice; the torus's tube circle at longitude zero
/// and its outer equator, each used twice.
#[allow(clippy::too_many_arguments)]
pub(crate) fn labelled_loops(
    record: &mut Record,
    vertex_of: &mut HashMap<[u64; 3], u32>,
    edge_of: &mut HashMap<([u64; 3], [u64; 3]), u32>,
    arcs: &mut Vec<ArcEdge>,
    circles: &mut Vec<CircleEdge>,
    face: &BrepFace,
    label: &Surface,
    kind: CurvedKind,
) -> Result<Vec<Vec<RawUse>>, LiftRefusal> {
    match kind {
        CurvedKind::Cylinder | CurvedKind::Cone => {
            if let Some(raw) =
                ring_loops(record, vertex_of, edge_of, arcs, circles, face, label, kind)?
            {
                return Ok(vec![raw]);
            }
            let (raw, _) = write_loops(record, vertex_of, edge_of, arcs, circles, face)?;
            Ok(raw)
        }
        CurvedKind::Sphere => {
            if !face.loops.is_empty() {
                let (raw, _) = write_loops(record, vertex_of, edge_of, arcs, circles, face)?;
                return Ok(raw);
            }
            sphere_seam(record, vertex_of, edge_of, arcs, circles, face, label)
        }
        CurvedKind::Torus => {
            if !face.loops.is_empty() {
                let (raw, _) = write_loops(record, vertex_of, edge_of, arcs, circles, face)?;
                return Ok(raw);
            }
            torus_seam(record, vertex_of, edge_of, arcs, circles, face, label)
        }
    }
}
/// The record band loop of a cylinder/cone side face read in its normalised
/// two-circle form, or `None` when the face is not that shape.
#[allow(clippy::too_many_arguments)]
pub(crate) fn ring_loops(
    record: &mut Record,
    vertex_of: &mut HashMap<[u64; 3], u32>,
    edge_of: &mut HashMap<([u64; 3], [u64; 3]), u32>,
    arcs: &mut Vec<ArcEdge>,
    circles: &mut Vec<CircleEdge>,
    face: &BrepFace,
    label: &Surface,
    kind: CurvedKind,
) -> Result<Option<Vec<RawUse>>, LiftRefusal> {
    let (origin, axis) = match label {
        Surface::Cylinder { frame, .. } | Surface::Cone { frame, .. } => {
            let (origin, _, z) = frame_fields(frame);
            (origin, z)
        }
        _ => return Ok(None),
    };
    // A band is one or two full circles, plus (for a full cone) the reader's
    // degenerate apex marker, which is a loop with no curve at all.
    let mut ring: Vec<BrepCurve> = Vec::with_capacity(2);
    let mut has_apex = false;
    for loop_ in &face.loops {
        match loop_.edges.as_slice() {
            [only] if matches!(only, BrepCurve::Circle { .. }) => ring.push(only.clone()),
            [BrepCurve::Unsupported { type_key }] if type_key == APEX_WITHOUT_CURVE => {
                has_apex = true
            }
            _ => return Ok(None),
        }
    }
    match ring.as_slice() {
        [first, second] if !has_apex => band_loops(
            record, vertex_of, edge_of, arcs, circles, face, kind, origin, axis, first, second,
        ),
        [base] if has_apex => apex_band(
            record, vertex_of, edge_of, arcs, circles, face, kind, label, origin, axis, base,
        ),
        _ => Ok(None),
    }
}
/// The record band of a two-circle cylinder/cone side face.
#[allow(clippy::too_many_arguments)]
pub(crate) fn band_loops(
    record: &mut Record,
    vertex_of: &mut HashMap<[u64; 3], u32>,
    edge_of: &mut HashMap<([u64; 3], [u64; 3]), u32>,
    arcs: &mut Vec<ArcEdge>,
    circles: &mut Vec<CircleEdge>,
    face: &BrepFace,
    kind: CurvedKind,
    origin: Point3,
    axis: Point3,
    first: &BrepCurve,
    second: &BrepCurve,
) -> Result<Option<Vec<RawUse>>, LiftRefusal> {
    let level = |curve: &BrepCurve| match curve {
        BrepCurve::Circle { center, .. } => dot(sub(*center, origin), axis),
        _ => f64::NAN,
    };
    let (lower, upper) = if level(first) <= level(second) {
        (first, second)
    } else {
        (second, first)
    };

    // The seam points come from the neutral circles, so the record edges can be
    // created in the order the loop first names them (circle, seam, circle): the
    // record's canonical order is "edges walking faces → loops → uses".
    let mut seams = Vec::with_capacity(2);
    for curve in [lower, upper] {
        let (center, radius) = match curve {
            BrepCurve::Circle { center, radius, .. } => (*center, *radius),
            _ => unreachable!("the ring is two circles"),
        };
        seams.push(seam_point(center, radius, curve).ok_or_else(|| {
            LiftRefusal::placement(format!(
                "face {} has a circular boundary with a degenerate frame",
                face.id
            ))
        })?);
    }
    let [lower_seam, upper_seam] = seams.as_slice() else {
        return Ok(None);
    };
    let radial_of = |p: Point3| {
        let offset = sub(p, origin);
        sub(offset, mul(axis, dot(offset, axis)))
    };
    let (lower_radial, upper_radial) = (radial_of(*lower_seam), radial_of(*upper_seam));
    let aligned = if length(lower_radial) > 1e-12 && length(upper_radial) > 1e-12 {
        length(sub(normalize(lower_radial), normalize(upper_radial))) <= 1e-6
    } else {
        length(sub(lower_radial, upper_radial)) <= 1e-6 * (1.0 + length(sub(*lower_seam, origin)))
    };
    if !aligned {
        return Err(LiftRefusal::unsupported(format!(
            "face {} is a {} surprise: its two boundary circles' reference points are not on one \
             generator, so the seam the record needs would not be a straight edge on the surface",
            face.id,
            kind.name()
        )));
    }
    let lower_edge = authored_segment(record, vertex_of, edge_of, arcs, circles, lower, face.id)?;
    let up = authored_segment(
        record,
        vertex_of,
        edge_of,
        arcs,
        circles,
        &BrepCurve::Line {
            start: *lower_seam,
            end: *upper_seam,
        },
        face.id,
    )?;
    let upper_edge = authored_segment(record, vertex_of, edge_of, arcs, circles, upper, face.id)?;
    let down = authored_segment(
        record,
        vertex_of,
        edge_of,
        arcs,
        circles,
        &BrepCurve::Line {
            start: *upper_seam,
            end: *lower_seam,
        },
        face.id,
    )?;
    // Counter-clockwise in `(u, v)` seen along the surface's natural normal:
    // the lower circle forwards, up at `u = 2π`, the upper circle backwards, down
    // at `u = 0`.
    Ok(Some(vec![
        RawUse {
            edge: lower_edge.edge,
            forward: true,
            segment: Segment::Circle,
        },
        RawUse {
            edge: up.edge,
            forward: true,
            segment: Segment::Line {
                start: *lower_seam,
                end: *upper_seam,
            },
        },
        RawUse {
            edge: upper_edge.edge,
            forward: false,
            segment: Segment::Circle,
        },
        RawUse {
            edge: down.edge,
            forward: down.forward,
            segment: Segment::Line {
                start: *upper_seam,
                end: *lower_seam,
            },
        },
    ]))
}
/// The record band of a **full cone**: one base circle and the apex.
///
/// The apex is not a loop of its own in a record this build can write (`Loop` has
/// `Vertex` but the kernel's own cone record uses two uses of one generator whose
/// far end is the apex, and a seam loop must be edges). So the band is
/// `[base circle, generator up, generator down]`: a triangle in `(u, v)` whose
/// area is `2πh/2`, counter-clockwise about the surface's natural normal. The
/// generator is a straight ruling of the cone, so its pcurve is exact
/// (`u` constant, `v` from `0` to the apex's height).
#[allow(clippy::too_many_arguments)]
pub(crate) fn apex_band(
    record: &mut Record,
    vertex_of: &mut HashMap<[u64; 3], u32>,
    edge_of: &mut HashMap<([u64; 3], [u64; 3]), u32>,
    arcs: &mut Vec<ArcEdge>,
    circles: &mut Vec<CircleEdge>,
    face: &BrepFace,
    kind: CurvedKind,
    label: &Surface,
    origin: Point3,
    axis: Point3,
    base: &BrepCurve,
) -> Result<Option<Vec<RawUse>>, LiftRefusal> {
    let Surface::Cone { half_angle, .. } = label else {
        return Ok(None);
    };
    let Some(apex) = apex_point(origin, axis, *half_angle, label) else {
        return Ok(None);
    };
    let (center, radius) = match base {
        BrepCurve::Circle { center, radius, .. } => (*center, *radius),
        _ => return Ok(None),
    };
    let seam = seam_point(center, radius, base).ok_or_else(|| {
        LiftRefusal::placement(format!(
            "face {} has a circular boundary with a degenerate frame",
            face.id
        ))
    })?;
    // The generator runs from the base rim to the apex and back. Both endpoints
    // must be one ruling: the apex is on the axis, so its radial part is zero.
    let base_edge = authored_segment(record, vertex_of, edge_of, arcs, circles, base, face.id)?;
    let up = authored_segment(
        record,
        vertex_of,
        edge_of,
        arcs,
        circles,
        &BrepCurve::Line {
            start: seam,
            end: apex,
        },
        face.id,
    )?;
    let down = authored_segment(
        record,
        vertex_of,
        edge_of,
        arcs,
        circles,
        &BrepCurve::Line {
            start: apex,
            end: seam,
        },
        face.id,
    )?;
    let _ = kind;
    Ok(Some(vec![
        RawUse {
            edge: base_edge.edge,
            forward: true,
            segment: Segment::Circle,
        },
        RawUse {
            edge: up.edge,
            forward: true,
            segment: Segment::Line {
                start: seam,
                end: apex,
            },
        },
        RawUse {
            edge: down.edge,
            forward: down.forward,
            segment: Segment::Line {
                start: apex,
                end: seam,
            },
        },
    ]))
}
