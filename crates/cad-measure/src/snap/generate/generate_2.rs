#![allow(unused_imports, unused_macros)]
use super::*;

type MeshEdgeKey = ([u64; 3], [u64; 3]);
type MeshEdgeValue = (Point3, Point3, Vec<Option<String>>);

pub(crate) fn generate(
    geometry: &SemanticGeometry,
    probe: Option<Point3>,
    out: &mut Vec<Raw>,
    prefix: &str,
) {
    use SemanticGeometry as G;
    match geometry {
        G::Line { start, end } => line_candidates(*start, *end, probe, out, prefix),
        G::Polyline {
            points,
            bulges,
            closed,
            ..
        } => polyline_candidates(points, bulges, *closed, probe, out, prefix),
        G::Circle {
            center,
            normal,
            radius,
        } => circle_candidates(*center, *normal, *radius, probe, out, prefix),
        G::Arc {
            center,
            normal,
            radius,
            start,
            sweep,
        } => arc_candidates(
            *center, *normal, *radius, *start, *sweep, probe, out, prefix,
        ),
        G::Ellipse {
            center,
            major_axis,
            ratio,
            start,
            sweep,
            // The minor axis convention is `cross(world_z, major)`; any other
            // ellipse metadata is ignored here.
            ..
        } => ellipse_candidates(
            *center,
            *major_axis,
            *ratio,
            *start,
            *sweep,
            probe,
            out,
            prefix,
        ),
        G::Spline {
            degree,
            knots,
            control_points,
            weights,
         .. } => spline_candidates(control_points, knots, weights, *degree, probe, out, prefix),
        G::Point(p) => push_point(out, SnapKind::Endpoint, *p, format!("{prefix}point")),
        G::Compound(children) => {
            for (i, child) in children.iter().enumerate() {
                generate(child, probe, out, &format!("{prefix}child:{i}:"));
            }
        }
        // A dimension's display children (including its dimension line and
        // extension lines) are real snap vertices, exactly like a compound
        // (ADR 0017 A.8): merging them into the empty arm would silently delete
        // them.
        G::Dimension(dimension) => {
            for (i, child) in dimension.display().iter().enumerate() {
                generate(child, probe, out, &format!("{prefix}child:{i}:"));
            }
        }
        // A hatch's boundary polylines (and pattern lines) are real snap
        // vertices, exactly like a compound (ADR 0018 E); this is what keeps
        // boundary vertices snappable after the migration.
        G::Hatch(hatch) => {
            for (i, child) in hatch.display().iter().enumerate() {
                generate(child, probe, out, &format!("{prefix}child:{i}:"));
            }
        }
        // A multileader's display children (leader vertices, dogleg endpoints)
        // are real snap vertices, exactly like the compound it used to be
        // (ADR 0019 decision G).
        G::MultiLeader(multileader) => {
            for (i, child) in multileader.display().iter().enumerate() {
                generate(child, probe, out, &format!("{prefix}child:{i}:"));
            }
        }
        // A table's display children (grid corners and cell text anchors) are
        // real snap vertices, exactly like the compound it used to be.
        G::Table(table) => {
            for (i, child) in table.display().iter().enumerate() {
                generate(child, probe, out, &format!("{prefix}child:{i}:"));
            }
        }
        G::Mesh(mesh) => mesh_candidates(mesh, out, prefix),
        G::Insert { .. }
        // A body's display cache is a tessellation, not an analytic surface:
        // like `Mesh`, it contributes no snap vertices here. The one exception
        // is the opt-in `body_edge_snaps` path, which generates endpoint and
        // midpoint candidates from stored display edges in
        // `collect_candidates` (see `generate_body_edges`).
        | G::Body3d(_)
        | G::Text { .. }
        // ADR-0055: an `ATTDEF` is text-like and contributes no analytic snaps.
        | G::AttributeDefinition(_)
        | G::Shape { .. }
        | G::Opaque { .. }
        // Images and masks carry no analytic snap vertices here; picking and
        // bounds consumers still see them via their geometry.
        | G::Image { .. }
        | G::Mask { .. }
        // A point cloud's individual points are display pixels, not analytic
        // snap vertices; selecting its AABB stays in the pick layer.
        | G::PointCloud { .. } => {}
    }
}
/// Endpoint candidates on every mesh vertex and midpoint candidates on real
/// face-boundary edges.
///
/// A mesh stores one `face_sources` key per triangle. An edge shared by two
/// triangles with the same key is a triangulation diagonal, not a SketchUp edge,
/// so it offers no midpoint. An edge on the mesh boundary, or between two
/// different keys (including `None`), is a real feature edge and offers a
/// midpoint. A mesh without any source key still offers its vertices (real
/// positions) but no midpoints: there is no face boundary to trust.
pub(crate) fn mesh_candidates(mesh: &cad_domain::Mesh, out: &mut Vec<Raw>, prefix: &str) {
    use std::collections::BTreeMap;
    for point in &mesh.vertices {
        push_point(
            out,
            SnapKind::Endpoint,
            *point,
            format!(
                "{prefix}mesh:v:{:016x}{:016x}{:016x}",
                canonical_bits(point.x),
                canonical_bits(point.y),
                canonical_bits(point.z)
            ),
        );
    }
    if mesh.face_sources.len() != mesh.triangles.len() {
        return;
    }
    let mut edges: BTreeMap<MeshEdgeKey, MeshEdgeValue> = BTreeMap::new();
    for (triangle, source) in mesh.triangles.iter().zip(mesh.face_sources.iter()) {
        let corners: Option<[Point3; 3]> = triangle
            .iter()
            .map(|index| mesh.vertices.get(*index as usize).copied())
            .collect::<Option<Vec<_>>>()
            .and_then(|points| points.try_into().ok());
        let Some(corners) = corners else {
            continue;
        };
        for (a, b) in [
            (corners[0], corners[1]),
            (corners[1], corners[2]),
            (corners[2], corners[0]),
        ] {
            let ka = canonical_point(a);
            let kb = canonical_point(b);
            let (lo, hi, start, end) = if ka <= kb {
                (ka, kb, a, b)
            } else {
                (kb, ka, b, a)
            };
            edges
                .entry((lo, hi))
                .or_insert_with(|| (start, end, Vec::new()))
                .2
                .push(source.as_ref().map(|id| id.source_key.clone()));
        }
    }
    for (_, (a, b, keys)) in edges {
        let feature = keys.len() == 1 || keys.windows(2).any(|pair| pair[0] != pair[1]);
        if !feature {
            continue;
        }
        push_point(
            out,
            SnapKind::Midpoint,
            Point3 {
                x: (a.x + b.x) * 0.5,
                y: (a.y + b.y) * 0.5,
                z: (a.z + b.z) * 0.5,
            },
            format!("{prefix}mesh:m:{}", cad_domain::mesh_edge_key(a, b)),
        );
    }
}
fn canonical_bits(value: f64) -> u64 {
    if value == 0.0 {
        0.0f64.to_bits()
    } else {
        value.to_bits()
    }
}
fn canonical_point(point: Point3) -> [u64; 3] {
    [
        canonical_bits(point.x),
        canonical_bits(point.y),
        canonical_bits(point.z),
    ]
}
pub(crate) fn push_point(out: &mut Vec<Raw>, kind: SnapKind, point: Point3, key: String) {
    if cad_geometry::is_finite(point) {
        out.push(Raw { kind, point, key });
    }
}
/// Endpoint and midpoint candidates from a body's stored display edges.
///
/// Only those two kinds are produced: a display cache is a tessellation, so it
/// carries no face, triangle, center, quadrant or intersection semantics. A
/// polyline is chained segment by segment (`windows(2)`); shared interior
/// vertices derive the same coordinate key, so the global dedup keeps one
/// candidate for them. Midpoints are per segment and keyed by the canonical
/// (sorted) pair of their endpoint keys.
pub(crate) fn generate_body_edges(edges: &[Vec<Point3>], out: &mut Vec<Raw>) {
    for polyline in edges {
        for pair in polyline.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let key_a = vertex_key(a);
            let key_b = vertex_key(b);
            push_point(out, SnapKind::Endpoint, a, key_a.clone());
            push_point(out, SnapKind::Endpoint, b, key_b.clone());
            push_point(
                out,
                SnapKind::Midpoint,
                midpoint(a, b),
                midpoint_key(&key_a, &key_b),
            );
        }
    }
}
/// Coordinate-derived key for one display vertex.
///
/// Bit-normalised so `-0.0` and `0.0` name the same vertex; two segments that
/// share an interior vertex therefore produce one candidate, not two.
pub(crate) fn vertex_key(point: Point3) -> String {
    let bits = |value: f64| {
        let value = if value == 0.0 { 0.0 } else { value };
        value.to_bits()
    };
    format!(
        "body-vertex:{}:{}:{}",
        bits(point.x),
        bits(point.y),
        bits(point.z)
    )
}
/// Canonical key for a segment midpoint: the sorted pair of endpoint keys.
pub(crate) fn midpoint_key(a: &str, b: &str) -> String {
    if a <= b {
        format!("body-mid:{a}|{b}")
    } else {
        format!("body-mid:{b}|{a}")
    }
}
pub(crate) fn midpoint(a: Point3, b: Point3) -> Point3 {
    scale(add(a, b), 0.5)
}
pub(crate) fn line_candidates(
    a: Point3,
    b: Point3,
    probe: Option<Point3>,
    out: &mut Vec<Raw>,
    prefix: &str,
) {
    push_point(out, SnapKind::Endpoint, a, format!("{prefix}vertex:0"));
    push_point(out, SnapKind::Endpoint, b, format!("{prefix}vertex:1"));
    push_point(
        out,
        SnapKind::Midpoint,
        midpoint(a, b),
        format!("{prefix}edge:0"),
    );
    if let Some(p) = probe {
        if let Some(foot) = foot_on_segment(p, a, b) {
            push_point(
                out,
                SnapKind::Perpendicular,
                foot,
                format!("{prefix}edge:0"),
            );
        }
    }
}
pub(crate) fn foot_on_segment(p: Point3, a: Point3, b: Point3) -> Option<Point3> {
    let d = sub(b, a);
    let len2 = dot(d, d);
    if !len2.is_finite() || len2 < EPS {
        return None;
    }
    let t = dot(sub(p, a), d) / len2;
    if !t.is_finite() || !(0.0..=1.0).contains(&t) {
        return None;
    }
    Some(add(a, scale(d, t)))
}
pub(crate) fn polyline_candidates(
    points: &[Point3],
    bulges: &[f64],
    closed: bool,
    probe: Option<Point3>,
    out: &mut Vec<Raw>,
    prefix: &str,
) {
    let n = points.len();
    if n == 0 {
        return;
    }
    for (i, p) in points.iter().enumerate() {
        push_point(out, SnapKind::Endpoint, *p, format!("{prefix}vertex:{i}"));
    }
    if n < 2 {
        return;
    }
    let normal = polyline_plane_normal(points);
    let last = if closed { n } else { n - 1 };
    for i in 0..last {
        let a = points[i];
        let b = points[(i + 1) % n];
        let bulge = bulges.get(i).copied().unwrap_or(0.0);
        if bulge.abs() < EPS {
            push_point(
                out,
                SnapKind::Midpoint,
                midpoint(a, b),
                format!("{prefix}edge:{i}"),
            );
            if let Some(p) = probe {
                if let Some(foot) = foot_on_segment(p, a, b) {
                    push_point(
                        out,
                        SnapKind::Perpendicular,
                        foot,
                        format!("{prefix}edge:{i}"),
                    );
                }
            }
        } else if let Some(arc) = bulge_arc_params(a, b, bulge, normal) {
            // The chord midpoint is not on the arc; only the true arc point is.
            push_point(
                out,
                SnapKind::Midpoint,
                arc.point_at(arc.start + arc.sweep * 0.5),
                format!("{prefix}edge:{i}"),
            );
            push_point(
                out,
                SnapKind::Center,
                arc.center,
                format!("{prefix}edge:{i}"),
            );
            for k in 0..4 {
                let q = k as f64 * FRAC_PI_2;
                if arc.in_sweep(q) {
                    push_point(
                        out,
                        SnapKind::Quadrant,
                        arc.point_at(q),
                        format!("{prefix}edge:{i}:q{k}"),
                    );
                }
            }
            if let Some(p) = probe {
                if let Some(point) = arc.nearest(p) {
                    push_point(
                        out,
                        SnapKind::Perpendicular,
                        point,
                        format!("{prefix}edge:{i}"),
                    );
                }
            }
        }
    }
}
pub(crate) fn circle_candidates(
    center: Point3,
    normal: Point3,
    radius: f64,
    probe: Option<Point3>,
    out: &mut Vec<Raw>,
    prefix: &str,
) {
    if !radius.is_finite() || radius.abs() < EPS {
        return;
    }
    let radius = radius.abs();
    push_point(out, SnapKind::Center, center, format!("{prefix}center"));
    let (ax, ay, _) = arbitrary_axis(normal);
    for (i, axis) in [ax, ay, scale(ax, -1.0), scale(ay, -1.0)]
        .iter()
        .enumerate()
    {
        push_point(
            out,
            SnapKind::Quadrant,
            add(center, scale(*axis, radius)),
            format!("{prefix}quadrant:{i}"),
        );
    }
    if let Some(p) = probe {
        if let Some(point) = nearest_on_circle(p, center, normal, radius) {
            push_point(
                out,
                SnapKind::Perpendicular,
                point,
                format!("{prefix}circle"),
            );
        }
    }
}
pub(crate) fn nearest_on_circle(
    probe: Point3,
    center: Point3,
    normal: Point3,
    radius: f64,
) -> Option<Point3> {
    let n = normalize(normal);
    let mut d = sub(probe, center);
    d = sub(d, scale(n, dot(d, n)));
    if length(d) < EPS {
        return None;
    }
    Some(add(center, scale(normalize(d), radius)))
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn arc_candidates(
    center: Point3,
    normal: Point3,
    radius: f64,
    start: f64,
    sweep: f64,
    probe: Option<Point3>,
    out: &mut Vec<Raw>,
    prefix: &str,
) {
    if !radius.is_finite() || radius.abs() < EPS || !sweep.is_finite() || sweep.abs() < EPS {
        return;
    }
    let radius = radius.abs();
    let sweep = normalize_sweep(sweep);
    if !start.is_finite() {
        return;
    }
    let (ax, ay, _) = arbitrary_axis(normal);
    let point_at = |t: f64| {
        add(
            center,
            add(scale(ax, t.cos() * radius), scale(ay, t.sin() * radius)),
        )
    };
    let full = sweep.abs() >= TAU - 1e-9;
    let in_sweep = move |theta: f64| {
        full || {
            let t = (theta - start) / sweep;
            (0.0..=1.0).contains(&t)
        }
    };
    push_point(out, SnapKind::Center, center, format!("{prefix}center"));
    push_point(
        out,
        SnapKind::Endpoint,
        point_at(start),
        format!("{prefix}vertex:0"),
    );
    push_point(
        out,
        SnapKind::Endpoint,
        point_at(start + sweep),
        format!("{prefix}vertex:1"),
    );
    push_point(
        out,
        SnapKind::Midpoint,
        point_at(start + sweep * 0.5),
        format!("{prefix}arc"),
    );
    for k in 0..4 {
        let q = k as f64 * FRAC_PI_2;
        if in_sweep(q) {
            push_point(
                out,
                SnapKind::Quadrant,
                point_at(q),
                format!("{prefix}quadrant:{k}"),
            );
        }
    }
    if let Some(p) = probe {
        let d = sub(p, center);
        let angle = dot(d, ay).atan2(dot(d, ax));
        for candidate in [angle, angle + std::f64::consts::PI] {
            if in_sweep(candidate) {
                push_point(
                    out,
                    SnapKind::Perpendicular,
                    point_at(candidate),
                    format!("{prefix}arc"),
                );
                break;
            }
        }
    }
}
