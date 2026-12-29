//! An **oblique** 3D view of a closed solid must show a cube, not one square
//! face - and its faces must be *distinguishable* from each other.
//!
//! Regression 1 (measured on the live host): a tessellated `[-1, 1]³` ACIS cube
//! was switched to the 3D view and orbited with a primary drag, and the CAD grab
//! came back as a **rotated square**: uniform white, no internal edges, no
//! perspective. The camera defect was in `cad_app::Camera::orbit` (an
//! incremental drag cancelled its own pitch, leaving the eye a few milliradians
//! off `+Z`, so the `+Z` face filled the frame). These tests fence the *renderer*
//! half: with an explicitly oblique `Camera3d` the 12-triangle cube must project
//! to a six-vertex silhouette, keep its mesh edge overlay, and show measurable
//! perspective convergence. The top-down control below is the non-vacuous
//! reference: the same measurements report a four-cornered square there.
//!
//! Regression 2 (measured on a real oblique frame): the mesh shader shaded with
//! a **world-fixed** light, so `diffuse == n.z` and every non-horizontal face
//! collapsed to the same ambient-only value (`sRGB(0.25) == 137`): a 3-face cube
//! read as one bright quad plus two identical slivers. The shading is now a
//! camera-relative key light in 3D, and the tests below require three distinct
//! flat face shades and require the *assignment* to follow a second azimuth, so
//! a constant light (or a Rust-side per-face tint) cannot pass.
//!
//! Regression 3 (measured on a live **isometric** frame): a pure camera-relative
//! headlight (`light = normalize(eye - target)`) is equally inclined to the three
//! faces an isometric view shows, so `n.L` was *identical* for `+X`, `+Y` and
//! `+Z` - all three faces rendered at exactly `(215, 215, 215)` and only the
//! white edge strokes separated them. The light is therefore a key light offset
//! from the view axis along the camera's own right/up basis (see
//! `Camera3d::headlight`), and `isometric_cube_separates_all_three_faces` fails
//! if the three shades ever collapse again.

#![allow(unused_imports, unused_macros)]
use super::*;

use solid_fill::acis_cube;

use cad_render_wgpu::headless::RgbaImage;
use cad_render_wgpu::RenderTier;

mod light_background_solid;
mod oblique_cube_renders_as_a_hexagon_with_internal;
mod size;
pub(crate) use oblique_cube_renders_as_a_hexagon_with_internal::{
    isometric_cube_separates_all_three_faces,
    oblique_cube_renders_as_a_hexagon_with_internal_edges, oblique_cube_shading_follows_the_camera,
    top_down_cube_is_a_square_control,
};
pub(crate) use size::{
    bbox, corner_polygon, face_shade, hull, interior_angles, interior_edge_pixels, is_shape,
    isometric_camera, line_distance, lum, oblique_camera, oblique_camera_at, project, render_cube,
    render_cube_on, shape_points, top_down_camera, width_at, FRONT_FACE_SAMPLE, ISO_X_SAMPLE,
    ISO_Y_SAMPLE, ISO_Z_SAMPLE, SIDE_FACE_SAMPLE, SIZE, TOP_FACE_SAMPLE,
};
