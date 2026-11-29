#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn map_normals(raw: &tobj::Mesh, vertex_count: usize) -> Vec<Point3> {
    if raw.normals.len() != vertex_count * 3 {
        // Mixed per-face normals can leave a shorter list under `single_index`.
        // A short/partial list would be indexed out of bounds by consumers, so
        // follow the established "empty means none" convention.
        return Vec::new();
    }
    let mut normals = Vec::with_capacity(vertex_count);
    for chunk in raw.normals.as_chunks::<3>().0 {
        let normal = Point3 {
            x: chunk[0] as f64,
            y: chunk[1] as f64,
            z: chunk[2] as f64,
        };
        if !normal.x.is_finite() || !normal.y.is_finite() || !normal.z.is_finite() {
            return Vec::new();
        }
        normals.push(normal);
    }
    normals
}
pub(crate) fn map_colors(raw: &tobj::Mesh, vertex_count: usize) -> Vec<[u8; 3]> {
    if raw.vertex_color.len() != vertex_count * 3 {
        return Vec::new();
    }
    raw.vertex_color
        .as_chunks::<3>()
        .0
        .iter()
        .map(|chunk| {
            [
                unit_to_u8(chunk[0]),
                unit_to_u8(chunk[1]),
                unit_to_u8(chunk[2]),
            ]
        })
        .collect()
}
pub(crate) fn unit_to_u8(value: f32) -> u8 {
    if !value.is_finite() {
        return 0;
    }
    (value.clamp(0.0, 1.0) * 255.0).round() as u8
}
/// The entity colour a model's material provides, if any.
///
/// The bytes-only import never loads an external `mtllib`, so this normally
/// falls back to `ByLayer`. Keeping the mapping explicit means a future
/// in-memory MTL source cannot silently change the convention.
pub(crate) fn material_color(material_id: Option<usize>, materials: &[Material]) -> EntityColor {
    let Some(id) = material_id else {
        return EntityColor::ByLayer;
    };
    let Some(diffuse) = materials.get(id).and_then(|material| material.diffuse) else {
        return EntityColor::ByLayer;
    };
    if !diffuse.iter().all(|channel| channel.is_finite()) {
        return EntityColor::ByLayer;
    }
    EntityColor::Explicit([
        unit_to_u8(diffuse[0]),
        unit_to_u8(diffuse[1]),
        unit_to_u8(diffuse[2]),
    ])
}
/// Count raw `f` records with more than three corners.
///
/// `tobj` is asked to triangulate, which discards the original arity, so this
/// conservative text scan recovers exactly the fact the report needs. It walks
/// the whole file (the import already holds it) and ignores blank lines and
/// `#` comments.
pub(crate) fn count_ngon_faces(bytes: &[u8]) -> usize {
    let text = String::from_utf8_lossy(bytes);
    let mut count = 0usize;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut tokens = line.split_whitespace();
        if tokens.next() != Some("f") {
            continue;
        }
        let corners = tokens.take_while(|token| !token.starts_with('#')).count();
        if corners > 3 {
            count += 1;
        }
    }
    count
}
/// Whether the file declares any texture material at all: an `mtllib` (the MTL
/// holds the image paths) or per-vertex texture coordinates (`vt`).
///
/// This is a conservative line scan, like [`count_ngon_faces`]: `tobj` parses
/// both but the bytes-only import cannot resolve the MTL, so the honest report
/// is one document-level loss. Blank lines and `#` comments are ignored.
pub(crate) fn declares_texture_data(bytes: &[u8]) -> bool {
    let text = String::from_utf8_lossy(bytes);
    text.lines().any(|line| {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            return false;
        }
        matches!(line.split_whitespace().next(), Some("mtllib" | "vt"))
    })
}
/// Merge a split model back into its object/material group.
pub(crate) fn merge_mesh(target: &mut Mesh, source: Mesh) {
    let target_vertices = target.vertices.len();
    let source_vertices = source.vertices.len();
    let target_has_normals = target.normals.len() == target_vertices;
    let source_has_normals = source.normals.len() == source_vertices;
    let target_has_colors = target.colors.len() == target_vertices;
    let source_has_colors = source.colors.len() == source_vertices;

    let offset = target_vertices as u32;
    target.vertices.extend(source.vertices);
    target
        .triangles
        .extend(source.triangles.into_iter().map(|triangle| {
            [
                triangle[0] + offset,
                triangle[1] + offset,
                triangle[2] + offset,
            ]
        }));

    if target_has_normals && source_has_normals {
        target.normals.extend(source.normals);
    } else {
        target.normals.clear();
    }
    if target_has_colors && source_has_colors {
        target.colors.extend(source.colors);
    } else {
        target.colors.clear();
    }
}
/// The Wavefront OBJ connector descriptor.
///
/// Owned by this crate. This crate writes the geometry (`v`/`vn`/`f`, one `o`
/// per source entity); the writer is lossy because OBJ stores no
/// per-vertex colours here (no `mtllib` is emitted) and no units.
///
/// `spec` is [`SpecVisibility::Public`]: Wavefront OBJ is a plain-text format
/// with a published description, implemented through `tobj`.
pub const DESCRIPTOR_OBJ: ConnectorDescriptor = ConnectorDescriptor {
    id: "obj",
    name_key: "connector.obj.name",
    extensions: &["obj"],
    spec: SpecVisibility::Public,
    import: Some(ImportCapability {
        versions: "Wavefront OBJ (triangulated, no mtllib)",
        container: "obj",
    }),
    export: Some(ExportCapability {
        versions: "Wavefront OBJ",
        level: FidelityLevel::L1,
        lossy: true,
        experimental: false,
    }),
    declared_classes: &[],
};
