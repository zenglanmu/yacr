#![allow(unused_imports, unused_macros)]
use super::*;

/// The edge uses of one face, plus whether a vertex loop (a pole) was present.
pub(crate) struct EdgeUses<'a> {
    pub(crate) edges: Vec<(usize, &'a Edge, bool)>,
    vertex_loop: bool,
}
impl<'a> EdgeUses<'a> {
    /// Every edge used by `face`'s loops, in loop order.
    pub(crate) fn of(record: &'a Record, face: &'a Face) -> Result<Self, LiftRefusal> {
        let mut edges = Vec::new();
        let mut vertex_loop = false;
        for loop_ in &face.loops {
            match loop_ {
                Loop::Edges { edges: uses } => {
                    for use_ in uses {
                        let edge = record.edges.get(use_.edge as usize).ok_or_else(|| {
                            LiftRefusal::unsupported(format!(
                                "a loop references missing edge {}",
                                use_.edge
                            ))
                        })?;
                        edges.push((use_.edge as usize, edge, use_.forward));
                    }
                }
                Loop::Vertex { .. } => vertex_loop = true,
            }
        }
        Ok(EdgeUses { edges, vertex_loop })
    }
}
/// A geometric tolerance for the seam checks below, relative to the feature.
pub(crate) fn tolerance(scale: f64) -> f64 {
    1e-6 * scale.max(1.0)
}
/// Record → neutral B-rep, refusing anything this cut cannot carry.
pub(crate) fn from_record(record: &Record) -> Result<BrepData, LiftRefusal> {
    if record.regions.is_empty() {
        return Err(LiftRefusal::unsupported("a record with no region"));
    }
    if record.regions.iter().any(|region| region.void) {
        return Err(LiftRefusal::unsupported(
            "a record with a void region (a cavity) is not mapped in P1",
        ));
    }
    let mut shells = Vec::new();
    let mut seen = BTreeSet::new();
    // `regions[0]` is the infinite region; the bounded ones follow it.
    for region in record.regions.iter().skip(1) {
        for &index in &region.shells {
            if !seen.insert(index) {
                continue;
            }
            let shell = record.shells.get(index as usize).ok_or_else(|| {
                LiftRefusal::unsupported(format!("a region references missing shell {index}"))
            })?;
            match shell {
                Shell::Faces { faces, wires } => {
                    // A wire edge embedded in a face shell has no slot in the
                    // neutral model (`BrepData` has no wire-edge list), and
                    // dropping it would silently lose geometry, so it is
                    // refused rather than ignored.
                    if !wires.is_empty() {
                        return Err(LiftRefusal::unsupported(format!(
                            "a face shell embeds {} wire edge(s); the neutral model has no \
                             wire-edge slot, so they would be lost",
                            wires.len()
                        )));
                    }
                    shells.push(shell_of(record, index, faces)?);
                }
                Shell::Wire { .. } => {
                    return Err(LiftRefusal::unsupported(
                        "a wire shell is a 1D body, not a solid face shell; not mapped in P1",
                    ));
                }
                Shell::Vertex { .. } => {
                    return Err(LiftRefusal::unsupported(
                        "a vertex shell is a 0D body, not a solid face shell; not mapped in P1",
                    ));
                }
            }
        }
    }
    if shells.is_empty() {
        return Err(LiftRefusal::unsupported(
            "a record with no bounded face shell has no solid body to map",
        ));
    }
    Ok(BrepData {
        shells,
        placement: None,
        // The record does state one body tolerance (a length); a zero or
        // non-finite one is not a stated length, so it stays unspecified rather
        // than becoming `Some(0.0)`.
        //
        // Read `Some(1e-7)` here as "this record's tolerance", not as a number the
        // *producer* stated: `1e-7` is this crate's own
        // [`DEFAULT_TOLERANCE`](super::super::DEFAULT_TOLERANCE), which `lift` uses when
        // a neutral body states none, so a body that never had a tolerance comes
        // back with our default. The value is honest (it is the tolerance the
        // record really carries); its authorship is not.
        tolerance: Some(record.tolerance)
            .filter(|tolerance| tolerance.is_finite() && *tolerance > 0.0),
        kernel_record: None,
    })
}
pub(crate) fn shell_of(
    record: &Record,
    index: u32,
    uses: &[OrientedFace],
) -> Result<BrepShell, LiftRefusal> {
    let mut faces = Vec::with_capacity(uses.len());
    for use_ in uses {
        faces.push(face_of(record, use_)?);
    }
    Ok(BrepShell { id: index, faces })
}
pub(crate) fn face_of(record: &Record, use_: &OrientedFace) -> Result<BrepFace, LiftRefusal> {
    let index = use_.face;
    let face = record.faces.get(index as usize).ok_or_else(|| {
        LiftRefusal::unsupported(format!("a shell references missing face {index}"))
    })?;
    let surface = surface::to_brep(&face.surface)?;
    let loops = match &surface {
        BrepSurface::Plane { .. } => literal_loops(record, face)?,
        // A form surface has no parametrisation this build knows, so its loops
        // are mapped literally: one curve per oriented edge, exactly as a plane's.
        BrepSurface::Nurbs { .. } => literal_loops(record, face)?,
        BrepSurface::Cylinder {
            origin,
            axis,
            radius,
            ..
        } => match cylinder_loops(record, face, *origin, *axis, *radius)? {
            Some(loops) => loops,
            // Not the two-full-circle band the display tessellator needs (a
            // trimmed side face): its loops are real boundary curves, so they map
            // literally. That face lifts; only its *display* is partial.
            None => literal_loops(record, face)?,
        },
        BrepSurface::Cone {
            origin,
            axis,
            radius,
            sin_half_angle,
            cos_half_angle,
            ..
        } => match cone_loops(
            record,
            face,
            *origin,
            *axis,
            *radius,
            *sin_half_angle,
            *cos_half_angle,
        )? {
            Some(loops) => loops,
            None => literal_loops(record, face)?,
        },
        BrepSurface::Sphere {
            center,
            radius,
            pole,
            ..
        } => sphere_loops(record, face, *center, *radius, *pole)?,
        BrepSurface::Torus {
            major_radius,
            minor_radius,
            ..
        } => torus_loops(record, face, *major_radius, *minor_radius)?,
        BrepSurface::Unsupported { type_key } => {
            return Err(LiftRefusal::unsupported(format!(
                "an unsupported surface '{type_key}' cannot be mapped"
            )));
        }
    };
    Ok(BrepFace {
        id: index,
        surface,
        reversed: !use_.forward,
        loops,
        // The record's `(u, v)` box, verbatim: this is the only source of it, and
        // the neutral model never reparameterises a face, so there is nothing to
        // derive it from when a writer later needs it.
        domain: Some(face.domain),
        // The pinned record has no per-face tolerance (one per body, edge and
        // vertex), so a face's value is unspecified rather than copied from the
        // body's.
        tolerance: None,
    })
}
/// A face whose loops map literally: every loop becomes one curve per oriented
/// edge, in loop order.
///
/// Used for a plane (whose `(u, v)` is affine, so the loop *is* its boundary) and
/// for a form surface (which has no parametrisation this build evaluates, so a
/// literal loop is all it can carry). A vertex loop is refused: the neutral model
/// has no point-curve, and only a full cone's degenerate apex is given one.
pub(crate) fn literal_loops(record: &Record, face: &Face) -> Result<Vec<BrepLoop>, LiftRefusal> {
    let mut loops = Vec::with_capacity(face.loops.len());
    for loop_ in &face.loops {
        let Loop::Edges { edges } = loop_ else {
            return Err(LiftRefusal::unsupported(
                "a vertex loop on a face with literal loops is not mapped in P1",
            ));
        };
        if edges.is_empty() {
            return Err(LiftRefusal::unsupported("an empty face loop"));
        }
        let mut curves = Vec::with_capacity(edges.len());
        for use_ in edges {
            let edge = record.edges.get(use_.edge as usize).ok_or_else(|| {
                LiftRefusal::unsupported(format!("a loop references missing edge {}", use_.edge))
            })?;
            curves.push(curve::to_brep(record, edge, use_.forward)?);
        }
        loops.push(BrepLoop { edges: curves });
    }
    if loops.is_empty() {
        return Err(LiftRefusal::unsupported(
            "a face without a boundary loop cannot be mapped",
        ));
    }
    Ok(loops)
}
/// A cylindrical lateral face in its **normalised** two-full-circle form, or
/// `None` when it is not that shape.
///
/// The display tessellator draws a cylinder strip from exactly two full-circle
/// loops, so a band is normalised to that here (the seam lines are verified on
/// the surface and dropped). Anything else — a trimmed side face bounded by arcs
/// — is not normalised: the caller maps its loops literally, which lifts but
/// displays as a partial body naming that face.
pub(crate) fn cylinder_loops(
    record: &Record,
    face: &Face,
    origin: Point3,
    axis: Point3,
    radius: f64,
) -> Result<Option<Vec<BrepLoop>>, LiftRefusal> {
    let uses = EdgeUses::of(record, face)?;
    if uses.vertex_loop {
        return Ok(None);
    }
    let mut circles: Vec<BrepCurve> = Vec::new();
    let mut seen = BTreeSet::new();
    for (edge_index, edge, _forward) in &uses.edges {
        if let Some((center, normal, u_dir, circle_radius)) = curve::circle(&edge.curve) {
            if !curve::closed(edge) {
                return Ok(None);
            }
            if seen.insert(*edge_index) {
                circles.push(BrepCurve::Circle {
                    center,
                    normal,
                    u_dir,
                    radius: circle_radius,
                });
            }
            continue;
        }
        let (start, end) = curve::endpoints(record, edge, true).ok_or_else(|| {
            LiftRefusal::unsupported(format!(
                "a cylindrical face with a '{}' boundary curve is not mapped in P1",
                curve::type_key(&edge.curve)
            ))
        })?;
        for p in [start, end] {
            let offset = sub(p, origin);
            let axial = dot(offset, axis);
            let radial = length(sub(offset, mul(axis, axial)));
            if (radial - radius).abs() > tolerance(radius.max(length(offset))) {
                return Err(LiftRefusal::unsupported(
                    "a cylindrical face has a boundary line that does not lie on the cylinder",
                ));
            }
        }
    }
    if circles.len() != 2 {
        return Ok(None);
    }
    Ok(Some(
        circles
            .into_iter()
            .map(|circle| BrepLoop {
                edges: vec![circle],
            })
            .collect(),
    ))
}
/// A cone lateral face in its **normalised** form: one or two full circles plus,
/// for a full cone, the degenerate apex loop the neutral tessellator recognises.
/// `None` when the face is not that shape (the caller maps its loops literally).
///
/// A zero-slope cone never reaches this function: [`surface::to_brep`] maps an
/// exactly zero half angle to [`cad_domain::BrepSurface::Cylinder`], because that
/// is what such a record face *is* and a cone label this build cannot write back
/// would be lost on the next lift (a round fillet is recorded exactly that way).
/// The slope test below therefore stays as a **defensive** guard for a
/// `BrepSurface::Cone` that states no slope by other means; it is unreachable
/// from a record read through [`surface::to_brep`].
pub(crate) fn cone_loops(
    record: &Record,
    face: &Face,
    origin: Point3,
    axis: Point3,
    radius: f64,
    sin_half_angle: f64,
    cos_half_angle: f64,
) -> Result<Option<Vec<BrepLoop>>, LiftRefusal> {
    if !cos_half_angle.is_finite() || cos_half_angle.abs() < 1e-9 {
        return Err(LiftRefusal::unsupported(
            "a cone with a zero cosine half angle is a disc, not a lateral face",
        ));
    }
    let slope = sin_half_angle / cos_half_angle;
    if !slope.is_finite() || slope.abs() < 1e-12 {
        return Err(LiftRefusal::unsupported(
            "a cone with no slope is a cylinder, not a lateral face",
        ));
    }
    let apex = add(origin, mul(axis, -radius / slope));
    let apex_tolerance = tolerance(radius + length(sub(apex, origin)));
    let uses = EdgeUses::of(record, face)?;
    let mut circles: Vec<BrepCurve> = Vec::new();
    let mut seen = BTreeSet::new();
    let mut has_apex = uses.vertex_loop;
    for (edge_index, edge, _forward) in &uses.edges {
        if let Some((center, normal, u_dir, circle_radius)) = curve::circle(&edge.curve) {
            if !curve::closed(edge) {
                return Ok(None);
            }
            let level = dot(sub(center, origin), axis);
            let expected = radius + slope * level;
            if (expected - circle_radius).abs() > tolerance(expected.abs().max(circle_radius)) {
                return Err(LiftRefusal::unsupported(
                    "a cone boundary circle does not lie on the cone",
                ));
            }
            if seen.insert(*edge_index) {
                circles.push(BrepCurve::Circle {
                    center,
                    normal,
                    u_dir,
                    radius: circle_radius,
                });
            }
            continue;
        }
        let (start, end) = curve::endpoints(record, edge, true).ok_or_else(|| {
            LiftRefusal::unsupported(format!(
                "a cone face with a '{}' boundary curve is not mapped in P1",
                curve::type_key(&edge.curve)
            ))
        })?;
        // The full cone's seam runs base → apex; it marks the singular boundary
        // rather than a real trim, exactly as the neutral tessellator expects.
        if start == end
            || length(sub(start, apex)) <= apex_tolerance
            || length(sub(end, apex)) <= apex_tolerance
        {
            has_apex = true;
        }
    }
    if circles.is_empty() || circles.len() > 2 {
        return Ok(None);
    }
    if circles.len() == 2 && has_apex {
        return Err(LiftRefusal::unsupported(
            "a cone face bounded by two circles and an apex is inconsistent",
        ));
    }
    if circles.len() == 1 && !has_apex {
        return Err(LiftRefusal::unsupported(
            "a cone face bounded by one circle but no apex is not mapped in P1",
        ));
    }
    let mut loops: Vec<BrepLoop> = circles
        .into_iter()
        .map(|circle| BrepLoop {
            edges: vec![circle],
        })
        .collect();
    if has_apex {
        loops.push(BrepLoop {
            edges: vec![BrepCurve::Unsupported {
                type_key: super::super::loops::APEX_WITHOUT_CURVE.into(),
            }],
        });
    }
    Ok(Some(loops))
}
