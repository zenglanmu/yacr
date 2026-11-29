#![allow(unused_imports, unused_macros)]
use super::*;

/// Build the ellipse a **programmatic** `ELLIPSE` payload authors: an **ellipse
/// arc** (`start`/`sweep` shorter than one turn) and an ellipse whose plane is
/// **rotated about its major axis**.
///
/// Both are already in the model, which is why this command can author them without
/// a new field: `SemanticGeometry::Ellipse { center, normal, major_axis, ratio,
/// start, sweep }` is the DXF ELLIPSE definition, and DXF expresses a rotation `R`
/// about the major axis exactly as a tilted `normal` (rotated by `R` about
/// `major_axis`) plus the projected `ratio' = ratio · cos R`. **Verified against
/// the domain representation** (pinned by
/// `tests/drawing/ellipse.rs::ellipse_rotation_about_the_major_axis_is_the_projection_rule`):
/// for the frame above, the orthographic projection of the tilted ellipse onto the
/// `+Z` plane is the ellipse with `+Z` normal, the same `major_axis` and
/// `ratio · cos R` — so the rotated 3D ellipse and its documented 2D projection are
/// one representable family, not an approximation. `R = 90°` collapses the minor
/// axis (`ratio · cos R = 0`) and is refused, exactly as AutoCAD's rotation prompt
/// degenerates to a segment there.
///
/// `start`/`sweep` are the stored parameter angles in radians: `0`/`2π` is the full
/// ellipse (the click path's only construction), any `|sweep| < 2π` is an ellipse
/// arc, and a **negative** sweep is the clockwise arc (AutoCAD's direction choice).
///
/// Explicit refusals that create nothing (`ellipse.<reason>`):
///
/// * `ellipse.invalid_frame` — a non-finite centre/normal/major axis, or a
///   zero-length `normal` (the plane would be undefined);
/// * `ellipse.axis` — a collapsed `major_axis`;
/// * `ellipse.ratio` — a non-finite or non-positive `ratio`, or one **greater than
///   one**: the create path keeps the DXF-legal invariant that the stored major axis
///   is the longer semi-axis (what [`crate::draw_tool::ellipse_parameters`] always
///   produces); swapping the axes is the caller's step, never a silent rewrite here;
/// * `ellipse.frame` — a `normal` parallel to `major_axis` (ambiguous plane);
/// * `ellipse.sweep` — a non-finite, zero, or larger-than-one-turn sweep (an ellipse
///   arc covers at most one full turn; `|sweep| == 2π` is the full ellipse).
pub(crate) fn authored_ellipse_geometry(
    center: Point3,
    normal: Point3,
    major_axis: Point3,
    ratio: f64,
    start: f64,
    sweep: f64,
) -> CadResult<SemanticGeometry> {
    if !is_finite_point(center) || !is_finite_point(normal) || !is_finite_point(major_axis) {
        return Err(draw_refusal(
            "ellipse",
            "invalid_frame",
            "the centre, normal and major axis must be finite",
        ));
    }
    let normal_length = cad_geometry::length(normal);
    if !normal_length.is_finite() || normal_length <= MIN_AUTHORED_VERTEX_SEPARATION {
        return Err(draw_refusal(
            "ellipse",
            "invalid_frame",
            "the ellipse normal must have a non-zero, finite length",
        ));
    }
    let major_length = cad_geometry::length(major_axis);
    if !major_length.is_finite() || major_length <= MIN_AUTHORED_VERTEX_SEPARATION {
        return Err(draw_refusal(
            "ellipse",
            "axis",
            "the ellipse major axis must have a non-zero, finite length",
        ));
    }
    if !ratio.is_finite() || ratio <= 0.0 || ratio > 1.0 {
        return Err(draw_refusal(
            "ellipse",
            "ratio",
            format!(
                "the ellipse ratio must be finite and in (0, 1] (the stored major axis is the \
                 longer semi-axis), got {ratio}"
            ),
        ));
    }
    // The plane is undefined when the extrusion is parallel to the major axis.
    let cross = cad_geometry::cross(normal, major_axis);
    if !cross.x.is_finite() || !cross.y.is_finite() || !cross.z.is_finite() {
        return Err(draw_refusal(
            "ellipse",
            "invalid_frame",
            "the ellipse frame cross product must be finite",
        ));
    }
    if cad_geometry::length(cross) <= 1e-9 * normal_length * major_length {
        return Err(draw_refusal(
            "ellipse",
            "frame",
            "the ellipse normal must not be parallel to its major axis",
        ));
    }
    if !start.is_finite() || !sweep.is_finite() {
        return Err(draw_refusal(
            "ellipse",
            "sweep",
            "the ellipse start angle and sweep must be finite",
        ));
    }
    let tau = std::f64::consts::TAU;
    if sweep.abs() <= MIN_AUTHORED_BULGE {
        return Err(draw_refusal(
            "ellipse",
            "sweep",
            "the ellipse sweep must be non-zero; a zero sweep is a point, not an arc",
        ));
    }
    if sweep.abs() > tau + 1e-9 {
        return Err(draw_refusal(
            "ellipse",
            "sweep",
            format!("an ellipse arc covers at most one full turn (|sweep| <= 2π), got |{sweep}|"),
        ));
    }
    Ok(SemanticGeometry::Ellipse {
        center,
        normal,
        major_axis,
        ratio,
        start,
        sweep,
    })
}
/// Build the spline a **programmatic** `SPLINE` payload authors: the **CV (control
/// vertex) method** with an explicit **degree 2 or 3**.
///
/// The click path interpolates fit points into a degree-3 clamped spline
/// ([`crate::draw_tool::spline_control_points`]); the CV method stores the control
/// points the user picked **verbatim**, which is exactly what
/// `SemanticGeometry::Spline { degree, knots, control_points, weights }` is. The
/// knot vector and the weights are therefore taken as given: an empty `knots` (the
/// sanctioned clamped-uniform shorthand) and an empty `weights` (all ones) are
/// accepted, and the structural relations (`knots.len() == n + degree + 1`,
/// `weights.len() == n`, non-decreasing knots, positive finite weights) are enforced
/// by the database's one write validator
/// ([`cad_db::validate_geometry`]) — the same rule for every writer, surfaced
/// unchanged as this command's error. Nothing is written on any of them.
///
/// Degree policy: **2 or 3 only**
/// (`spline.degree`). Both are what AutoCAD 2026's `Degree` prompt offers for a CV
/// spline; degree 1 is a polyline's job (`PLINE`), and a higher degree has no
/// prompt in the modeled domain. At least `degree + 1` control points are required
/// (`spline.control_points`) and every one must be finite (`spline.invalid_point`) —
/// stated here rather than left to the database so the refusal names the selector.
///
/// Deliberate gaps, refused by absence: the **interactive `Close` prompt** is not
/// modeled — the model carries the closed flag (DXF group 70 bit 1) and the
/// programmatic `Geometry` payload can set it, but the click-capture SPLINE flow
/// has no closable prompt in this build, so a closed CV spline cannot be requested
/// interactively; likewise **`Tangency`**, the **`Knots`** parameterization prompt
/// (the fit path is chord, documented) and **`Object`** (convert an object to a
/// spline) have no payload field or session channel.
pub(crate) fn authored_spline_geometry(
    degree: u32,
    knots: Vec<f64>,
    control_points: Vec<Point3>,
    weights: Vec<f64>,
    closed: bool,
) -> CadResult<SemanticGeometry> {
    if degree != 2 && degree != 3 {
        return Err(draw_refusal(
            "spline",
            "degree",
            format!("a CV spline is degree 2 or 3, got {degree}"),
        ));
    }
    if control_points.len() < degree as usize + 1 {
        return Err(draw_refusal(
            "spline",
            "control_points",
            format!(
                "a degree-{degree} spline needs at least {} control points, got {}",
                degree as usize + 1,
                control_points.len()
            ),
        ));
    }
    if !control_points.iter().all(|point| is_finite_point(*point)) {
        return Err(draw_refusal(
            "spline",
            "invalid_point",
            "every spline control point must be finite",
        ));
    }
    Ok(SemanticGeometry::Spline {
        degree,
        knots,
        control_points,
        weights,
        // Carried through: the programmatic payload may author a closed CV
        // spline, and the stored control polygon is used verbatim.
        closed,
    })
}
/// The smallest XY distance (world units) between two consecutive WIPEOUT
/// boundary vertices.
///
/// A zero-length edge has no direction and makes the implicit ring degenerate;
/// like the other world epsilons this is a tiny relative-free constant, so an
/// exactly-duplicate click pair is refused while any real edge is accepted.
pub(crate) const MIN_WIPEOUT_VERTEX_SEPARATION: f64 = 1e-12;
/// The smallest enclosed area (world units²) for a WIPEOUT boundary to be a real
/// region rather than a collapsed (collinear) run of points.
///
/// The comparison is on the **shoelace sum** (twice the signed area), computed in
/// a frame translated to the first vertex so it is translation-invariant at large
/// world coordinates.
pub(crate) const MIN_WIPEOUT_AREA: f64 = 1e-12;
/// Build the closed polygon **mask** of a WIPEOUT from its boundary vertices.
///
/// The ring is implicit: the returned `boundary` keeps exactly the vertices given
/// (the first vertex is stored once, never repeated at the end). The stored mask
/// is always `inverted: false` — masking the inside — because the create path has
/// no inverted/frame model (see
/// [`crate::command_id::draw_variants::WipeoutCommand`]).
///
/// Explicit refusals that create nothing (stable machine prefixes, never a
/// silent fix-up or projection): `wipeout.too_few_points`, `wipeout.invalid_point`,
/// `wipeout.not_planar` (the flat `+Z` work-plane subset), `wipeout.duplicate_vertex`
/// (a zero-length edge, the closing pair included) and `wipeout.zero_area` (a
/// collapsed ring). Self-intersection is deliberately **not** checked: a
/// self-crossing ring is stored as given and filled with the renderer's even-odd
/// rule, except that a ring whose net shoelace area is zero (for example a
/// symmetric bow-tie) is refused as `wipeout.zero_area` — the area test is the
/// only degeneracy test this v1 runs.
pub(crate) fn wipeout_geometry(points: Vec<Point3>) -> CadResult<SemanticGeometry> {
    let count = points.len();
    if count < 3 {
        return Err(CadError::InvalidInput(format!(
            "wipeout.too_few_points: WIPEOUT needs at least three boundary vertices, got {count}"
        )));
    }
    if !points.iter().all(|point| is_finite_point(*point)) {
        return Err(CadError::InvalidInput(
            "wipeout.invalid_point: every WIPEOUT boundary vertex must be finite".into(),
        ));
    }
    let first = points[0];
    let z_tolerance = 1e-9 * (1.0 + points.iter().map(|point| point.z.abs()).sum::<f64>());
    if points
        .iter()
        .any(|point| (point.z - first.z).abs() > z_tolerance)
    {
        return Err(CadError::InvalidInput(
            "wipeout.not_planar: WIPEOUT boundary vertices must lie in one +Z plane".into(),
        ));
    }
    for index in 0..count {
        let next = (index + 1) % count;
        let (a, b) = (points[index], points[next]);
        let separation = (a.x - b.x).hypot(a.y - b.y).hypot(a.z - b.z);
        if separation <= MIN_WIPEOUT_VERTEX_SEPARATION {
            return Err(CadError::InvalidInput(format!(
                "wipeout.duplicate_vertex: boundary vertices {index} and {next} coincide"
            )));
        }
    }
    // Twice the signed area, relative to the first vertex (translation-invariant).
    let mut twice_area = 0.0;
    for index in 1..(count - 1) {
        let a = (points[index].x - first.x, points[index].y - first.y);
        let b = (points[index + 1].x - first.x, points[index + 1].y - first.y);
        twice_area += a.0 * b.1 - a.1 * b.0;
    }
    if !twice_area.is_finite() || twice_area.abs() <= MIN_WIPEOUT_AREA {
        return Err(CadError::InvalidInput(
            "wipeout.zero_area: the WIPEOUT boundary encloses no area".into(),
        ));
    }
    Ok(SemanticGeometry::Mask {
        boundary: points,
        inverted: false,
    })
}
