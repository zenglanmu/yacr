//! Near-white solids on a **light** background must shade consistently.
//!
//! Regression (real Linux Wayland + Vulkan Quadro P620 screenshots): a default
//! white BIM solid on the white canvas showed a **pure black top face** with
//! near-white sides. The mesh shader flipped the post-lighting colour, so only
//! the fully lit top face crossed the near-white threshold and turned black
//! while the sides stayed light. The solid mesh shaders now remap a near-white
//! *base* colour to a dark neutral value before lighting, so every facet keeps
//! its diffuse shading and none reads as black or as the background.

#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
fn near_white_solid_on_a_light_background_shades_every_face() {
    for tier in [RenderTier::Universal, RenderTier::Accelerated] {
        let Some(image) = render_cube_on(oblique_camera(), tier, [1.0, 1.0, 1.0, 1.0]) else {
            return;
        };
        let camera = oblique_camera();
        let front = face_shade(&image, camera, FRONT_FACE_SAMPLE);
        let side = face_shade(&image, camera, SIDE_FACE_SAMPLE);
        let top = face_shade(&image, camera, TOP_FACE_SAMPLE);
        let shades = [front, side, top];
        println!("{tier:?}: light-background shades(-Y,+X,+Z)={shades:?}");

        // The old post-lighting flip turned the fully lit +Z face black; no face
        // may collapse to black, and none may wash out into the white canvas.
        for (i, shade) in shades.iter().enumerate() {
            assert!(
                *shade >= 20,
                "{tier:?}: face {i} collapsed to near-black on a light background \
                 (-Y/+X/+Z shades {shades:?})"
            );
            assert!(
                *shade <= 200,
                "{tier:?}: face {i} washed out into the light background \
                 (-Y/+X/+Z shades {shades:?})"
            );
        }
        // Diffuse shading must survive the remap: the faces stay distinct and
        // keep the same +Z > -Y > +X order the dark frame has.
        for (i, j) in [(0, 1), (0, 2), (1, 2)] {
            assert!(
                shades[i].abs_diff(shades[j]) >= 2,
                "{tier:?}: faces {i} and {j} collapsed on a light background \
                 (-Y/+X/+Z shades {shades:?})"
            );
        }
        assert!(
            top > front && front > side,
            "{tier:?}: expected +Z > -Y > +X on a light background, got \
             +Z={top} -Y={front} +X={side}"
        );
    }
}
