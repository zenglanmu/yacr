#![allow(unused_imports, unused_macros)]
use super::*;

impl ClipVertex {
    /// Whether two vertices are identical in every clipped attribute, so a
    /// duplicate produced by clipping can be removed without losing data.
    fn same(&self, other: &ClipVertex) -> bool {
        self.pos == other.pos
            && self.z == other.z
            && self.normal == other.normal
            && self.color == other.color
            && self.uv == other.uv
    }

    pub(crate) fn lerp(&self, other: &ClipVertex, t: f64) -> ClipVertex {
        ClipVertex {
            pos: [
                self.pos[0] + (other.pos[0] - self.pos[0]) * t,
                self.pos[1] + (other.pos[1] - self.pos[1]) * t,
            ],
            z: self.z + (other.z - self.z) * t,
            normal: match (self.normal, other.normal) {
                (Some(a), Some(b)) => Some(Point3 {
                    x: a.x + (b.x - a.x) * t,
                    y: a.y + (b.y - a.y) * t,
                    z: a.z + (b.z - a.z) * t,
                }),
                _ => None,
            },
            color: match (self.color, other.color) {
                (Some(a), Some(b)) => Some([
                    lerp_channel(a[0], b[0], t),
                    lerp_channel(a[1], b[1], t),
                    lerp_channel(a[2], b[2], t),
                ]),
                _ => None,
            },
            // UV0 is a surface parameter: interpolate it linearly along the cut
            // edge (no wrapping, no re-normalisation) so a clipped triangle keeps
            // the exact texture mapping of the source surface.
            uv: match (self.uv, other.uv) {
                (Some(a), Some(b)) => Some([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]),
                _ => None,
            },
        }
    }
}
pub(crate) fn lerp_channel(a: u8, b: u8, t: f64) -> u8 {
    let value = a as f64 + (b as f64 - a as f64) * t;
    value.round().clamp(0.0, 255.0) as u8
}
pub(crate) fn clip_clip_vertices(
    input: Vec<ClipVertex>,
    axis: usize,
    bound: f64,
    keep_above: bool,
) -> Vec<ClipVertex> {
    if input.is_empty() {
        return Vec::new();
    }
    let inside = |p: [f64; 2]| {
        if keep_above {
            p[axis] >= bound
        } else {
            p[axis] <= bound
        }
    };
    let n = input.len();
    let mut out = Vec::with_capacity(n + 1);
    for i in 0..n {
        let current = input[i];
        let previous = input[(i + n - 1) % n];
        let current_in = inside(current.pos);
        let previous_in = inside(previous.pos);
        if current_in {
            if !previous_in {
                out.push(intersect_clip_vertices(previous, current, axis, bound));
            }
            out.push(current);
        } else if previous_in {
            out.push(intersect_clip_vertices(previous, current, axis, bound));
        }
    }
    out
}
pub(crate) fn intersect_clip_vertices(
    a: ClipVertex,
    b: ClipVertex,
    axis: usize,
    bound: f64,
) -> ClipVertex {
    let denom = b.pos[axis] - a.pos[axis];
    let t = if denom.abs() > 1e-300 {
        (bound - a.pos[axis]) / denom
    } else {
        0.0
    };
    let mut out = a.lerp(&b, t);
    // Snap exactly onto the clip plane so the boundary is exact, not rounded.
    out.pos[axis] = bound;
    out
}
/// The output streams of one clipped mesh, accumulated across triangles.
///
/// A struct rather than four `&mut Vec` parameters: the push helper already took
/// six arguments, and the UV0 stream makes it seven (over the readable limit).
pub(crate) struct ClippedMesh {
    vertices: Vec<Point3>,
    normals: Vec<Point3>,
    colors: Vec<[u8; 3]>,
    uvs: Vec<[f64; 2]>,
}
impl ClippedMesh {
    pub(crate) fn new() -> Self {
        Self {
            vertices: Vec::new(),
            normals: Vec::new(),
            colors: Vec::new(),
            uvs: Vec::new(),
        }
    }

    /// Append `source`, interpolating whichever optional attributes the source
    /// mesh carries. Returns the base index of the appended block.
    fn push(
        &mut self,
        source: &[ClipVertex],
        has_normals: bool,
        has_colors: bool,
        has_uvs: bool,
    ) -> Result<u32, ClipRefusal> {
        let base = u32::try_from(self.vertices.len()).map_err(|_| {
            ClipRefusal::new(
                clip_reason::MESH_UNCLIPPABLE,
                "clipped mesh exceeds 32-bit vertex addressing",
            )
        })?;
        if self.vertices.len().saturating_add(source.len()) > u32::MAX as usize {
            return Err(ClipRefusal::new(
                clip_reason::MESH_UNCLIPPABLE,
                "clipped mesh exceeds 32-bit vertex addressing",
            ));
        }
        for vertex in source {
            self.vertices.push(Point3 {
                x: vertex.pos[0],
                y: vertex.pos[1],
                z: vertex.z,
            });
            if has_normals {
                self.normals.push(crate::transform::normalize(
                    vertex.normal.unwrap_or_default(),
                ));
            }
            if has_colors {
                self.colors.push(vertex.color.unwrap_or([0, 0, 0]));
            }
            if has_uvs {
                // A surviving vertex always carries the UV of its source edge, so
                // the stream stays aligned with `vertices` one-to-one.
                self.uvs.push(vertex.uv.unwrap_or([0.0, 0.0]));
            }
        }
        Ok(base)
    }
}
/// Clip every triangle of `mesh` against the paper rectangle `[center ± half]`.
///
/// Each triangle is clipped independently with Sutherland–Hodgman, then
/// fan-triangulated; per-vertex z, normal and sRGB colour are interpolated at
/// the new edge vertices, so a partially visible gradient facet keeps its
/// correct colour ramp. A triangle wholly inside is reused verbatim; a triangle
/// wholly outside disappears.
///
/// `Ok(None)` means the whole mesh lies outside the window (an exact omission).
/// `Err` means the mesh cannot be clipped exactly (a missing index, a non-finite
/// coordinate, or a 32-bit vertex overflow); the caller must keep the original
/// geometry and report the refusal instead of dropping or faking it.
pub fn clip_mesh_to_rect(
    mesh: &Mesh,
    center: [f64; 2],
    half: [f64; 2],
) -> Result<Option<Mesh>, ClipRefusal> {
    let min = [center[0] - half[0], center[1] - half[1]];
    let max = [center[0] + half[0], center[1] + half[1]];
    let has_normals = mesh.normals.len() == mesh.vertices.len();
    let has_colors = mesh.colors.len() == mesh.vertices.len();
    // UV0 survives clipping whenever it is aligned with the vertices. A mesh may
    // carry UVs without a texture (the mapping is still a true surface property),
    // so the predicate is the domain invariant, not `texture.is_some()`. A
    // texture *without* UVs cannot be sampled: the domain forbids it, and the
    // rebuild below drops that invalid combination instead of faking UVs.
    let has_uvs = !mesh.uvs.is_empty() && mesh.uvs.len() == mesh.vertices.len();
    let has_sources = mesh.face_sources.len() == mesh.triangles.len();

    for vertex in &mesh.vertices {
        if !finite_point(vertex) {
            return Err(ClipRefusal::new(
                clip_reason::MESH_UNCLIPPABLE,
                "mesh has a non-finite vertex; it cannot be clipped exactly",
            ));
        }
    }

    let mut out = ClippedMesh::new();
    let mut triangles: Vec<[u32; 3]> = Vec::new();
    let mut face_sources: Vec<Option<SubElementId>> = Vec::new();

    for (triangle_index, triangle) in mesh.triangles.iter().enumerate() {
        let indices = [
            triangle[0] as usize,
            triangle[1] as usize,
            triangle[2] as usize,
        ];
        if indices.iter().any(|index| *index >= mesh.vertices.len()) {
            return Err(ClipRefusal::new(
                clip_reason::MESH_UNCLIPPABLE,
                format!("mesh triangle {triangle_index} references a missing vertex"),
            ));
        }
        let source = if has_sources {
            mesh.face_sources[triangle_index].clone()
        } else {
            None
        };
        let originals = [0usize, 1, 2].map(|k| {
            let vi = indices[k];
            ClipVertex {
                pos: [mesh.vertices[vi].x, mesh.vertices[vi].y],
                z: mesh.vertices[vi].z,
                normal: has_normals.then(|| mesh.normals[vi]),
                color: has_colors.then(|| mesh.colors[vi]),
                uv: has_uvs.then(|| mesh.uvs[vi]),
            }
        });

        // A triangle wholly inside is reused without splitting or re-welding.
        if originals.iter().all(|v| {
            v.pos[0] >= min[0] && v.pos[0] <= max[0] && v.pos[1] >= min[1] && v.pos[1] <= max[1]
        }) {
            let base = out.push(&originals, has_normals, has_colors, has_uvs)?;
            triangles.push([base, base + 1, base + 2]);
            face_sources.push(source.clone());
            continue;
        }

        let mut polygon = originals.to_vec();
        polygon = clip_clip_vertices(polygon, 0, min[0], true);
        polygon = clip_clip_vertices(polygon, 0, max[0], false);
        polygon = clip_clip_vertices(polygon, 1, min[1], true);
        polygon = clip_clip_vertices(polygon, 1, max[1], false);
        polygon.dedup_by(|a, b| a.same(b));
        if polygon.len() >= 2 {
            let (first, last) = (polygon[0], polygon[polygon.len() - 1]);
            if first.same(&last) {
                polygon.pop();
            }
        }
        if polygon.len() < 3 {
            // A fully clipped (or degenerate) triangle contributes no area.
            continue;
        }
        let base = out.push(&polygon, has_normals, has_colors, has_uvs)?;
        for k in 1..polygon.len() - 1 {
            triangles.push([base, base + k as u32, base + k as u32 + 1]);
            face_sources.push(source.clone());
        }
    }

    if triangles.is_empty() {
        return Ok(None);
    }
    Ok(Some(Mesh {
        vertices: out.vertices,
        triangles,
        normals: if has_normals { out.normals } else { Vec::new() },
        face_sources,
        colors: if has_colors { out.colors } else { Vec::new() },
        // The UV stream survives with exactly one entry per surviving vertex, so
        // the clipped mesh keeps the source surface parameterisation.
        uvs: if has_uvs { out.uvs } else { Vec::new() },
        // Clipping removes triangles, never the material: the texture key is
        // carried whenever its UVs were (a texture without UVs cannot be sampled).
        texture: if has_uvs { mesh.texture.clone() } else { None },
        // The PBR channel set is carried verbatim. The scalar factors are
        // UV-independent, so they always survive; a PBR texture key whose UV
        // stream did not survive is dropped downstream by the scene sanitiser
        // (ADR-0039 D6), never silently sampled with fabricated UVs.
        pbr: mesh.pbr.clone(),
    }))
}
/// Clip every triangle of `mesh` to a simple (possibly concave) clip polygon.
///
/// A triangle wholly inside the clip is reused verbatim. Otherwise the clip is
/// ear-clipped into convex windows and each triangle is intersected with every
/// window (exact, because the windows partition the clip); the surviving convex
/// pieces are fan-triangulated with z, normal and sRGB colour interpolated at
/// the new edge vertices. A concave clip therefore cuts a triangle into exactly
/// the visible region — several pieces when one triangle is sliced into two
/// lobes — never its bounding box.
///
/// `Ok(None)` means the whole mesh lies outside the clip (an exact omission) and
/// `Err` means it cannot be clipped exactly, with the same stable codes as
/// [`clip_mesh_to_rect`].
pub fn clip_mesh_to_polygon(mesh: &Mesh, clip: &PaperClip) -> Result<Option<Mesh>, ClipRefusal> {
    let has_normals = mesh.normals.len() == mesh.vertices.len();
    let has_colors = mesh.colors.len() == mesh.vertices.len();
    let has_uvs = !mesh.uvs.is_empty() && mesh.uvs.len() == mesh.vertices.len();
    let has_sources = mesh.face_sources.len() == mesh.triangles.len();

    for vertex in &mesh.vertices {
        if !finite_point(vertex) {
            return Err(ClipRefusal::new(
                clip_reason::MESH_UNCLIPPABLE,
                "mesh has a non-finite vertex; it cannot be clipped exactly",
            ));
        }
    }

    let windows = clip.triangles();
    let mut out = ClippedMesh::new();
    let mut triangles: Vec<[u32; 3]> = Vec::new();
    let mut face_sources: Vec<Option<SubElementId>> = Vec::new();

    for (triangle_index, triangle) in mesh.triangles.iter().enumerate() {
        let indices = [
            triangle[0] as usize,
            triangle[1] as usize,
            triangle[2] as usize,
        ];
        if indices.iter().any(|index| *index >= mesh.vertices.len()) {
            return Err(ClipRefusal::new(
                clip_reason::MESH_UNCLIPPABLE,
                format!("mesh triangle {triangle_index} references a missing vertex"),
            ));
        }
        let source = if has_sources {
            mesh.face_sources[triangle_index].clone()
        } else {
            None
        };
        let originals = [0usize, 1, 2].map(|k| {
            let vi = indices[k];
            ClipVertex {
                pos: [mesh.vertices[vi].x, mesh.vertices[vi].y],
                z: mesh.vertices[vi].z,
                normal: has_normals.then(|| mesh.normals[vi]),
                color: has_colors.then(|| mesh.colors[vi]),
                uv: has_uvs.then(|| mesh.uvs[vi]),
            }
        });

        // A triangle that is wholly inside the clip (inclusive of the boundary,
        // and with no edge leaving through a concave notch) is reused verbatim.
        let corners = originals.map(|vertex| vertex.pos);
        if clip.holds(&corners) {
            let base = out.push(&originals, has_normals, has_colors, has_uvs)?;
            triangles.push([base, base + 1, base + 2]);
            face_sources.push(source.clone());
            continue;
        }

        for window in &windows {
            let mut polygon = clip_vertices_to_window(originals.to_vec(), window);
            polygon.dedup_by(|a, b| a.same(b));
            if polygon.len() >= 2 {
                let (first, last) = (polygon[0], polygon[polygon.len() - 1]);
                if first.same(&last) {
                    polygon.pop();
                }
            }
            if polygon.len() < 3 {
                // A fully clipped (or degenerate) piece contributes no area.
                continue;
            }
            let base = out.push(&polygon, has_normals, has_colors, has_uvs)?;
            for k in 1..polygon.len() - 1 {
                triangles.push([base, base + k as u32, base + k as u32 + 1]);
                face_sources.push(source.clone());
            }
        }
    }

    if triangles.is_empty() {
        return Ok(None);
    }
    Ok(Some(Mesh {
        vertices: out.vertices,
        triangles,
        normals: if has_normals { out.normals } else { Vec::new() },
        face_sources,
        colors: if has_colors { out.colors } else { Vec::new() },
        uvs: if has_uvs { out.uvs } else { Vec::new() },
        texture: if has_uvs { mesh.texture.clone() } else { None },
        // Same rule as the rectangle clip: the PBR material travels with the
        // surviving triangles; a texture key without a surviving UV stream is
        // dropped by the scene sanitiser, not sampled with invented UVs.
        pbr: mesh.pbr.clone(),
    }))
}
