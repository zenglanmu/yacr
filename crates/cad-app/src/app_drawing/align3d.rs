//! 3DALIGN edit command.
//!
//! 3DALIGN aligns the current selection between two **right-handed 3D frames**
//! built from three source points and three corresponding destination points.
//! The transform is the rigid proper motion (rotation + translation) that maps
//! the source frame onto the destination frame; it is applied **in place** in
//! one transaction with one undo step.
//!
//! Input shape: `CommandPayload::Points` with exactly six points — the three
//! source points followed by the three destination points (the grouped form the
//! host builds from the interactive capture; the interactive capture itself
//! interleaves source/destination per pair, exactly like ALIGN, and the host
//! regroups them). The selection is the session selection (the tool started
//! with it), matching the 2D ALIGN `Points` form.
//!
//! Semantics (AutoCAD 2026 3DALIGN and the 2D ALIGN three-pair precedent):
//!
//! * source point 1 maps to destination point 1, source 2 to destination 2 and
//!   source 3 to destination 3;
//! * the transform is **rigid**: three point pairs never scale (AutoCAD offers
//!   the `Scale` prompt only for two pairs), so a destination triangle whose
//!   corresponding side lengths differ is refused by name (`3dalign.non_congruent`)
//!   instead of being approximated by a similarity;
//! * there is **no reflection**: the frames are both right-handed by
//!   construction (`u1 = normalize(p2 − p1)`, `u3 = normalize((p2 − p1) × (p3 − p1))`,
//!   `u2 = u3 × u1`) and `R = V·Uᵀ` therefore has determinant `+1`; a defensive
//!   left-handed-frame check refuses `3dalign.mirrored` instead of reflecting.
//!   Unlike the planar (+Z) 2D ALIGN subset, a "mirror-order" 3D triangle pair
//!   is a valid **proper** 180° rotation about the shared edge in full 3D, so it
//!   maps exactly and is accepted — the source geometry is rotated, never
//!   reflected;
//! * the three pairs must be non-degenerate (first two points distinct, three
//!   points non-collinear) on both sides (`3dalign.source_degenerate` /
//!   `3dalign.dest_degenerate`), and every coordinate must be finite
//!   (`3dalign.non_finite`).
//!
//! Applied through the shared `transform_selection` funnel, so the conversion
//! of every supported kind (LINE/CIRCLE/ARC/ELLIPSE/SPLINE/POLYLINE/POINT/TEXT/
//! MTEXT/INSERT/HATCH/Body3d/…) and the layer/attribute preservation are exactly
//! ROTATE3D's; a selected kind the funnel cannot transform refuses the **whole**
//! command (`3dalign.unsupported_geometry`) with no partial write. An identity
//! transform is the named no-op `3dalign.unchanged`: no transaction, no revision
//! bump, no undo entry.
//!
//! NOT IMPLEMENTED: the one-pair and two-pair 3DALIGN forms, scaling, and
//! reflection-copy semantics. (Use the 2D ALIGN path for the one/two-pair
//! shapes.)

use super::*;

/// The minimum first-pair length that defines a direction.
const MIN_ALIGN3D_EXTENT: f64 = 1e-12;

/// The tolerance used to recognise an identity transform and congruent
/// triangle pairs.
const ALIGN3D_TOLERANCE: f64 = 1e-9;

impl Application {
    /// 3DALIGN the selected entities from three 3D point pairs.
    ///
    /// See the module docs for the input shape and the named refusals.
    pub(crate) fn align3d_entities(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let (sources, dests) = align3d_points(command)?;
        let refs = session.selection.refs().to_vec();
        if refs.is_empty() {
            return Err(CadError::InvalidInput(
                "3dalign.selection: 3DALIGN transforms the current selection; select at least \
                 one object"
                    .into(),
            ));
        }
        let transform = align3d_transform(sources, dests)?;
        if align3d_is_identity(&transform) {
            return Ok(CommandOutcome {
                objects: Vec::new(),
                changes: None,
                diagnostics: vec![Diagnostic {
                    object: None,
                    code: "3dalign.unchanged".into(),
                    message: "3DALIGN: the point pairs define the identity transform; nothing \
                              was moved"
                        .into(),
                }],
                measurement: None,
                point_report: None,
            });
        }
        self.transform_selection(
            command,
            &refs,
            &transform,
            "align3d entities",
            "align3d",
            "Align3D",
            "3DALIGN",
            // ASCII verb: the shared action slot only reaches pre-existing
            // sub-element/instance diagnostic templates (same as ALIGN).
            "align3d",
        )
        .map_err(align3d_error)
    }
}

/// Read the three source points and the three destination points from the
/// typed `Points` payload.
fn align3d_points(command: &Command) -> CadResult<([Point3; 3], [Point3; 3])> {
    let CommandPayload::Points(points) = &command.payload else {
        return Err(CadError::InvalidInput(
            "3dalign.points: 3DALIGN takes six typed points (three source points followed by \
             three destination points)"
                .into(),
        ));
    };
    if points.len() != 6 {
        return Err(CadError::InvalidInput(format!(
            "3dalign.points: 3DALIGN takes six typed points (three source points followed by \
             three destination points), got {}",
            points.len()
        )));
    }
    Ok((
        [points[0], points[1], points[2]],
        [points[3], points[4], points[5]],
    ))
}

/// Relabel the shared transform funnel's refusals with the `3dalign.` family:
/// an untransformable selected kind becomes `3dalign.unsupported_geometry`; a
/// foreign/missing selection reference becomes `3dalign.selection`. Every other
/// refusal keeps its original kind and message.
fn align3d_error(error: CadError) -> CadError {
    match error {
        CadError::Unsupported(reason) if reason.starts_with("3DALIGN cannot transform") => {
            CadError::Unsupported(format!("3dalign.unsupported_geometry: {reason}"))
        }
        CadError::InvalidInput(message)
            if message.starts_with("Align3D ") || message.contains(" does not exist") =>
        {
            CadError::InvalidInput(format!("3dalign.selection: {message}"))
        }
        other => other,
    }
}

/// Solve the rigid proper transform mapping the source triangle onto the
/// destination triangle.
///
/// Both frames are right-handed, so `R = V·Uᵀ` is a proper rotation (det `+1`)
/// and `t = q1 − R·p1`. All validation happens before any write.
fn align3d_transform(sources: [Point3; 3], dests: [Point3; 3]) -> CadResult<Transform3> {
    for point in sources.iter().chain(dests.iter()) {
        if !align3d_finite(point) {
            return Err(CadError::InvalidInput(
                "3dalign.non_finite: 3DALIGN points must be finite".into(),
            ));
        }
    }
    let source_first = align3d_sub(sources[1], sources[0]);
    let dest_first = align3d_sub(dests[1], dests[0]);
    let source_first_len = align3d_len(source_first);
    let dest_first_len = align3d_len(dest_first);
    if source_first_len <= MIN_ALIGN3D_EXTENT {
        return Err(CadError::InvalidInput(
            "3dalign.source_degenerate: the first two source points coincide, so there is no \
             direction"
                .into(),
        ));
    }
    if dest_first_len <= MIN_ALIGN3D_EXTENT {
        return Err(CadError::InvalidInput(
            "3dalign.dest_degenerate: the first two destination points coincide".into(),
        ));
    }
    // A collinear triple spans no plane and defines no frame: the cross product
    // length is `|p2−p1| times the distance of p3 from the first-pair line`.
    let source_normal = align3d_cross(source_first, align3d_sub(sources[2], sources[0]));
    let dest_normal = align3d_cross(dest_first, align3d_sub(dests[2], dests[0]));
    if align3d_len(source_normal) <= MIN_ALIGN3D_EXTENT * source_first_len {
        return Err(CadError::InvalidInput(
            "3dalign.source_degenerate: the three source points are collinear; no 3D frame \
             exists"
                .into(),
        ));
    }
    if align3d_len(dest_normal) <= MIN_ALIGN3D_EXTENT * dest_first_len {
        return Err(CadError::InvalidInput(
            "3dalign.dest_degenerate: the three destination points are collinear; no 3D frame \
             exists"
                .into(),
        ));
    }

    // Every corresponding side must have the same length: a rigid transform
    // preserves the triangle's shape, so a difference is a non-congruent pair
    // (three point pairs never scale).
    let mut scale: f64 = 0.0;
    for (a, b) in [(0usize, 1usize), (1, 2), (2, 0)] {
        scale = scale.max(align3d_distance(sources[a], sources[b]));
        scale = scale.max(align3d_distance(dests[a], dests[b]));
    }
    let allowed = ALIGN3D_TOLERANCE * scale;
    for (a, b) in [(0usize, 1usize), (1, 2), (2, 0)] {
        let source_side = align3d_distance(sources[a], sources[b]);
        let dest_side = align3d_distance(dests[a], dests[b]);
        if (source_side - dest_side).abs() > allowed {
            return Err(CadError::InvalidInput(format!(
                "3dalign.non_congruent: side {}→{} is {source_side:.9} long but its destination \
                 is {dest_side:.9}; 3DALIGN is a rigid rotation + translation with no scaling",
                a + 1,
                b + 1
            )));
        }
    }

    let source_frame = align3d_frame(sources).ok_or_else(|| {
        CadError::InvalidInput(
            "3dalign.source_degenerate: the source points define no 3D frame".into(),
        )
    })?;
    let dest_frame = align3d_frame(dests).ok_or_else(|| {
        CadError::InvalidInput(
            "3dalign.dest_degenerate: the destination points define no 3D frame".into(),
        )
    })?;
    // R = V·Uᵀ: the frame columns are the basis vectors, so R maps u_i to v_i.
    let mut matrix = [[0.0f64; 4]; 4];
    for (row, values) in matrix.iter_mut().take(3).enumerate() {
        for (column, cell) in values.iter_mut().take(3).enumerate() {
            *cell = (0..3)
                .map(|axis| {
                    align3d_component(dest_frame[axis], row)
                        * align3d_component(source_frame[axis], column)
                })
                .sum();
        }
    }
    matrix[3][3] = 1.0;
    let rotation = Transform3 { matrix };
    let determinant = rotation.determinant();
    if !determinant.is_finite() || determinant <= 0.0 {
        return Err(CadError::InvalidInput(
            "3dalign.mirrored: the destination frame is left-handed; 3DALIGN is a proper \
             rotation + translation and refuses reflection"
                .into(),
        ));
    }
    let translated = align3d_sub(dests[0], rotation.apply_point(sources[0]));
    for (row, value) in [translated.x, translated.y, translated.z]
        .into_iter()
        .enumerate()
    {
        matrix[row][3] = value;
    }
    let transform = Transform3 { matrix };
    // Defence in depth: the three pairs must map onto the destination, not just
    // share its side lengths.
    for (index, source, dest) in [(1usize, sources[1], dests[1]), (2, sources[2], dests[2])] {
        let residual = align3d_distance(transform.apply_point(source), dest);
        if !residual.is_finite() || residual > allowed {
            return Err(CadError::InvalidInput(format!(
                "3dalign.non_congruent: point pair {} is {residual:.9} away from the rigid \
                 transform fixed by the three point pairs",
                index + 1
            )));
        }
    }
    Ok(transform)
}

/// The right-handed orthonormal frame `[u1, u2, u3]` of a point triple:
/// `u1 = normalize(p2 − p1)`, `u3 = normalize((p2 − p1) × (p3 − p1))`,
/// `u2 = u3 × u1`. `None` when the triple is degenerate or non-finite.
fn align3d_frame(points: [Point3; 3]) -> Option<[Point3; 3]> {
    let first = align3d_sub(points[1], points[0]);
    let second = align3d_sub(points[2], points[0]);
    let u1 = align3d_unit(first)?;
    let u3 = align3d_unit(align3d_cross(first, second))?;
    let u2 = align3d_cross(u3, u1);
    Some([u1, u2, u3])
}

/// Whether an affine transform is the identity (within [`ALIGN3D_TOLERANCE`]).
fn align3d_is_identity(transform: &Transform3) -> bool {
    let m = &transform.matrix;
    for (row, values) in m.iter().enumerate() {
        for (column, value) in values.iter().enumerate() {
            let expected = if row == column { 1.0 } else { 0.0 };
            if (value - expected).abs() > ALIGN3D_TOLERANCE {
                return false;
            }
        }
    }
    true
}

fn align3d_finite(point: &Point3) -> bool {
    point.x.is_finite() && point.y.is_finite() && point.z.is_finite()
}

fn align3d_sub(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x - b.x,
        y: a.y - b.y,
        z: a.z - b.z,
    }
}

fn align3d_cross(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.y * b.z - a.z * b.y,
        y: a.z * b.x - a.x * b.z,
        z: a.x * b.y - a.y * b.x,
    }
}

fn align3d_len(v: Point3) -> f64 {
    v.x.hypot(v.y).hypot(v.z)
}

fn align3d_distance(a: Point3, b: Point3) -> f64 {
    align3d_len(align3d_sub(a, b))
}

fn align3d_unit(v: Point3) -> Option<Point3> {
    let length = align3d_len(v);
    if !length.is_finite() || length <= 0.0 {
        return None;
    }
    Some(Point3 {
        x: v.x / length,
        y: v.y / length,
        z: v.z / length,
    })
}

fn align3d_component(v: Point3, index: usize) -> f64 {
    match index {
        0 => v.x,
        1 => v.y,
        _ => v.z,
    }
}
