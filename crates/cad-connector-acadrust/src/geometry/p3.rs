#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn p3(v: acadrust::Vector3) -> Point3 {
    Point3 {
        x: v.x,
        y: v.y,
        z: v.z,
    }
}
/// The world-Z direction, for the common `(0, 0, 1)` extrusion.
#[cfg(test)]
pub(crate) fn world_z() -> Point3 {
    Point3 {
        x: 0.0,
        y: 0.0,
        z: 1.0,
    }
}
/// Convert a paper-space VIEWPORT entity into a database [`PaperViewport`].
///
/// Returns `None` only for the sheet viewport (`id == 1`), which frames the
/// paper sheet itself rather than a model-space window. An off viewport is a
/// real viewport row: it is imported with [`PaperViewport::off`] set so the
/// display/plot rule hides its model content while its frame stays visible.
///
/// The clip is the boundary the file carries. Without a clip-boundary handle it
/// is the viewport's own paper rectangle (`center ± (width/2, height/2)`); with
/// one, [`read_clip_boundary`] resolves the referenced entity and stores that
/// polygon verbatim — a rectangle as its canonical four corners (the bytes the
/// rectangle-only reader stored) or an `N`-point simple polygon. A boundary this
/// build cannot represent keeps the rectangle **and** makes the viewport
/// `Partial` with a named refusal code, so the representation layer refuses it
/// instead of drawing a rectangle the file does not have. `model_to_paper`
/// is the real paper→model map
/// `model = (paper - paper_center) * model_per_paper + anchor`,
/// where `anchor` is the model point shown at the viewport centre, so the
/// representation layer recovers the view centre from the stored transform
/// (audit B22) even when the clip rectangle differs from the viewport
/// rectangle.
///
/// The anchor comes from the DXF *view centre* (group 12/22, DCS), not the
/// 3D `view_target` (group 17/27/37, WCS): QCAD and other writers put the real
/// 2D centre in 12/22 and leave 17/27/37 at `(0, 0, 0)`, so anchoring on
/// `view_target` degenerates every such viewport to "model origin at the
/// viewport centre". Only the anchor's z stays on `view_target.z`. Files that
/// populate just group 17 are kept working by a compatibility fallback: when
/// the view centre is exactly `(0, 0)` and the target's x/y is not, the
/// target's x/y become the anchor.
///
/// Exact only for a top/plan view with a representable boundary: a tilted view
/// direction, a view twist, a perspective projection or a clip boundary this
/// build cannot store is reported `Partial` with the specific reason. The
/// representation layer then refuses it with a stable code instead of drawing
/// model space wrong.
pub(crate) fn paper_viewport(
    v: &acadrust::entities::Viewport,
    acad: &acadrust::CadDocument,
) -> Option<PaperViewport> {
    if v.id == 1 {
        return None;
    }
    let mut reasons: Vec<String> = Vec::new();
    // VPCLIP stores its boundary as a separate entity. The file's own polygon is
    // stored verbatim; a boundary that cannot be represented is a named refusal
    // (never a squared-off or chorded approximation, and never a silent Partial
    // that a caller cannot see).
    let boundary = match read_clip_boundary(v, acad) {
        ClipBoundary::ViewportRectangle => None,
        ClipBoundary::Area(points) => Some(points),
        ClipBoundary::Refused(refusal) => {
            reasons.push(refusal.reason());
            None
        }
    };
    if !is_world_z(p3(v.view_direction)) {
        reasons.push("viewport view direction is not perpendicular to the paper plane".into());
    }
    if v.twist_angle.abs() > 1e-12 {
        reasons.push("viewport has a view twist".into());
    }
    if v.status.perspective {
        reasons.push("perspective viewport is not supported".into());
    }
    let view_height = v.view_height;
    let model_per_paper = if view_height.is_finite() && view_height.abs() > 1e-12 {
        view_height / v.height
    } else {
        reasons.push("viewport view_height is missing, zero or non-finite".into());
        0.0
    };
    let paper_center = p3(v.center);
    let view_center = p3(v.view_center);
    let view_target = p3(v.view_target);
    // DXF group 12/22 carries the 2D view centre (DCS); group 17/27/37 the 3D
    // WCS target. QCAD leaves the target at the origin, so anchor on the view
    // centre and only fall back to the target for files that populate just 17.
    let anchor = if view_center.x == 0.0
        && view_center.y == 0.0
        && (view_target.x != 0.0 || view_target.y != 0.0)
    {
        Point3 {
            x: view_target.x,
            y: view_target.y,
            z: view_target.z,
        }
    } else {
        Point3 {
            x: view_center.x,
            y: view_center.y,
            z: view_target.z,
        }
    };
    let finite = [paper_center, view_center, view_target]
        .iter()
        .all(|p| p.x.is_finite() && p.y.is_finite() && p.z.is_finite())
        && v.width.is_finite()
        && v.height.is_finite();
    if !finite {
        reasons.push("viewport geometry is non-finite".into());
    }
    let half_w = v.width / 2.0;
    let half_h = v.height / 2.0;
    let clip = boundary.unwrap_or_else(|| {
        rectangle_corners(
            paper_center.x - half_w,
            paper_center.y - half_h,
            paper_center.x + half_w,
            paper_center.y + half_h,
        )
    });
    let mut matrix = Transform3::identity().matrix;
    matrix[0][0] = model_per_paper;
    matrix[1][1] = model_per_paper;
    matrix[0][3] = anchor.x - model_per_paper * paper_center.x;
    matrix[1][3] = anchor.y - model_per_paper * paper_center.y;
    matrix[2][3] = anchor.z;
    let completeness = if reasons.is_empty() {
        Completeness::Complete
    } else {
        Completeness::Partial(reasons)
    };
    Some(PaperViewport {
        clip,
        model_to_paper: Transform3 { matrix },
        completeness,
        // VPLAYER parsing is NOT IMPLEMENTED: an imported viewport starts with
        // no per-viewport layer overrides, so every layer keeps its global
        // state. A source with VPLAYER data stays `Partial` through
        // `completeness`; this build never invents overrides it did not read.
        layer_overrides: std::collections::BTreeMap::new(),
        // The frame link is filled by a post-entity pass once every source
        // handle has an imported entity id (the layout row is created before
        // the entity walk).
        frame: None,
        source_handle: None,
        // Both flags are real source status bits (DXF group 90): display
        // locked and hide-plot. They are stored as data; the plot rule and the
        // scale lock are applied by their consumers, not guessed here.
        locked: v.status.locked,
        hide_plot: v.status.hide_plot,
        // Display on/off comes from the explicit group-90 off bit (0x20000)
        // and the DXF group-68 status field (0 = off, -1 = on but not active,
        // positive = on/active stacking order). A viewport without a recorded
        // group-68 value falls back to the legacy on bit.
        off: viewport_is_off(v),
    })
}
/// Whether an imported viewport is switched off (`MVIEW OFF`).
///
/// The source carries the state in two places, and both are honoured:
///
/// * group 90 bit `0x20000` (`acadrust::ViewportStatusFlags::is_off`) is the
///   explicit "turns the viewport off" flag and wins over the legacy on bit;
/// * DXF group 68 (`acadrust::Viewport::dxf_status`) is `0` for off, `-1` for
///   on but not active (off-screen or over `$MAXACTVP`), and a positive value
///   for on/active with the viewport's stacking order.
///
/// A file without a recorded group-68 value (in-memory viewport, format without
/// the field) uses the legacy group-90 `0x8000` on bit (`is_on`). `-1` is
/// **not** off: the viewport is on and only inactive, so its stored state keeps
/// `off = false`.
pub(crate) fn viewport_is_off(v: &acadrust::entities::Viewport) -> bool {
    if v.status.is_off {
        return true;
    }
    match v.dxf_status {
        Some(0) => true,
        Some(_) => false,
        None => !v.status.is_on,
    }
}
/// Whether a viewport carries a shade-plot or render-mode value this build
/// cannot store (minor 67 stores no per-viewport shade plot).
///
/// The importer reports this by name instead of silently dropping it. The
/// default viewport fields (`shade_plot_mode == 0`, `render_mode ==
/// Wireframe2D`, null handles) are the pre-existing 2D wireframe state and
/// need no report. `hidden`/`rendered`/visual-style selections are not faked as
/// wireframe output.
pub(crate) fn viewport_shade_plot_unsupported(v: &acadrust::entities::Viewport) -> bool {
    v.shade_plot_mode != 0
        || v.render_mode != acadrust::entities::ViewportRenderMode::Wireframe2D
        || !v.shade_plot_handle.is_null()
        || !v.visual_style_handle.is_null()
}
/// True when an extrusion/direction is parallel to the world Z axis.
///
/// A zero vector is treated as world Z: acadrust defaults an absent normal to
/// `UNIT_Z`, and a degenerate normal has no other meaningful plane.
pub(crate) fn is_world_z(normal: Point3) -> bool {
    let n = cad_geometry::normalize(normal);
    n.x.abs() <= 1e-9 && n.y.abs() <= 1e-9
}
/// True when the extrusion is the world Z axis pointing *down*.
///
/// The OCS that `(0, 0, -1)` defines is the x-mirror of world XY: the
/// arbitrary-axis frame is `ax = -X`, `ay = +Y`, `az = -Z`, so an OCS point
/// `(x, y)` at elevation `e` lands at `(-x, y, -e)`. The identity fast path is
/// therefore only valid for `+Z`.
pub(crate) fn is_negative_world_z(normal: Point3) -> bool {
    is_world_z(normal) && cad_geometry::normalize(normal).z < 0.0
}
/// Map a 2D OCS (object coordinate system) point to WCS.
///
/// A 2D polyline's vertices live in the plane defined by its extrusion
/// (`normal`); `elevation` offsets the plane along that normal. The AutoCAD
/// arbitrary-axis algorithm supplies the in-plane axes. The previous importer
/// ignored the extrusion and used `(x, y, elevation)` for every polyline,
/// treating a tilted OCS entity as if it were flat on the WCS XY plane.
pub(crate) fn ocs_to_wcs(normal: Point3, elevation: f64, x: f64, y: f64) -> Point3 {
    let (ax, ay, az) = arbitrary_axis(normal);
    cad_geometry::add(
        cad_geometry::scale(az, elevation),
        cad_geometry::add(cad_geometry::scale(ax, x), cad_geometry::scale(ay, y)),
    )
}
/// Normalise a 2D polyline's OCS vertices to WCS.
pub(crate) fn polyline_ocs_points(
    normal: Point3,
    elevation: f64,
    vertices: impl IntoIterator<Item = (f64, f64)>,
) -> Vec<Point3> {
    if is_world_z(normal) && !is_negative_world_z(normal) {
        // Fast/identity path: the common drawing keeps `z = elevation` exactly.
        return vertices
            .into_iter()
            .map(|(x, y)| Point3 { x, y, z: elevation })
            .collect();
    }
    vertices
        .into_iter()
        .map(|(x, y)| ocs_to_wcs(normal, elevation, x, y))
        .collect()
}
/// Bulges matching the vertices returned by [`polyline_ocs_points`].
///
/// A `-Z` extrusion mirrors the OCS plane, and a mirror reverses the direction
/// of every arc: with the vertices already mirrored, each bulge's sign must
/// flip as well, or the arc bows to the side the unmirrored file used.
pub(crate) fn polyline_ocs_bulges(normal: Point3, bulges: &[f64]) -> Vec<f64> {
    if is_negative_world_z(normal) {
        bulges.iter().map(|b| -b).collect()
    } else {
        bulges.to_vec()
    }
}
/// Map a TEXT-family insertion point and rotation from its OCS to world XY.
///
/// A single-line TEXT stores its alignment point in OCS (DXF group 10) and its
/// rotation in the OCS plane; `+Z` is already world XY. A `-Z` extrusion
/// mirrors that plane, so the world point mirrors `x`/`z` and the baseline
/// angle becomes `PI - rotation` (the mirror of a direction).
///
/// The planar text domain stores no extrusion normal, so a tilted (non-Z)
/// extrusion is left untouched here: representing it would need a domain
/// change, not an import-only mapping.
pub(crate) fn text_ocs_placement(normal: Point3, position: Point3, rotation: f64) -> (Point3, f64) {
    if is_negative_world_z(normal) {
        (
            ocs_to_wcs(normal, position.z, position.x, position.y),
            std::f64::consts::PI - rotation,
        )
    } else {
        (position, rotation)
    }
}
/// The **uniform** width of a 2D polyline, from its constant width and its
/// per-vertex taper flags.
///
/// `0.0` is the hairline default. A finite non-negative constant width (DXF
/// group 43 for LWPOLYLINE, or the 2D POLYLINE header default) is stored as the
/// domain's single uniform `width`; the per-vertex start/end widths (DXF groups
/// 40/41) describe a **taper**, which this model does not represent. Such a file
/// keeps the uniform value (`0` when there is none) and reports the second return
/// value as a partial diagnostic: no taper is invented, and no average is
/// silently substituted.
pub(crate) fn polyline_uniform_width(
    constant_width: f64,
    has_taper: bool,
) -> (f64, Option<&'static str>) {
    if !constant_width.is_finite() || constant_width < 0.0 {
        return (
            0.0,
            Some("polyline constant width is negative or non-finite; stored as 0 (hairline)"),
        );
    }
    let reason = has_taper.then_some(
        "per-vertex start/end width (DXF 40/41) taper is not modeled; the constant width is kept",
    );
    (constant_width, reason)
}
/// Completeness of a 2D polyline whose vertices were mapped to WCS.
///
/// A tilted extrusion is exact for straight segments (the vertices carry the
/// plane). A bulge arc is exact too once the polyline has at least three
/// points to fix its plane; a two-point tilted bulge has no unique plane and is
/// reported Partial rather than silently drawn flat.
pub(crate) fn polyline_completeness(
    normal: Point3,
    point_count: usize,
    bulges: &[f64],
) -> Completeness {
    let has_bulge = bulges.iter().any(|b| b.abs() > 1e-12);
    if !is_world_z(normal) && has_bulge && point_count < 3 {
        Completeness::Partial(vec![
            "tilted extrusion with a two-vertex bulge: the arc plane is ambiguous".into(),
        ])
    } else {
        Completeness::Complete
    }
}
/// Convert an ELLIPSE, preserving its extrusion normal.
///
/// An ELLIPSE stores its centre and major axis in world coordinates, but the
/// minor axis direction is defined by the extrusion normal
/// (`minor = cross(normal, major)`). Carrying the normal lets an ellipse on an
/// arbitrary OCS plane stay in that plane instead of being folded onto world XY
/// (audit B23/B31).
pub(crate) fn ellipse_semantics(
    e: &acadrust::entities::Ellipse,
) -> (SemanticGeometry, Completeness) {
    let normal = p3(e.normal);
    // Preserve a `-Z` extrusion: it is the x-mirror of `+Z`, and coercing it
    // to `+Z` would flip the minor axis (and the parameter sweep) instead.
    // Only a degenerate (absent) normal defaults to world Z.
    let normal = if cad_geometry::length(normal) < 1e-24 {
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        }
    } else {
        cad_geometry::normalize(normal)
    };
    let geometry = SemanticGeometry::Ellipse {
        center: p3(e.center),
        normal,
        major_axis: p3(e.major_axis),
        ratio: e.minor_axis_ratio,
        start: e.start_parameter,
        sweep: normalize_sweep(e.end_parameter - e.start_parameter),
    };
    let complete = is_finite_point(e.center)
        && is_finite_point(e.major_axis)
        && cad_geometry::length(p3(e.major_axis)) >= 1e-12
        && e.minor_axis_ratio.is_finite();
    let completeness = if complete {
        Completeness::Complete
    } else {
        Completeness::Partial(vec!["ellipse has a zero or non-finite axis/ratio".into()])
    };
    (geometry, completeness)
}
pub(crate) fn is_finite_point(v: acadrust::types::Vector3) -> bool {
    v.x.is_finite() && v.y.is_finite() && v.z.is_finite()
}
/// Convert a SPLINE, preserving the source's own degree, knots and weights.
///
/// A rational spline is no longer downgraded: the geometry engine evaluates the
/// source knot vector and weights exactly (audit B23). The status is `Partial`
/// only when the source record cannot be represented faithfully — missing
/// control points (a fit-point-only spline), or a knot/weight vector that does
/// not match the control polygon length.
pub(crate) fn spline_semantics(s: &acadrust::entities::Spline) -> (SemanticGeometry, Completeness) {
    let degree = s.degree.max(1) as u32;
    let control_points: Vec<Point3> = s.control_points.iter().map(|p| p3(*p)).collect();
    let geometry = SemanticGeometry::Spline {
        degree,
        knots: s.knots.clone(),
        control_points: control_points.clone(),
        weights: s.weights.clone(),
        // DXF group 70 bit 1: the curve is closed. The control polygon is stored
        // exactly as read — a closed spline is not "closed" by appending a
        // duplicate first/last control point.
        closed: s.flags.closed,
    };
    let n = control_points.len();
    let mut reasons: Vec<String> = Vec::new();
    if n == 0 && !s.fit_points.is_empty() {
        reasons.push("fit-point spline is not interpolated to a NURBS control polygon".into());
    }
    if n > 0 {
        let expected = n + degree as usize + 1;
        if s.knots.len() != expected {
            reasons.push(format!(
                "knot vector has {} entries, expected {expected}",
                s.knots.len()
            ));
        }
        if !s.weights.is_empty() && s.weights.len() != n {
            reasons.push(format!(
                "weight vector has {} entries, expected {n}",
                s.weights.len()
            ));
        }
    }
    let completeness = if reasons.is_empty() {
        Completeness::Complete
    } else {
        Completeness::Partial(reasons)
    };
    (geometry, completeness)
}
pub(crate) fn normalize_sweep(sweep: f64) -> f64 {
    let tau = std::f64::consts::TAU;
    let mut s = sweep % tau;
    if s <= 0.0 {
        s += tau;
    }
    s
}
pub(crate) fn quad_mesh(corners: [Point3; 4]) -> Mesh {
    let mut vertices = corners.to_vec();
    // A SOLID/TRACE/FACE with repeated corners is a triangle.
    let degenerate = corners[2] == corners[3];
    let triangles = if degenerate {
        vec![[0, 1, 2]]
    } else {
        vec![[0, 1, 2], [0, 2, 3]]
    };
    let normals = cad_geometry::compute_vertex_normals(&Mesh {
        vertices: vertices.clone(),
        triangles: triangles.clone(),
        normals: Vec::new(),
        face_sources: Vec::new(),
        colors: Vec::new(),
        uvs: Vec::new(),
        texture: None,
        pbr: None,
    });
    Mesh {
        vertices: std::mem::take(&mut vertices),
        triangles,
        normals,
        face_sources: Vec::new(),
        colors: Vec::new(),
        uvs: Vec::new(),
        texture: None,
        pbr: None,
    }
}
