#![allow(unused_imports, unused_macros)]
use super::*;

/// A monotonic transaction id for drawing commits.
///
/// Mirrors the layer counter style but lives in the app layer so a
/// command never depends on a host. The counter is process-global and only needs
/// to be unique within a session's history.
pub(crate) fn next_transaction_id() -> TransactionId {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(1);
    TransactionId(COUNTER.fetch_add(1, Ordering::Relaxed) as u128)
}
/// The stored class name for a semantic geometry, matching the importer's keys.
pub(crate) fn class_name(geometry: &SemanticGeometry) -> &'static str {
    match geometry {
        SemanticGeometry::Line { .. } => "AcDbLine",
        SemanticGeometry::Circle { .. } => "AcDbCircle",
        SemanticGeometry::Polyline { .. } => "AcDbPolyline",
        SemanticGeometry::Arc { .. } => "AcDbArc",
        SemanticGeometry::Ellipse { .. } => "AcDbEllipse",
        SemanticGeometry::Spline { .. } => "AcDbSpline",
        SemanticGeometry::Mesh(_) => "AcDbSubDMesh",
        SemanticGeometry::Insert { .. } => "AcDbBlockReference",
        SemanticGeometry::Text { .. } => "AcDbText",
        SemanticGeometry::AttributeDefinition(_) => "AcDbAttributeDefinition",
        SemanticGeometry::Shape { .. } => "AcDbShape",
        SemanticGeometry::Point(_) => "AcDbPoint",
        SemanticGeometry::Image { .. } => "AcDbRasterImage",
        SemanticGeometry::Mask { .. } => "AcDbWipeout",
        // A body's real source class is `AcDb3dSolid`/`AcDbSurface`/`AcDbRegion`
        // or `AcDbBody`, and the geometry variant cannot tell them apart; an
        // imported entity keeps its own `type_key`. This is the generic ACIS
        // body class, never a guessed subtype.
        SemanticGeometry::Body3d(_) => "AcDbBody",
        SemanticGeometry::Opaque { .. } => "AcDbUnknown",
        SemanticGeometry::Compound(_) => "AcDbCompound",
        // A hatch keeps its source type key so EXPLODE's `type_key` refusal and
        // the importer's `AcDbHatch` agree (ADR 0018 D/E).
        SemanticGeometry::Hatch(_) => "AcDbHatch",
        // A dimension keeps its source type key so EXPLODE's `type_key` refusal
        // and the importer's `AcDbDimension` agree (ADR 0017 A.8).
        SemanticGeometry::Dimension(_) => "AcDbDimension",
        // A multileader keeps its source type key so EXPLODE's explicit
        // `type_key` refusal and the importer's `AcDbMultiLeader` agree
        // (ADR 0019 decision G).
        SemanticGeometry::MultiLeader(_) => "AcDbMultiLeader",
        // A table keeps its source type key so EXPLODE's explicit `type_key`
        // refusal and the importer's `AcDbTable` agree.
        SemanticGeometry::Table(_) => "AcDbTable",
        SemanticGeometry::PointCloud { .. } => "AcDbPointCloud",
    }
}
/// A short, stable kind label for diagnostics (never a UI string).
pub(crate) fn geometry_kind(geometry: &SemanticGeometry) -> &'static str {
    class_name(geometry)
}
/// Whether a stored `Text` entity came from MTEXT (`AcDbMText`).
///
/// The string is the **raw** DXF content: only `AcDbMText` interprets `\P` (and
/// accepts line breaks) in the viewport, so the text-edit channels convert
/// newlines to `\P` only for that source class and refuse them for `AcDbText`
/// (ADR-0021 D4).
pub(crate) fn is_multiline_text_source(entity: &DbEntity) -> bool {
    entity.object.type_key == text_policy::MTEXT_TYPE_KEY
}
/// The text style `TEXT`/`MTEXT` creation resolves by name before falling back to
/// the documented `StyleId(0)` entry (ADR 0019 F.1).
pub(crate) const TEXT_STYLE_NAME: &str = "Standard";
/// Resolve the session's current DIMSTYLE row for a create command.
///
/// The name comes from [`SessionState::current_dim_style_name`] (`DIMSTYLE SET`
/// writes it; the default is `Standard`). An absent row is a named refusal —
/// creation never falls back to another style, so a `SET` to a deleted row
/// fails loudly instead of silently using `Standard`.
pub(crate) fn current_dim_style(
    drawing: &DrawingDatabase,
    session: &SessionState,
) -> CadResult<(String, cad_domain::DimensionStyleValues)> {
    let name = session.current_dim_style_name();
    let style = drawing.resolve_dim_style(name).ok_or_else(|| {
        CadError::InvalidInput(format!(
            "dimstyle.missing: the drawing has no dimension style named '{name}' to create with"
        ))
    })?;
    Ok((name.to_string(), style))
}
/// Resolve the `(style, font)` pair a **created** text entity stores.
///
/// The single style path for both text-creation commands: `Standard` by name,
/// else the documented `StyleId(0)` fallback, else no resolved row — in which
/// case the style id is `0` and the font key is `None` (the import path's own
/// convention). Nothing is invented: a drawing without the style stores what the
/// fallback actually is.
pub(crate) fn resolve_created_text_style(drawing: &DrawingDatabase) -> (StyleId, Option<String>) {
    resolve_created_text_style_named(drawing, TEXT_STYLE_NAME)
}
/// Resolve `(style, font)` for a **named** current text style.
///
/// Used by the table-write tests to pin that a renamed/created row resolves; an
/// unresolvable name keeps the documented `StyleId(0)` fallback, exactly like the
/// constant path.
pub(crate) fn resolve_created_text_style_named(
    drawing: &DrawingDatabase,
    name: &str,
) -> (StyleId, Option<String>) {
    let resolved = drawing
        .style_by_name(name)
        .or_else(|| drawing.style(StyleId(0)));
    (
        resolved.map(|style| style.id).unwrap_or(StyleId(0)),
        resolved.and_then(|style| style.resource_keys.first().cloned()),
    )
}
pub(crate) fn distance(a: Point3, b: Point3) -> f64 {
    let dx = a.x - b.x;
    let dy = a.y - b.y;
    let dz = a.z - b.z;
    (dx * dx + dy * dy + dz * dz).sqrt()
}
pub(crate) fn is_finite_point(p: Point3) -> bool {
    p.x.is_finite() && p.y.is_finite() && p.z.is_finite()
}
/// The default world tolerance used by the OFFSET construction.
pub(crate) fn offset_tolerance() -> f64 {
    let policy = TolerancePolicy::default();
    policy
        .computation_world
        .max(1e-12)
        .max(policy.topology_world)
}
/// The world tolerance shared by the CHAMFER/FILLET corner construction.
pub(crate) fn corner_tolerance() -> f64 {
    offset_tolerance()
}
/// The two endpoints of a straight LINE pick, or an explicit `Unsupported` when
/// the picked entity is any other geometry kind.
pub(crate) fn straight_line(
    geometry: &SemanticGeometry,
    command: &str,
) -> CadResult<(Point3, Point3)> {
    match geometry {
        SemanticGeometry::Line { start, end } => Ok((*start, *end)),
        other => Err(CadError::Unsupported(format!(
            "{command} needs straight LINE picks; {} is not supported",
            geometry_kind(other)
        ))),
    }
}
/// The resolved geometry of a two-line CHAMFER/FILLET edit: the new endpoints of
/// both picked lines plus the optional new entity.
///
/// `inserted` is `None` for the corner-only shapes (CHAMFER `A = B = 0`, FILLET
/// `R = 0`), which write **no** new entity — the ADR's decision C/B degenerate
/// case. Otherwise it is the joining LINE (CHAMFER) or the tangent ARC (FILLET).
pub(crate) struct TwoLineEdit {
    /// The new `(start, end)` of the first-picked line, in its original order.
    pub first: (Point3, Point3),
    /// The new `(start, end)` of the second-picked line, in its original order.
    pub second: (Point3, Point3),
    pub inserted: Option<SemanticGeometry>,
}
/// The corner of the two infinite lines, the pick-side direction on each line,
/// and the surviving endpoint of each segment.
pub(crate) struct CornerFrame {
    pub(crate) corner: Point3,
    /// Unit direction from `corner` toward the first pick side.
    pub(crate) dir1: (f64, f64),
    /// Unit direction from `corner` toward the second pick side.
    pub(crate) dir2: (f64, f64),
    /// The endpoint of the first segment on the pick side (the kept end).
    pub(crate) keep1: Point3,
    pub(crate) keep1_is_start: bool,
    /// Distance from `corner` to `keep1` along `dir1` (strictly positive).
    pub(crate) reach1: f64,
    pub(crate) keep2: Point3,
    pub(crate) keep2_is_start: bool,
    pub(crate) reach2: f64,
}
/// The two straight-line picks (endpoints + raw pick point) a CHAMFER/FILLET
/// plans from, in pick order.
pub(crate) struct TwoLineInput {
    /// The first-picked line's two endpoints.
    pub first: (Point3, Point3),
    /// The first raw pick point (selects the pick side on the first line).
    pub pick_first: Point3,
    /// The second-picked line's two endpoints.
    pub second: (Point3, Point3),
    /// The second raw pick point (selects the pick side on the second line).
    pub pick_second: Point3,
}
/// Resolve the corner and the pick side of two straight lines.
///
/// The **pick-side rule** (ADR 0016 decision B/C): each raw pick point is
/// projected onto its infinite line and its sign relative to the corner selects
/// the half that survives — exactly AutoCAD's "select the object closest to where
/// you want the result". A pick that projects onto the corner has no defined
/// side and is an explicit refusal. Parallel/collinear lines (no unique corner)
/// and non-coplanar (`+Z` subset) picks are refused too.
pub(crate) fn corner_frame(
    input: &TwoLineInput,
    tol: f64,
    command: &str,
) -> Result<CornerFrame, String> {
    let TwoLineInput {
        first: (a1, a2),
        pick_first: p1,
        second: (b1, b2),
        pick_second: p2,
    } = *input;
    if !is_finite_point(a1)
        || !is_finite_point(a2)
        || !is_finite_point(p1)
        || !is_finite_point(b1)
        || !is_finite_point(b2)
        || !is_finite_point(p2)
    {
        return Err(format!("{command} picks must be finite"));
    }
    // Flat `+Z` subset: two coplanar straight lines are a planar construction, so
    // a non-coplanar pair is refused rather than silently projected.
    let z_tol = 1e-9 * (1.0 + a1.z.abs() + a2.z.abs() + b1.z.abs() + b2.z.abs());
    if (a2.z - a1.z).abs() > z_tol || (b1.z - a1.z).abs() > z_tol || (b2.z - a1.z).abs() > z_tol {
        return Err(format!("{command} needs two coplanar (+Z) straight lines"));
    }
    let (u1x, u1y) = unit_xy(a1, a2, tol, command)?;
    let (u2x, u2y) = unit_xy(b1, b2, tol, command)?;
    let corner = match cad_geometry::infinite_line_intersection(a1, a2, b1, b2, tol) {
        cad_geometry::LineIntersection::Point(c) => c,
        cad_geometry::LineIntersection::Parallel | cad_geometry::LineIntersection::Collinear => {
            return Err(format!("{command} needs two non-parallel lines"));
        }
    };
    let s1 = (p1.x - corner.x) * u1x + (p1.y - corner.y) * u1y;
    if !s1.is_finite() || s1.abs() <= tol {
        return Err(format!("{command} pick must be away from the corner"));
    }
    let dir1 = if s1 > 0.0 { (u1x, u1y) } else { (-u1x, -u1y) };
    let s2 = (p2.x - corner.x) * u2x + (p2.y - corner.y) * u2y;
    if !s2.is_finite() || s2.abs() <= tol {
        return Err(format!("{command} pick must be away from the corner"));
    }
    let dir2 = if s2 > 0.0 { (u2x, u2y) } else { (-u2x, -u2y) };
    // The surviving endpoint is the one on the pick side of the corner.
    let along1_start = (a1.x - corner.x) * dir1.0 + (a1.y - corner.y) * dir1.1;
    let along1_end = (a2.x - corner.x) * dir1.0 + (a2.y - corner.y) * dir1.1;
    let keep1_is_start = along1_start >= along1_end;
    let (keep1, reach1) = if keep1_is_start {
        (a1, along1_start)
    } else {
        (a2, along1_end)
    };
    let along2_start = (b1.x - corner.x) * dir2.0 + (b1.y - corner.y) * dir2.1;
    let along2_end = (b2.x - corner.x) * dir2.0 + (b2.y - corner.y) * dir2.1;
    let keep2_is_start = along2_start >= along2_end;
    let (keep2, reach2) = if keep2_is_start {
        (b1, along2_start)
    } else {
        (b2, along2_end)
    };
    Ok(CornerFrame {
        corner,
        dir1,
        dir2,
        keep1,
        keep1_is_start,
        reach1,
        keep2,
        keep2_is_start,
        reach2,
    })
}
/// A unit XY direction from `from` to `to`, or a degeneracy refusal.
pub(crate) fn unit_xy(
    from: Point3,
    to: Point3,
    tol: f64,
    command: &str,
) -> Result<(f64, f64), String> {
    let dx = to.x - from.x;
    let dy = to.y - from.y;
    let len = dx.hypot(dy);
    if !len.is_finite() || len <= tol {
        return Err(format!("{command} needs two non-degenerate straight lines"));
    }
    Ok((dx / len, dy / len))
}
/// The point at `dist` from `corner` along the unit XY direction `dir`.
pub(crate) fn point_from(corner: Point3, dir: (f64, f64), dist: f64) -> Point3 {
    Point3 {
        x: corner.x + dir.0 * dist,
        y: corner.y + dir.1 * dist,
        z: corner.z,
    }
}
/// Rebuild a segment in its original order with the corner-side endpoint replaced
/// by `target` (the kept endpoint is on the pick side and never moves).
pub(crate) fn retarget(keep_is_start: bool, keep: Point3, target: Point3) -> (Point3, Point3) {
    if keep_is_start {
        (keep, target)
    } else {
        (target, keep)
    }
}
/// Plan a CHAMFER of two straight lines (ADR 0016 decision C).
///
/// `distance_a` applies to the **first-picked** line and `distance_b` to the
/// second (AutoCAD's `CHAMFER` order). `A = B = 0` trims/extends both lines to
/// their corner and inserts **no** new entity; otherwise both lines are trimmed
/// to the offset points `corner + distance·dir` and one joining LINE is inserted.
/// Explicit refusals (never a silent no-op): non-finite/negative distances; every
/// [`corner_frame`] refusal; and a distance too long for its line (which would
/// collapse or reverse the retained segment).
pub(crate) fn plan_chamfer(
    input: &TwoLineInput,
    distance_a: f64,
    distance_b: f64,
    tol: f64,
) -> Result<TwoLineEdit, String> {
    if !distance_a.is_finite() || distance_a < 0.0 || !distance_b.is_finite() || distance_b < 0.0 {
        return Err("CHAMFER distances must be finite and non-negative".into());
    }
    let frame = corner_frame(input, tol, "CHAMFER")?;
    if distance_a >= frame.reach1 - tol {
        return Err("CHAMFER distance A is too long for the first line".into());
    }
    if distance_b >= frame.reach2 - tol {
        return Err("CHAMFER distance B is too long for the second line".into());
    }
    let t1 = point_from(frame.corner, frame.dir1, distance_a);
    let t2 = point_from(frame.corner, frame.dir2, distance_b);
    let first = retarget(frame.keep1_is_start, frame.keep1, t1);
    let second = retarget(frame.keep2_is_start, frame.keep2, t2);
    let inserted = if distance_a == 0.0 && distance_b == 0.0 {
        None
    } else {
        if distance(t1, t2) <= tol {
            return Err("CHAMFER produces a degenerate joining segment".into());
        }
        Some(SemanticGeometry::Line { start: t1, end: t2 })
    };
    Ok(TwoLineEdit {
        first,
        second,
        inserted,
    })
}
