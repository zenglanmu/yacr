#![allow(unused_imports, unused_macros)]
use super::*;

/// Append one [`MeshVertex`] per vertex of `piece`, in first-use order.
///
/// Positions are stored as the batch-local `f32` value when the batch's origin
/// is the chunk `origin` (exact), and otherwise as `world - origin` reduced in
/// `f64` before narrowing, mirroring [`push_line_instances`]. The colour is the
/// sanitized per-vertex colour multiplied by the sanitized batch tint, so the
/// merged draw's uniform tint can stay opaque white. `entity_flags` carries the
/// batch's renderer pick key and its [`INSTANCE_FLAG_*`] bits.
pub(crate) fn push_mesh_vertices(
    out: &mut Vec<MeshVertex>,
    batch: &cad_scene::RenderBatch,
    piece: &MeshPiece,
    origin: [f64; 3],
    pick_key: u32,
) {
    let normals = geometry::repaired_normals(batch);
    let colors = geometry::repaired_colors(batch);
    let tint = renderer_color(batch.color);
    let flags = batch_instance_flags(batch);
    let o = [
        batch.local_origin.x,
        batch.local_origin.y,
        batch.local_origin.z,
    ];
    let exact = o == origin;
    for &v in &piece.vertex_indices {
        let index = v as usize;
        let position = batch.vertices[index];
        let stored = if exact {
            position
        } else {
            [
                (o[0] + f64::from(position[0]) - origin[0]) as f32,
                (o[1] + f64::from(position[1]) - origin[1]) as f32,
                (o[2] + f64::from(position[2]) - origin[2]) as f32,
            ]
        };
        let vertex_color = colors[index];
        out.push(MeshVertex {
            position: stored,
            normal: normals[index],
            color: [
                tint[0] * vertex_color[0],
                tint[1] * vertex_color[1],
                tint[2] * vertex_color[2],
            ],
            entity_flags: [pick_key, flags],
        });
    }
}
