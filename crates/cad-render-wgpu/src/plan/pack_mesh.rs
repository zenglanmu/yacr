#![allow(unused_imports, unused_macros)]
use super::*;

#[cfg(test)]
mod tangent_frame_tests {
    //! Contracts for the *robustness* rules of [`generate_tangents`]: a
    //! UV-degenerate triangle is skipped instead of costing the batch its frame,
    //! a cancelled accumulation falls back to a real triangle tangent, and a
    //! frame with no usable gradient at all is still refused (never invented).

    use super::*;

    type Streams = (Vec<[f32; 3]>, Vec<[f32; 3]>, Vec<[f32; 2]>, Vec<[u32; 3]>);

    /// Unit quad in the XY plane, `+Z` normals, full `[0,1]²` UV square.
    fn quad() -> Streams {
        (
            vec![
                [-1.0, -1.0, 0.0],
                [1.0, -1.0, 0.0],
                [1.0, 1.0, 0.0],
                [-1.0, 1.0, 0.0],
            ],
            vec![[0.0, 0.0, 1.0]; 4],
            vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
            vec![[0, 1, 2], [0, 2, 3]],
        )
    }

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-5
    }

    fn assert_frames_are_orthonormal(tangents: &[[f32; 4]], normals: &[[f32; 3]]) {
        for (tangent, normal) in tangents.iter().zip(normals) {
            let length = tangent_length([tangent[0], tangent[1], tangent[2]]);
            assert!(close(length, 1.0), "tangent must be unit: {tangent:?}");
            let dot = tangent_dot([tangent[0], tangent[1], tangent[2]], *normal);
            assert!(dot.abs() < 1e-4, "tangent must be ⟂ normal: {tangent:?}");
            assert!(tangent[3] == 1.0 || tangent[3] == -1.0);
        }
    }

    #[test]
    fn a_degenerate_uv_triangle_is_skipped_and_its_vertex_inherits_the_coincident_frame() {
        let (vertices, normals, uvs, indices) = quad();
        let control = generate_tangents(&vertices, &normals, &uvs, &indices)
            .expect("the control quad has a frame");

        // Append one vertex at the *same* position as vertex 0 with vertex 0's
        // UV, so triangle `[4, 0, 1]` has two identical UVs: zero UV area, no
        // gradient. It must not cost the batch its frame.
        let mut vertices = vertices;
        let mut normals = normals;
        let mut uvs = uvs;
        let mut indices = indices;
        vertices.push(vertices[0]);
        normals.push(normals[0]);
        uvs.push(uvs[0]);
        indices.push([4, 0, 1]);
        let tangents = generate_tangents(&vertices, &normals, &uvs, &indices)
            .expect("one UV-degenerate triangle must not disable the whole frame");
        assert_eq!(tangents.len(), vertices.len());
        // The valid triangles' frames are bit-for-bit the control's.
        for (index, (with, without)) in tangents.iter().zip(&control).enumerate().take(4) {
            assert_eq!(with, without, "vertex {index} must be unaffected");
        }
        // The duplicate vertex inherits the coincident vertex's real tangent.
        assert!(close(tangents[4][0], 1.0), "{:?}", tangents[4]);
        assert_eq!(tangents[4][3], 1.0);
        assert_frames_are_orthonormal(&tangents, &normals);
    }

    #[test]
    fn a_cancelled_accumulation_falls_back_to_a_real_triangle_tangent() {
        // Vertex 0 belongs to two triangles whose UV gradients point at +X and
        // -X with equal magnitude, so the area-weighted sum cancels exactly.
        let vertices = vec![
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [-1.0, 0.0, 0.0],
            [0.0, -1.0, 0.0],
        ];
        let normals = vec![[0.0, 0.0, 1.0]; 5];
        let uvs = vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 0.0], [0.0, 1.0]];
        let indices = vec![[0, 1, 2], [0, 3, 4]];
        let tangents = generate_tangents(&vertices, &normals, &uvs, &indices)
            .expect("a cancellation must fall back, not disable the frame");
        // The fallback is the strongest *real* triangle tangent (+X), not an
        // arbitrary direction in the tangent plane.
        assert!(close(tangents[0][0].abs(), 1.0), "{:?}", tangents[0]);
        assert!(close(tangents[0][1], 0.0), "{:?}", tangents[0]);
        assert_frames_are_orthonormal(&tangents, &normals);
    }

    #[test]
    fn a_frame_with_no_usable_gradient_is_still_refused() {
        let (vertices, normals, uvs, indices) = quad();
        // Every triangle UV-degenerate and every position distinct: nothing to
        // derive and nobody to inherit from.
        assert!(generate_tangents(&vertices, &normals, &[[0.5, 0.5]; 4], &indices).is_none());
        // Structural mismatches are refused, never repaired.
        assert!(generate_tangents(&vertices, &normals, &uvs, &[]).is_none());
        assert!(generate_tangents(&vertices, &normals, &uvs[..3], &indices).is_none());
        assert!(generate_tangents(&vertices, &normals, &uvs, &[[0, 1, 9]]).is_none());
        let mut zero_normals = normals.clone();
        zero_normals[0] = [0.0, 0.0, 0.0];
        assert!(generate_tangents(&vertices, &zero_normals, &uvs, &indices).is_none());
    }
}
mod mesh_vertex_stride;
mod position_only_layout;
mod push_mesh_vertices;
pub(crate) use mesh_vertex_stride::{
    build_mesh_chunks, mesh_batch_is_mergeable, mesh_lod_eligible, mesh_merged_layout, mesh_pieces,
    mesh_vertex_bytes, piece_world_aabb, MeshChunkBuilder, MeshChunkData, MeshPiece, MeshRun,
    MeshVertex, MAX_VERTICES_PER_MESH_STREAM, MESH_VERTEX_STRIDE,
};
pub(crate) use position_only_layout::{
    generate_tangents, mesh_color_layout, mesh_normal_layout, mesh_tangent_layout, mesh_uv_layout,
    mesh_vertex_layout, orthogonal_length, pack_tangents, pack_uvs, position_bits,
    position_only_layout, tangent_cross, tangent_dot, tangent_frame, tangent_length, tangent_unit,
    uv_area_floor, NORMAL_LENGTH_EPSILON, TANGENT_CANCEL_RATIO, TANGENT_PARALLEL_RATIO,
    UV_AREA_RELATIVE_EPSILON, UV_SLIVER_SINE,
};
pub(crate) use push_mesh_vertices::push_mesh_vertices;
