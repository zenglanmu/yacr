#![allow(unused_imports, unused_macros)]
use super::*;

/// A half-space clip plane in world space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClipPlane {
    /// A point on the plane.
    pub origin: Point3,
    /// The unit normal; the positive side is removed.
    pub normal: Point3,
}
impl ClipPlane {
    /// Build a plane from an origin and a non-zero normal.
    pub fn new(origin: Point3, normal: Point3) -> Option<Self> {
        let length = (normal.x * normal.x + normal.y * normal.y + normal.z * normal.z).sqrt();
        if !length.is_finite()
            || length < 1.0e-9
            || !origin.x.is_finite()
            || !origin.y.is_finite()
            || !origin.z.is_finite()
        {
            return None;
        }
        Some(ClipPlane {
            origin,
            normal: Point3 {
                x: normal.x / length,
                y: normal.y / length,
                z: normal.z / length,
            },
        })
    }

    /// Signed distance of a world point; positive is removed.
    fn distance(&self, point: [f64; 3]) -> f64 {
        (point[0] - self.origin.x) * self.normal.x
            + (point[1] - self.origin.y) * self.normal.y
            + (point[2] - self.origin.z) * self.normal.z
    }
}
/// Clip every batch in `delta` against `plane`, dropping fully removed batches.
///
/// Images and masks are left untouched (documented boundary).
pub fn clip_delta(delta: &mut SceneDelta, plane: &ClipPlane) {
    delta.added.retain_mut(|batch| {
        clip_batch(batch, plane);
        batch_has_geometry(batch)
    });
    delta.images.retain_mut(|image| clip_image(image, plane));
}
pub(crate) fn clip_image(image: &mut ImageBatch, plane: &ClipPlane) -> bool {
    let polygon: Vec<ImageVertex> = if let Some(clip) = &image.clip {
        clip.to_vec()
    } else {
        const CORNERS: [[f64; 2]; 4] = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        CORNERS
            .iter()
            .map(|[u, v]| ImageVertex {
                position: image.transform.apply_point(Point3 {
                    x: *u,
                    y: *v,
                    z: 0.0,
                }),
                uv: [*u, *v],
            })
            .collect()
    };
    let clipped: Vec<ImageVertex> = clip_image_polygon(&polygon, plane);
    if clipped.len() < 3 {
        return false;
    }
    image.clip = Some(Arc::from(clipped.into_boxed_slice()));
    true
}
pub(crate) fn clip_image_polygon(polygon: &[ImageVertex], plane: &ClipPlane) -> Vec<ImageVertex> {
    if polygon.is_empty() {
        return Vec::new();
    }
    let mut output = Vec::with_capacity(polygon.len() + 1);
    for index in 0..polygon.len() {
        let current = polygon[index];
        let previous = polygon[(index + polygon.len() - 1) % polygon.len()];
        let current_distance =
            plane.distance([current.position.x, current.position.y, current.position.z]);
        let previous_distance = plane.distance([
            previous.position.x,
            previous.position.y,
            previous.position.z,
        ]);
        let current_inside = current_distance <= 0.0;
        let previous_inside = previous_distance <= 0.0;
        if current_inside != previous_inside {
            let denominator = previous_distance - current_distance;
            let t = if denominator.abs() > 1.0e-12 {
                previous_distance / denominator
            } else {
                0.0
            };
            output.push(ImageVertex {
                position: Point3 {
                    x: previous.position.x + (current.position.x - previous.position.x) * t,
                    y: previous.position.y + (current.position.y - previous.position.y) * t,
                    z: previous.position.z + (current.position.z - previous.position.z) * t,
                },
                uv: [
                    previous.uv[0] + (current.uv[0] - previous.uv[0]) * t,
                    previous.uv[1] + (current.uv[1] - previous.uv[1]) * t,
                ],
            });
        }
        if current_inside {
            output.push(current);
        }
    }
    output
}
pub(crate) fn batch_has_geometry(batch: &RenderBatch) -> bool {
    !batch.vertices.is_empty() || !batch.conics.is_empty()
}
pub(crate) fn clip_batch(batch: &mut RenderBatch, plane: &ClipPlane) {
    match batch.topology {
        RenderTopology::Mesh => clip_mesh(batch, plane),
        RenderTopology::Lines | RenderTopology::MeshEdges => {
            let (vertices, colors) =
                clip_line_stream(&batch.vertices, &batch.colors, batch.local_origin, plane);
            batch.vertices = vertices;
            if !batch.colors.is_empty() {
                batch.colors = colors;
            }
        }
        RenderTopology::Conics => clip_conics(batch, plane),
    }
}
#[derive(Clone, Copy)]
pub(crate) struct Vertex {
    position: [f64; 3],
    normal: [f32; 3],
    color: Option<[f32; 3]>,
    uv: Option<[f32; 2]>,
    on_plane: bool,
}
impl Vertex {
    fn local(self, origin: Point3) -> [f32; 3] {
        [
            (self.position[0] - origin.x) as f32,
            (self.position[1] - origin.y) as f32,
            (self.position[2] - origin.z) as f32,
        ]
    }

    fn lerp(a: Vertex, b: Vertex, t: f64) -> Vertex {
        let mix = |x: f64, y: f64| x + (y - x) * t;
        let mix_f32 = |x: [f32; 3], y: [f32; 3]| {
            [
                (f64::from(x[0]) + (f64::from(y[0]) - f64::from(x[0])) * t) as f32,
                (f64::from(x[1]) + (f64::from(y[1]) - f64::from(x[1])) * t) as f32,
                (f64::from(x[2]) + (f64::from(y[2]) - f64::from(x[2])) * t) as f32,
            ]
        };
        Vertex {
            position: [
                mix(a.position[0], b.position[0]),
                mix(a.position[1], b.position[1]),
                mix(a.position[2], b.position[2]),
            ],
            normal: mix_f32(a.normal, b.normal),
            color: match (a.color, b.color) {
                (Some(x), Some(y)) => Some(mix_f32(x, y)),
                _ => None,
            },
            uv: match (a.uv, b.uv) {
                (Some(x), Some(y)) => Some([
                    (f64::from(x[0]) + (f64::from(y[0]) - f64::from(x[0])) * t) as f32,
                    (f64::from(x[1]) + (f64::from(y[1]) - f64::from(x[1])) * t) as f32,
                ]),
                _ => None,
            },
            on_plane: true,
        }
    }
}
pub(crate) fn clip_mesh(batch: &mut RenderBatch, plane: &ClipPlane) {
    let origin = batch.local_origin;
    let vertex = |index: usize| -> Option<Vertex> {
        let position = batch.vertices.get(index)?;
        let normal = batch.normals.get(index).copied().unwrap_or([0.0; 3]);
        Some(Vertex {
            position: [
                f64::from(position[0]) + origin.x,
                f64::from(position[1]) + origin.y,
                f64::from(position[2]) + origin.z,
            ],
            normal,
            color: batch.colors.get(index).copied(),
            uv: batch.uvs.get(index).copied(),
            on_plane: false,
        })
    };
    let triangles: Vec<[usize; 3]> = if batch.indices.is_empty() {
        (0..batch.vertices.len().saturating_sub(2))
            .step_by(3)
            .map(|i| [i, i + 1, i + 2])
            .collect()
    } else {
        batch
            .indices
            .iter()
            .map(|tri| tri.map(|i| i as usize))
            .collect()
    };
    let has_colors = !batch.colors.is_empty();
    let has_uvs = !batch.uvs.is_empty();
    let mut vertices = Vec::new();
    let mut normals = Vec::new();
    let mut colors = Vec::new();
    let mut uvs = Vec::new();
    let mut indices = Vec::new();
    let mut cut_segments: Vec<([f64; 3], [f64; 3])> = Vec::new();
    for tri in triangles {
        let Some(mut polygon) = tri
            .iter()
            .map(|index| vertex(*index))
            .collect::<Option<Vec<_>>>()
        else {
            continue;
        };
        clip_polygon(&mut polygon, plane);
        if polygon.len() < 3 {
            continue;
        }
        for pair in polygon.windows(2) {
            if pair[0].on_plane && pair[1].on_plane {
                cut_segments.push((pair[0].position, pair[1].position));
            }
        }
        if polygon[0].on_plane && polygon[polygon.len() - 1].on_plane {
            cut_segments.push((polygon[polygon.len() - 1].position, polygon[0].position));
        }
        let base = vertices.len() as u32;
        for point in &polygon {
            vertices.push(point.local(origin));
            normals.push(point.normal);
            if has_colors {
                colors.push(point.color.unwrap_or([1.0; 3]));
            }
            if has_uvs {
                uvs.push(point.uv.unwrap_or([0.0; 2]));
            }
        }
        for fan in 1..polygon.len() - 1 {
            indices.push([base, base + fan as u32, base + fan as u32 + 1]);
        }
    }
    let caps = cap_triangles(&cut_segments, plane);
    let cap_normal = [
        plane.normal.x as f32,
        plane.normal.y as f32,
        plane.normal.z as f32,
    ];
    for triangle in &caps {
        let base = vertices.len() as u32;
        for point in triangle {
            vertices.push(local(*point, origin));
            normals.push(cap_normal);
            if has_colors {
                colors.push(batch.color);
            }
            if has_uvs {
                uvs.push([0.0, 0.0]);
            }
        }
        indices.push([base, base + 1, base + 2]);
    }
    let mut edges = clip_line_positions(&batch.edges, origin, plane);
    for (start, end) in &cut_segments {
        edges.push(local(*start, origin));
        edges.push(local(*end, origin));
    }
    batch.vertices = vertices;
    batch.normals = normals;
    batch.colors = colors;
    batch.uvs = uvs;
    batch.indices = indices;
    batch.edges = edges;
}
/// Sutherland–Hodgman against one half-space, marking interpolated vertices.
pub(crate) fn clip_polygon(polygon: &mut Vec<Vertex>, plane: &ClipPlane) {
    let mut output: Vec<Vertex> = Vec::with_capacity(polygon.len() + 1);
    for index in 0..polygon.len() {
        let current = polygon[index];
        let previous = polygon[(index + polygon.len() - 1) % polygon.len()];
        let current_distance = plane.distance(current.position);
        let previous_distance = plane.distance(previous.position);
        let current_inside = current_distance <= 0.0;
        let previous_inside = previous_distance <= 0.0;
        if current_inside != previous_inside {
            let denominator = previous_distance - current_distance;
            let t = if denominator.abs() > 1.0e-12 {
                previous_distance / denominator
            } else {
                0.0
            };
            output.push(Vertex::lerp(previous, current, t));
        }
        if current_inside {
            let mut kept = current;
            kept.on_plane = current_distance.abs() <= 1.0e-9;
            output.push(kept);
        }
    }
    *polygon = output;
}
pub(crate) fn clip_line_stream(
    positions: &[[f32; 3]],
    colors: &[[f32; 3]],
    origin: Point3,
    plane: &ClipPlane,
) -> (Vec<[f32; 3]>, Vec<[f32; 3]>) {
    let mut out = Vec::with_capacity(positions.len());
    let mut out_colors = Vec::with_capacity(colors.len());
    for pair_index in 0..positions.len() / 2 {
        let pair = [positions[pair_index * 2], positions[pair_index * 2 + 1]];
        let color_index = pair_index * 2;
        let color = |index: usize| colors.get(index).copied();
        let start = world(pair[0], origin);
        let end = world(pair[1], origin);
        // A point is encoded as the zero-length pair [p, p]: keep it whole
        // when it is on the kept side and drop it when it is removed. This is
        // the same rule as a degenerate segment, made explicit so a point is
        // never dropped by segment interpolation.
        if pair[0] == pair[1] {
            if plane.distance(start) <= 0.0 {
                out.push(pair[0]);
                out.push(pair[1]);
                if !colors.is_empty() {
                    out_colors.push(color(color_index).unwrap_or([1.0; 3]));
                    out_colors.push(color(color_index + 1).unwrap_or([1.0; 3]));
                }
            }
            continue;
        }
        let ds = plane.distance(start);
        let de = plane.distance(end);
        let start_inside = ds <= 0.0;
        let end_inside = de <= 0.0;
        match (start_inside, end_inside) {
            (false, false) => {}
            (true, true) => {
                out.push(pair[0]);
                out.push(pair[1]);
                if !colors.is_empty() {
                    out_colors.push(color(color_index).unwrap_or([1.0; 3]));
                    out_colors.push(color(color_index + 1).unwrap_or([1.0; 3]));
                }
            }
            _ => {
                let denominator = ds - de;
                let t = if denominator.abs() > 1.0e-12 {
                    ds / denominator
                } else {
                    0.0
                };
                let intersection = lerp_position(start, end, t);
                let inside = if start_inside { pair[0] } else { pair[1] };
                let outside_side = if start_inside { pair[1] } else { pair[0] };
                let cut = local(intersection, origin);
                let (a, b) = if start_inside {
                    (inside, cut)
                } else {
                    (cut, inside)
                };
                out.push(a);
                out.push(b);
                if !colors.is_empty() {
                    let (ca, cb) =
                        color_pair(color(color_index), color(color_index + 1), start_inside, t);
                    out_colors.push(ca);
                    out_colors.push(cb);
                }
                let _ = outside_side;
            }
        }
    }
    (out, out_colors)
}
pub(crate) fn color_pair(
    start: Option<[f32; 3]>,
    end: Option<[f32; 3]>,
    start_inside: bool,
    t: f64,
) -> ([f32; 3], [f32; 3]) {
    let start = start.unwrap_or([1.0; 3]);
    let end = end.unwrap_or([1.0; 3]);
    let mix = |a: [f32; 3], b: [f32; 3], t: f64| {
        [
            (f64::from(a[0]) + (f64::from(b[0]) - f64::from(a[0])) * t) as f32,
            (f64::from(a[1]) + (f64::from(b[1]) - f64::from(a[1])) * t) as f32,
            (f64::from(a[2]) + (f64::from(b[2]) - f64::from(a[2])) * t) as f32,
        ]
    };
    let cut = mix(start, end, t);
    if start_inside {
        (start, cut)
    } else {
        (cut, end)
    }
}
pub(crate) fn clip_line_positions(
    positions: &[[f32; 3]],
    origin: Point3,
    plane: &ClipPlane,
) -> Vec<[f32; 3]> {
    clip_line_stream(positions, &[], origin, plane).0
}
