//! CPU section-plane clipping for scene batches.
//!
//! A [`ClipPlane`] keeps the half-space `dot(normal, p - origin) <= 0` (the
//! "below" side) and removes geometry above it. The pass is deliberately at the
//! batch boundary so every topology the scene can emit is handled once:
//!
//! * triangle meshes are clipped per triangle and re-triangulated as a fan;
//!   positions, normals, gradient colours and UVs are linearly interpolated;
//! * line lists, mesh-edge streams and arc segments are clipped per segment;
//! * SDF conics are tessellated into lines **only while a section is active**
//!   (the renderer cannot clip an analytic arc), then clipped like any segment;
//! * the cut boundary is appended to a mesh's `edges` stream, so the section
//!   reads as a cut even though the face is not capped.
//!
//! Images, wipeout masks and the cut-face fill are not part of this pass; those
//! are explicit boundaries, not silent approximations.

#![allow(unused_imports, unused_macros)]
use std::sync::Arc;

use cad_domain::Point3;
use cad_representation::ImageVertex;

use super::{ImageBatch, RenderBatch, RenderTopology, SceneDelta};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::LinetypePattern;

    fn origin() -> Point3 {
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        }
    }

    fn batch(topology: RenderTopology, vertices: Vec<[f32; 3]>) -> RenderBatch {
        let normals = if topology == RenderTopology::Mesh {
            vec![[0.0, 0.0, 1.0]; vertices.len()]
        } else {
            Vec::new()
        };
        let indices = if topology == RenderTopology::Mesh {
            (0..vertices.len() / 3)
                .map(|i| [(i * 3) as u32, (i * 3 + 1) as u32, (i * 3 + 2) as u32])
                .collect()
        } else {
            Vec::new()
        };
        RenderBatch {
            local_origin: origin(),
            topology,
            vertices,
            normals,
            colors: Vec::new(),
            uvs: Vec::new(),
            texture: None,
            pbr: None,
            indices,
            edges: Vec::new(),
            conics: Vec::new(),
            mirrored: false,
            alpha: 1.0,
            color: [1.0, 1.0, 1.0],
            color_unresolved: false,
            lineweight: 0.0,
            lineweight_unresolved: false,
            linetype: LinetypePattern::continuous(),
            linetype_unresolved: false,
            sources: Vec::new(),
            draw_order: 0,
            text_glyph: false,
        }
    }

    fn z_plane(z: f64) -> ClipPlane {
        ClipPlane::new(
            Point3 { x: 0.0, y: 0.0, z },
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
        )
        .expect("unit normal")
    }

    #[test]
    fn a_triangle_crossing_the_plane_is_cut_and_its_boundary_recorded() {
        let mut batch = batch(
            RenderTopology::Mesh,
            vec![[0.0, 0.0, -1.0], [1.0, 0.0, -1.0], [0.0, 1.0, 1.0]],
        );
        clip_batch(&mut batch, &z_plane(0.0));
        assert_eq!(
            batch.indices.len(),
            2,
            "the cut quad fans into two triangles"
        );
        assert_eq!(batch.vertices.len(), 4);
        assert_eq!(batch.edges.len(), 2, "the cut segment is drawn");
        assert!(batch.vertices.iter().all(|point| point[2] <= 1.0e-6));
    }

    #[test]
    fn a_segment_crossing_the_plane_keeps_only_the_below_part() {
        let mut batch = batch(
            RenderTopology::Lines,
            vec![[0.0, 0.0, -2.0], [0.0, 0.0, 2.0]],
        );
        clip_batch(&mut batch, &z_plane(0.0));
        assert_eq!(batch.vertices.len(), 2);
        assert!((batch.vertices[1][2]).abs() < 1.0e-6);
    }

    #[test]
    fn a_fully_removed_batch_is_dropped() {
        let mut delta = SceneDelta {
            stamp: cad_domain::TaskStamp::new(cad_domain::DocumentId(1), 0),
            added: vec![batch(
                RenderTopology::Lines,
                vec![[0.0, 0.0, 1.0], [1.0, 0.0, 2.0]],
            )],
            images: Vec::new(),
            masks: Vec::new(),
        };
        clip_delta(&mut delta, &z_plane(0.0));
        assert!(delta.added.is_empty());
    }

    #[test]
    fn a_conic_is_tessellated_only_when_a_section_is_active() {
        let mut batch = batch(RenderTopology::Conics, Vec::new());
        batch.conics.push(crate::RenderConic {
            center: origin(),
            major: Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
            minor: Point3 {
                x: 0.0,
                y: 1.0,
                z: 0.0,
            },
            start: 0.0,
            sweep: std::f64::consts::TAU,
            full: true,
        });
        clip_batch(&mut batch, &z_plane(0.5));
        assert_eq!(batch.topology, RenderTopology::Lines);
        assert!(batch.conics.is_empty());
        assert!(!batch.vertices.is_empty());
        assert!(batch.vertices.iter().all(|point| point[2] <= 1.0e-6));
    }

    #[test]
    fn a_closed_box_gets_a_triangulated_cut_cap() {
        let vertices = vec![
            [-1.0, -1.0, -1.0],
            [1.0, -1.0, -1.0],
            [1.0, 1.0, -1.0],
            [-1.0, 1.0, -1.0],
            [-1.0, -1.0, 1.0],
            [1.0, -1.0, 1.0],
            [1.0, 1.0, 1.0],
            [-1.0, 1.0, 1.0],
        ];
        let mut batch = batch(RenderTopology::Mesh, vertices);
        batch.indices = vec![
            [0, 2, 1],
            [0, 3, 2],
            [4, 5, 6],
            [4, 6, 7],
            [0, 1, 5],
            [0, 5, 4],
            [1, 2, 6],
            [1, 6, 5],
            [2, 3, 7],
            [2, 7, 6],
            [3, 0, 4],
            [3, 4, 7],
        ];
        clip_batch(&mut batch, &z_plane(0.0));
        let mut cap_area = 0.0;
        for triangle in &batch.indices {
            let points: Vec<[f32; 3]> = triangle
                .iter()
                .map(|index| batch.vertices[*index as usize])
                .collect();
            if points.iter().all(|point| point[2].abs() < 1.0e-6) {
                let a = [points[1][0] - points[0][0], points[1][1] - points[0][1]];
                let b = [points[2][0] - points[0][0], points[2][1] - points[0][1]];
                cap_area += (a[0] * b[1] - a[1] * b[0]).abs() * 0.5;
            }
        }
        assert!(
            (cap_area - 4.0).abs() < 1.0e-6,
            "the 2x2 cut cap must be 4 square units, got {cap_area}"
        );
        assert!(batch.vertices.iter().all(|point| point[2] <= 1.0e-6));
    }
    #[test]
    fn an_image_quad_is_clipped_with_its_uvs_interpolated() {
        let image = ImageBatch {
            resource: cad_resources::ResourceKey::sanitize("test.png"),
            transform: cad_domain::Transform3::from_basis(
                Point3 {
                    x: 1.0,
                    y: 0.0,
                    z: 0.0,
                },
                Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 2.0,
                },
                Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: -1.0,
                },
            ),
            clip: None,
            alpha: 1.0,
            draw_order: 0,
            sources: Vec::new(),
            adjust: cad_domain::ImageAdjust::default(),
        };
        let mut delta = SceneDelta {
            stamp: cad_domain::TaskStamp::new(cad_domain::DocumentId(1), 0),
            added: Vec::new(),
            images: vec![image],
            masks: Vec::new(),
        };
        clip_delta(&mut delta, &z_plane(0.0));
        let clip = delta.images[0]
            .clip
            .as_ref()
            .expect("the quad gained a clip");
        assert!(clip.len() >= 3);
        assert!(clip.iter().all(|vertex| vertex.position.z <= 1.0e-6));
        assert!(
            clip.iter()
                .any(|vertex| (vertex.uv[1] - 0.5).abs() < 1.0e-6),
            "the cut edge interpolates v=0.5"
        );
    }

    #[test]
    fn a_fully_cut_away_image_is_dropped() {
        let image = ImageBatch {
            resource: cad_resources::ResourceKey::sanitize("test.png"),
            transform: cad_domain::Transform3::from_basis(
                Point3 {
                    x: 1.0,
                    y: 0.0,
                    z: 0.0,
                },
                Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 2.0,
                },
                Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 1.0,
                },
            ),
            clip: None,
            alpha: 1.0,
            draw_order: 0,
            sources: Vec::new(),
            adjust: cad_domain::ImageAdjust::default(),
        };
        let mut delta = SceneDelta {
            stamp: cad_domain::TaskStamp::new(cad_domain::DocumentId(1), 0),
            added: Vec::new(),
            images: vec![image],
            masks: Vec::new(),
        };
        clip_delta(&mut delta, &z_plane(0.0));
        assert!(delta.images.is_empty());
    }
}
mod clip_conics;
mod clip_plane;
pub(crate) use clip_conics::{
    cap_triangles, clip_conics, cross, cross2, ear_clip, edge_key, lerp_position, local, normalize,
    plane_basis, point_in_triangle, polygon_contains, signed_area, world,
};
pub(crate) use clip_plane::{
    batch_has_geometry, clip_batch, clip_image, clip_image_polygon, clip_line_positions,
    clip_line_stream, clip_mesh, clip_polygon, color_pair, Vertex,
};
pub use clip_plane::{clip_delta, ClipPlane};
