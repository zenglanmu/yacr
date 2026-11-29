#![allow(unused_imports, unused_macros)]
use super::*;

/// Derive the **unique** triangle-edge segments of a display mesh.
///
/// Used only by `VSCURRENT WIREFRAME` for a triangulated body whose cache has no
/// stored boundary edges (sphere/torus full primitives). Every triangle
/// contributes its three edges; a shared edge (a quad diagonal, a sphere mesh
/// seam) appears once, keyed by its unordered endpoint pair in first-occurrence
/// order, so the output is deterministic for a given mesh. Non-finite endpoints
/// and zero-length pairs are dropped rather than forwarded to the renderer. A
/// triangle index outside the vertex array is skipped — the provider never reads
/// past the mesh it was handed.
pub(crate) fn triangle_edge_segments(mesh: &Mesh) -> Vec<Point3> {
    use std::collections::HashSet;

    fn key(point: Point3) -> Option<[u64; 3]> {
        let coords = [point.x, point.y, point.z];
        if coords.iter().any(|value| !value.is_finite()) {
            return None;
        }
        Some([point.x.to_bits(), point.y.to_bits(), point.z.to_bits()])
    }

    let mut seen: HashSet<[[u64; 3]; 2]> = HashSet::new();
    let mut segments = Vec::new();
    fn push(a: Point3, b: Point3, seen: &mut HashSet<[[u64; 3]; 2]>, segments: &mut Vec<Point3>) {
        let (Some(a_key), Some(b_key)) = (key(a), key(b)) else {
            return;
        };
        if a_key == b_key {
            return;
        }
        let pair = if a_key <= b_key {
            [a_key, b_key]
        } else {
            [b_key, a_key]
        };
        if seen.insert(pair) {
            segments.push(a);
            segments.push(b);
        }
    }
    for triangle in &mesh.triangles {
        let [i, j, k] = *triangle;
        let (Some(a), Some(b), Some(c)) = (
            mesh.vertices.get(i as usize),
            mesh.vertices.get(j as usize),
            mesh.vertices.get(k as usize),
        ) else {
            continue;
        };
        push(*a, *b, &mut seen, &mut segments);
        push(*b, *c, &mut seen, &mut segments);
        push(*c, *a, &mut seen, &mut segments);
    }
    segments
}
/// Tessellate a curve-like entity into a chord polyline and push it as a
/// `Lines` fragment (the pre-conic display path).
///
/// A shape that yields fewer than two points becomes an explicit `Missing`
/// result with a diagnostic, never an empty success.
pub(crate) fn push_chord_fragment(
    entity: &DbEntity,
    geometry: &SemanticGeometry,
    context: &RepresentationContext,
    source: SelectionRef,
    geometry_source: GeometrySource,
    representation: &mut DisplayRepresentation,
) {
    let points = tessellate_geometry(geometry, chord_tessellation_params(context));
    if points.len() >= 2 {
        representation.fragments.push(DisplayFragment {
            source,
            geometry_source,
            precision: Precision::Analytic,
            alpha: 1.0,
            draw_order: entity.draw_order,
            color: DEFAULT_RENDER_COLOR,
            color_unresolved: true,
            lineweight: DEFAULT_LINEWEIGHT_MM,
            lineweight_unresolved: true,
            linetype: LinetypePattern::continuous(),
            linetype_unresolved: true,
            linetype_scale: 1.0,
            primitive: DisplayPrimitive::Lines(Arc::from(points.into_boxed_slice())),
        });
    } else {
        representation.completeness =
            Completeness::Missing(vec!["no display representation in this build".into()]);
        representation.diagnostics.push(Diagnostic {
            object: Some(ObjectId(entity.id.0)),
            code: "representation.empty".into(),
            message: format!("{} produced no drawable points", entity.object.type_key),
        });
    }
}
/// The list of display edges whose adjacent triangles meet **above** `angle`
/// degrees; an edge between two faces at or below the threshold is softened away.
///
/// Only edges that coincide exactly with a display-triangle edge are candidates
/// (the stored edge endpoints are the mesh's own vertices for an imported body).
/// A boundary edge (one adjacent triangle), a non-manifold edge (three or more)
/// or an unmatched segment is kept: softening never invents a hidden silhouette,
/// and an edge the mesh cannot explain stays visible.
pub(crate) fn soften_edge_segments(
    mesh: &cad_domain::Mesh,
    segments: &[Point3],
    angle: f64,
) -> Vec<Point3> {
    use std::collections::HashMap;
    type Key = ((u64, u64, u64), (u64, u64, u64));
    let vertex_key = |point: Point3| {
        let bits = |value: f64| if value == 0.0 { 0 } else { value.to_bits() };
        (bits(point.x), bits(point.y), bits(point.z))
    };
    let edge_key = |a: Point3, b: Point3| {
        let (a, b) = (vertex_key(a), vertex_key(b));
        if a <= b {
            (a, b)
        } else {
            (b, a)
        }
    };
    let mut normals: HashMap<Key, Vec<[f64; 3]>> = HashMap::new();
    for triangle in &mesh.triangles {
        let indices = triangle.map(|index| index as usize);
        if indices.iter().any(|index| *index >= mesh.vertices.len()) {
            continue;
        }
        let [a, b, c] = indices.map(|index| mesh.vertices[index]);
        let u = [b.x - a.x, b.y - a.y, b.z - a.z];
        let v = [c.x - a.x, c.y - a.y, c.z - a.z];
        let normal = [
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ];
        let length = normal[0].hypot(normal[1]).hypot(normal[2]);
        if !length.is_finite() || length <= 1e-12 {
            continue;
        }
        let normal = [normal[0] / length, normal[1] / length, normal[2] / length];
        for (i, j) in [(0, 1), (1, 2), (2, 0)] {
            let key = edge_key(mesh.vertices[indices[i]], mesh.vertices[indices[j]]);
            normals.entry(key).or_default().push(normal);
        }
    }
    segments
        .as_chunks::<2>()
        .0
        .iter()
        .filter(|pair| {
            let Some(adjacent) = normals.get(&edge_key(pair[0], pair[1])) else {
                return true;
            };
            let [first, second] = adjacent.as_slice() else {
                return true;
            };
            let dot = (first[0] * second[0] + first[1] * second[1] + first[2] * second[2])
                .clamp(-1.0, 1.0);
            dot.acos().to_degrees() > angle
        })
        .flatten()
        .copied()
        .collect()
}
