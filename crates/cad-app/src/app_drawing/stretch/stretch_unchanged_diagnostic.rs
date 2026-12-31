#![allow(unused_imports, unused_macros)]
use super::*;

/// The explicit "unchanged" diagnostic for an in-window entity that is not
/// stretched, never a silent drop. `reason` is the stable suffix of
/// `drawing.stretch.<reason>`; see the match arms below for the full set.
pub(crate) fn stretch_unchanged_diagnostic(entity: EntityId, reason: &str) -> Diagnostic {
    let move_only = format!(
        "STRETCH: entity {} crosses the window but cannot be stretched (move-only kind); \
         left unchanged",
        entity.0
    );
    let message = match reason {
        "no_vertex" => format!(
            "STRETCH: entity {} crosses the window but has no vertex inside; left unchanged",
            entity.0
        ),
        "spline_inconsistent" => format!(
            "STRETCH: entity {} crosses the window but its stored spline definition is \
             inconsistent (knot or weight count does not match its control points), so it cannot \
             be edited faithfully; left unchanged",
            entity.0
        ),
        "arc_no_direction" => format!(
            "STRETCH: entity {} crosses the window but an in-window arc endpoint has no in-plane \
             direction from the arc centre (it lies on the centre or on the normal through it), so \
             no endpoint angle exists; left unchanged",
            entity.0
        ),
        "arc_degenerate_sweep" => format!(
            "STRETCH: entity {} crosses the window but moving its in-window endpoint(s) on the same \
             circle in the stored direction would give a sweep of 0 or a full turn, which is not a \
             storable arc; left unchanged",
            entity.0
        ),
        "arc_unchanged" => format!(
            "STRETCH: entity {} crosses the window but its in-window endpoint(s) keep their stored \
             angles on the arc's circle (the displacement has no tangential in-plane component); \
             left unchanged",
            entity.0
        ),
        // Our declared INSERT rule: a block reference only moves rigidly, and only
        // when its insertion point is in the window. The message names the
        // precondition so a partially enclosed reference is never silently dropped.
        "insert_outside" => format!(
            "STRETCH: block reference {} crosses the window but its insertion point (the \
             transformed block-space origin) is outside it, and STRETCH moves a block reference \
             only rigidly by its insertion point (block members are not stretched individually); \
             left unchanged",
            entity.0
        ),
        // Documented AutoCAD circle rule: a circle cannot be stretched, and it
        // only moves as a whole when its centre is in the crossing window.
        "circle_center_outside" => format!(
            "STRETCH: circle {} crosses the window but its centre is outside it; a circle cannot \
             be stretched and only moves (as a whole) when its centre is enclosed, so it is left \
             unchanged",
            entity.0
        ),
        // Our declared TEXT/MTEXT rule (Autodesk documents it for MTEXT): the run
        // moves only by its insertion point.
        "text_outside" => format!(
            "STRETCH: text {} crosses the window but its insertion point is outside it; TEXT and \
             MTEXT move only when their insertion point is enclosed, so it is left unchanged",
            entity.0
        ),
        // Move-only kinds: a partial enclosure never edits them, so they cannot
        // drift or be silently half-moved.
        "ellipse" => format!(
            "STRETCH: ellipse {} crosses the window but an ellipse cannot be stretched (one \
             in-window point does not determine new axes or a ratio); it moves only when fully \
             enclosed, so it is left unchanged",
            entity.0
        ),
        // HATCH partial stretch: a boundary loop with no in-window vertex (the
        // window only crossed the fill/pattern display), a full-circle loop whose
        // centre is outside the window, a boundary type that cannot be stretched
        // faithfully, an invalid rebuilt loop set, or an associative hatch whose
        // source did not change in this command. Each is a named reason, never a
        // silent no-op or a half-applied boundary.
        "hatch_no_vertex" => format!(
            "STRETCH: hatch {} crosses the window but no boundary vertex inside it moved (there is \
             no in-window boundary vertex, or the displacement has no in-plane component on the \
             hatch plane; the window may only intersect the fill or pattern display); left \
             unchanged",
            entity.0
        ),
        "hatch_circle_center_outside" => format!(
            "STRETCH: hatch {} crosses the window but the centre of its full-circle boundary loop \
             is outside it; a full-circle boundary cannot be stretched and moves only when its \
             centre is enclosed, so it is left unchanged",
            entity.0
        ),
        "hatch_unsupported" => format!(
            "STRETCH: hatch {} crosses the window but its boundary carries analytic source edges \
             other than LINE (circular/elliptic arc or spline); such a boundary cannot be \
             stretched faithfully by moving its stored vertices without stale source edges, so \
             it is left unchanged",
            entity.0
        ),
        "hatch_rebuild_failed" => format!(
            "STRETCH: hatch {} crosses the window but moving its in-window boundary vertex/vertices \
             does not rebuild a valid hatch (self-intersecting or degenerate loop, or a fill that \
             cannot be generated); left unchanged",
            entity.0
        ),
        "hatch_associated" => format!(
            "STRETCH: hatch {} crosses the window but it is associative and none of its source \
             boundary entities changed in this STRETCH; an associative hatch follows its source \
             entities and is not moved independently, so it is left unchanged",
            entity.0
        ),
        "image" => format!(
            "STRETCH: image {} crosses the window but a raster image is move-only (no per-vertex \
             model); a partial enclosure never moves it, so it is left unchanged",
            entity.0
        ),
        "mask" => format!(
            "STRETCH: mask {} crosses the window but a mask is move-only (no per-vertex model); a \
             partial enclosure never moves it, so it is left unchanged",
            entity.0
        ),
        "table" => format!(
            "STRETCH: table {} crosses the window but a TABLE is move-only (its grid and cells \
             have no per-vertex stretch rule); a partial enclosure never moves it, so it is left \
             unchanged",
            entity.0
        ),
        "dimension_unchanged" => format!(
            "STRETCH: dimension {} crosses the window but no definition point is inside it (or \
             the stretched definition cannot be synthesized); left unchanged",
            entity.0
        ),
        _ => move_only,
    };
    Diagnostic {
        object: Some(ObjectId(entity.0)),
        code: format!("drawing.stretch.{reason}"),
        message,
    }
}
/// Validate a crossing polygon/lasso and wrap it as a window.
///
/// The vertex list is the free-form boundary, so a repeated closing vertex (a
/// capture that stores its first point again) is harmless for even-odd
/// containment and is kept as a zero-length edge. At least three vertices and a
/// non-zero XY area are required: a degenerate polygon encloses nothing and is
/// refused instead of silently selecting nothing (a refusal changes no state).
pub(crate) fn polygon_window(vertices: Vec<(f64, f64)>) -> CadResult<StretchWindow> {
    if vertices.len() < 3 {
        return Err(CadError::InvalidInput(
            "STRETCH crossing polygon needs at least three vertices".into(),
        ));
    }
    let count = vertices.len();
    let mut area = 0.0;
    let mut previous = count - 1;
    for index in 0..count {
        let (x0, y0) = vertices[previous];
        let (x1, y1) = vertices[index];
        area += x0 * y1 - x1 * y0;
        previous = index;
    }
    let tol = stretch_tolerance();
    if !area.is_finite() || area.abs() <= tol * tol {
        return Err(CadError::InvalidInput(
            "STRETCH crossing polygon must be non-degenerate (zero area)".into(),
        ));
    }
    Ok(StretchWindow::Polygon(vertices))
}
/// Relabel the shared tree-preflight refusal with the STRETCH command context.
pub(crate) fn stretch_tree_refusal(error: CadError) -> CadError {
    match error {
        CadError::Unsupported(_) => CadError::Unsupported(
            "STRETCH cannot enumerate the visible entity tree (opaque geometry, cyclic or \
             depth-limited INSERTs, or missing block members)"
                .into(),
        ),
        other => other,
    }
}
/// The world tolerance shared by the STRETCH degeneracy checks (window area and
/// displacement magnitude).
pub(crate) fn stretch_tolerance() -> f64 {
    let policy = TolerancePolicy::default();
    policy
        .computation_world
        .max(1e-12)
        .max(policy.topology_world)
}
