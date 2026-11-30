//! Document material textures on display meshes.
//!
//! A material row may name a document texture (`textures/<key>`, ADR-0038). The
//! display mesh carries the same logical key and UV0, so a painted mesh samples
//! the document texture instead of its imported base-colour texture. UVs are
//! only invented when the mesh has none: an importer parameterisation is kept
//! untouched (the material texture overrides the key, not the mapping).

use std::sync::Arc;

use cad_domain::{is_valid_texture_key, Mesh, Point3};

use crate::primitive::DisplayPrimitive;

/// Normalize the mesh's x/y bounding box to UV0 in `[0, 1]`.
///
/// A zero (or non-finite) extent maps that axis to `0.0`, and every output
/// component is finite. This is the fallback parameterisation used when a
/// material texture meets a mesh that arrived without UVs; it is deliberately
/// planar (top-down) rather than a per-triangle unwrap.
pub(super) fn planar_xy_uvs(vertices: &[Point3]) -> Vec<[f64; 2]> {
    let mut min_x = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    for vertex in vertices {
        if vertex.x.is_finite() {
            min_x = min_x.min(vertex.x);
            max_x = max_x.max(vertex.x);
        }
        if vertex.y.is_finite() {
            min_y = min_y.min(vertex.y);
            max_y = max_y.max(vertex.y);
        }
    }
    let span = |min: f64, max: f64| {
        let width = max - min;
        (width.is_finite() && width > 0.0).then_some((min, width))
    };
    let x = span(min_x, max_x);
    let y = span(min_y, max_y);
    vertices
        .iter()
        .map(|vertex| {
            let axis = |value: f64, range: Option<(f64, f64)>| match range {
                Some((min, width)) if value.is_finite() => ((value - min) / width).clamp(0.0, 1.0),
                _ => 0.0,
            };
            [axis(vertex.x, x), axis(vertex.y, y)]
        })
        .collect()
}

/// Carry a whole-entity material texture key onto a mesh primitive.
///
/// Only `Mesh` and `MeshWithStoredEdges` are texturable; the text-glyph
/// `MeshWithoutEdgeOverlay` class and every non-mesh primitive are returned
/// unchanged. A `None` (or non-canonical) key is a no-op, so an importer's own
/// `Mesh.texture`/UVs survive when the material declares no texture.
pub(super) fn apply_material_texture(
    primitive: DisplayPrimitive,
    key: Option<&str>,
) -> DisplayPrimitive {
    let Some(key) = key.filter(|key| is_valid_texture_key(key)) else {
        return primitive;
    };
    match primitive {
        DisplayPrimitive::Mesh(mesh) => DisplayPrimitive::Mesh(textured(mesh, key)),
        DisplayPrimitive::MeshWithStoredEdges {
            mesh,
            edges,
            derive_when_empty,
        } => DisplayPrimitive::MeshWithStoredEdges {
            mesh: textured(mesh, key),
            edges,
            derive_when_empty,
        },
        other => other,
    }
}

/// Copy the mesh under the material key, keeping existing UVs and filling in a
/// planar parameterisation only when there are none.
fn textured(mesh: Arc<Mesh>, key: &str) -> Arc<Mesh> {
    let mut mesh = (*mesh).clone();
    mesh.texture = Some(key.to_owned());
    if mesh.uvs.is_empty() {
        mesh.uvs = planar_xy_uvs(&mesh.vertices);
    }
    Arc::new(mesh)
}
