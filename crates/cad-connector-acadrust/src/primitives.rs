//! Conversions for the remaining drawable primitive entity kinds.
//!
//! Each function returns neutral [`SemanticGeometry`] plus an honest
//! [`Completeness`]. Kinds with no analytic display path (shapes, mline,
//! multileader, table, tolerance, raster reference) stay out of this module and
//! remain explicit `Partial` at the call site.

#![allow(unused_imports, unused_macros)]
use super::*;

#[cfg(test)]
mod tests {
    use super::*;

    fn point(x: f64, y: f64) -> Point3 {
        Point3 { x, y, z: 0.0 }
    }

    #[test]
    fn quad_face_fans_into_two_triangles_and_degenerate_faces_are_dropped() {
        let vertices = vec![
            point(0.0, 0.0),
            point(1.0, 0.0),
            point(1.0, 1.0),
            point(0.0, 1.0),
        ];
        let geometry = triangle_mesh(
            vertices.clone(),
            &[vec![0, 1, 2, 3], vec![0, 1], vec![0, 1, 9]],
        );
        let SemanticGeometry::Mesh(mesh) = geometry else {
            panic!("expected a mesh");
        };
        assert_eq!(mesh.triangles.len(), 2, "{:?}", mesh.triangles);
    }

    #[test]
    fn polyface_indices_are_one_based_and_tolerate_negative_edges() {
        assert_eq!(polyface_index(1, 3), Some(0));
        assert_eq!(polyface_index(-3, 3), Some(2));
        assert_eq!(polyface_index(0, 3), None);
        assert_eq!(polyface_index(4, 3), None);
    }
}
mod light_semantics;
mod polyline_semantics;
mod profile_extremes;
mod tolerance_import;
pub(crate) use light_semantics::light_semantics;
pub(crate) use polyline_semantics::{
    mline_directions, polyface_index, polyface_mesh_semantics, polygon_mesh_semantics,
    polyline_semantics, raster_image_semantics, subd_mesh_semantics, tolerance_frame,
    triangle_mesh, viewport_frame_semantics, viewport_semantics, wipeout_semantics,
    POLYFACE_MESH_UNMODELLED, POLYGON_MESH_UNMODELLED, SUBD_MESH_UNMODELLED,
};
pub(crate) use profile_extremes::{
    mline_arc_cap, mline_geometry, ole2frame_semantics, profile_extremes, section_symbol_semantics,
    underlay_semantics, view_border_semantics,
};
pub(crate) use tolerance_import::gdt_tolerance_build;
