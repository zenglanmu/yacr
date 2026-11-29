#![allow(unused_imports, unused_macros)]
use super::*;

/// An oblique cube is a **hexagon** with its internal edges and visible
/// perspective - never a square face.
#[test]
pub(crate) fn oblique_cube_renders_as_a_hexagon_with_internal_edges() {
    for tier in [RenderTier::Universal, RenderTier::Accelerated] {
        let Some(image) = render_cube(oblique_camera(), tier) else {
            return;
        };
        let points = shape_points(&image);
        let (x0, y0, x1, y1) = bbox(&points);
        let poly = corner_polygon(&points, 2.0);
        let angles = interior_angles(&poly);
        // The three visible faces, sampled at points strictly inside each one.
        let camera = oblique_camera();
        let front = face_shade(&image, camera, FRONT_FACE_SAMPLE);
        let side = face_shade(&image, camera, SIDE_FACE_SAMPLE);
        let top = face_shade(&image, camera, TOP_FACE_SAMPLE);
        let shades = [front, side, top];
        let edge_pixels = interior_edge_pixels(&image, 2, &shades);
        let upper_width = width_at(&image, (y0, y1), 0.25);
        let lower_width = width_at(&image, (y0, y1), 0.75);
        println!(
            "{tier:?}: shape px={} bbox={}x{} corners={} angles={:?} edge_px={} \
             width_upper={} width_lower={} shades(-Y,+X,+Z)={shades:?}",
            points.len(),
            x1 - x0,
            y1 - y0,
            poly.len(),
            angles
                .iter()
                .map(|a| (a * 10.0).round() / 10.0)
                .collect::<Vec<_>>(),
            edge_pixels,
            upper_width,
            lower_width
        );

        // A tilted cube shows more than one face and a 6-vertex silhouette. A
        // square (the measured defect: one face seen along its normal) has 4.
        assert_eq!(
            poly.len(),
            6,
            "{tier:?}: an oblique cube must project to a 6-vertex hexagon, got {} corners at {poly:?}",
            poly.len()
        );
        // Not a rectangle: the corner cuts of the hexagon are not right angles.
        assert!(
            angles.iter().any(|a| (a - 90.0).abs() > 10.0),
            "{tier:?}: a square would have four ~90 deg corners, got {angles:?}"
        );
        assert!(
            angles.iter().all(|a| (30.0..=170.0).contains(a)),
            "{tier:?}: degenerate silhouette corner angles {angles:?}"
        );

        // All three visible faces must be **distinct**: a solid has to be
        // readable, and one bright face plus two ambient-only slivers (the
        // measured world-fixed-light defect: `255` and `137`, `137`) is not.
        for (i, j) in [(0, 1), (0, 2), (1, 2)] {
            assert!(
                shades[i].abs_diff(shades[j]) >= 2,
                "{tier:?}: faces {i} and {j} are not distinguishable \
                 (-Y/+X/+Z shades {shades:?}); this is the world-fixed-light \
                 collapse the camera-relative key light removes"
            );
        }
        // The key sits above-left of the view axis, so `+Z` (up) is the
        // brightest face - ahead of the `-Y` face the eye is closest to - and
        // `+X` is the darkest of the three here. This pins the actual
        // orientation, not merely "some three values".
        assert!(
            top > front && front > side,
            "{tier:?}: expected +Z > -Y > +X, got +Z={top} -Y={front} +X={side}"
        );

        // The mesh edge overlay must draw the 12 triangles' edges in 3D too.
        // The `+Z` face is split corner to corner, so at least that diagonal is
        // strictly interior.
        assert!(
            edge_pixels > 100,
            "{tier:?}: the 3D frame has no internal mesh-edge pixels ({edge_pixels})"
        );

        // Perspective convergence: the eye is above the cube, so the `+Z` face
        // (which provides the upper part of the silhouette) is 1.2 world units
        // nearer than the `-Z` face (the lower part) and must project wider. A
        // parallel projection would make the two scanlines equal - the top-down
        // control below shows exactly that.
        assert!(
            (upper_width as f64) > (lower_width as f64) * 1.03,
            "{tier:?}: no measurable perspective convergence \
             (upper/nearer {upper_width} px, lower/farther {lower_width} px)"
        );
    }
}
/// The key light is **camera-relative**, not a world constant: orbiting the same
/// cube to a second azimuth must re-assign which face is brightest.
///
/// The key is offset from the view axis (mostly *above* it), so `+Z` stays the
/// brightest of the three faces at both azimuths; the swap is measured between
/// the two side faces: at azimuth 27 deg the eye is nearest `-Y`, so `-Y` is much
/// brighter than `+X`, while at 62 deg the light has followed the camera round to
/// `+X` and `+X` is the brighter of the two. A fixed world light cannot produce
/// that swap, and neither can a per-face tint chosen in Rust: the shade is
/// computed in the shader from the frame's camera.
#[test]
pub(crate) fn oblique_cube_shading_follows_the_camera() {
    const FIRST_AZIMUTH: f64 = 27.0;
    const SECOND_AZIMUTH: f64 = 62.0;
    const ELEVATION: f64 = 32.0;
    for tier in [RenderTier::Universal, RenderTier::Accelerated] {
        let Some(first) = render_cube(oblique_camera_at(FIRST_AZIMUTH, ELEVATION), tier) else {
            return;
        };
        let Some(second) = render_cube(oblique_camera_at(SECOND_AZIMUTH, ELEVATION), tier) else {
            return;
        };
        let camera_a = oblique_camera_at(FIRST_AZIMUTH, ELEVATION);
        let camera_b = oblique_camera_at(SECOND_AZIMUTH, ELEVATION);
        let a = [
            face_shade(&first, camera_a, FRONT_FACE_SAMPLE),
            face_shade(&first, camera_a, SIDE_FACE_SAMPLE),
            face_shade(&first, camera_a, TOP_FACE_SAMPLE),
        ];
        let b = [
            face_shade(&second, camera_b, FRONT_FACE_SAMPLE),
            face_shade(&second, camera_b, SIDE_FACE_SAMPLE),
            face_shade(&second, camera_b, TOP_FACE_SAMPLE),
        ];
        println!(
            "{tier:?}: -Y/+X/+Z shades at {FIRST_AZIMUTH} deg {a:?}, at {SECOND_AZIMUTH} deg {b:?}"
        );

        // Both frames still show three distinguishable faces.
        for shades in [a, b] {
            for (i, j) in [(0, 1), (0, 2), (1, 2)] {
                assert!(
                    shades[i].abs_diff(shades[j]) >= 2,
                    "{tier:?}: faces {i} and {j} collapsed in {shades:?}"
                );
            }
        }
        // First azimuth: `-Y` is far brighter than `+X`. Second: `+X` is the
        // brighter of the two, so the assignment swapped. The eye moved toward
        // `+X`, so the light did too.
        assert!(
            a[0] > a[1] + 5,
            "{tier:?}: at {FIRST_AZIMUTH} deg the -Y face ({} ) must be well \
             brighter than +X ({}), got {a:?}",
            a[0],
            a[1]
        );
        assert!(
            b[1] > b[0] + 5,
            "{tier:?}: at {SECOND_AZIMUTH} deg the light must have followed the \
             camera to +X: expected +X ({}) well above -Y ({}), got {b:?}",
            b[1],
            b[0]
        );
    }
}
/// The **isometric** view - the commonest 3D view, and the one a pure
/// camera-relative headlight broke: its view axis is equally inclined to `+X`,
/// `+Y` and `+Z`, so all three faces shaded identically (`215`, `215`, `215`).
///
/// The key light is offset from the view axis, so the three visible faces must
/// come out three distinct values. The bottom of the test also requires the
/// silhouette to still be the six-cornered hexagon of a tilted cube, so a
/// "distinct shades" reading cannot be satisfied by a degenerate frame.
#[test]
pub(crate) fn isometric_cube_separates_all_three_faces() {
    for tier in [RenderTier::Universal, RenderTier::Accelerated] {
        let Some(image) = render_cube(isometric_camera(), tier) else {
            return;
        };
        let camera = isometric_camera();
        let side = face_shade(&image, camera, ISO_X_SAMPLE);
        let front = face_shade(&image, camera, ISO_Y_SAMPLE);
        let top = face_shade(&image, camera, ISO_Z_SAMPLE);
        let shades = [side, front, top];
        println!("{tier:?}: isometric +X/+Y/+Z shades {shades:?}");
        for (i, j) in [(0, 1), (0, 2), (1, 2)] {
            assert!(
                shades[i].abs_diff(shades[j]) >= 2,
                "{tier:?}: isometric faces {i} and {j} are within one shade \
                 (+X/+Y/+Z {shades:?}); a symmetric view must still separate, \
                 which is exactly what a pure headlight cannot do"
            );
        }
        // The key is above-left of the view axis: `+Z` is the brightest face and
        // `+X` is the brighter of the two vertical faces.
        assert!(
            top > side && side > front,
            "{tier:?}: expected +Z > +X > +Y for an above-left key, got \
             +Z={top} +X={side} +Y={front}"
        );
        let poly = corner_polygon(&shape_points(&image), 2.0);
        assert_eq!(
            poly.len(),
            6,
            "{tier:?}: an isometric cube must project to a 6-vertex hexagon, \
             got {} corners at {poly:?}",
            poly.len()
        );
    }
}
/// Non-vacuous control: the *same* cube looked at along `-Z` is a square with
/// four corners, so the hexagon assertions above can actually fail.
#[test]
pub(crate) fn top_down_cube_is_a_square_control() {
    for tier in [RenderTier::Universal, RenderTier::Accelerated] {
        let Some(image) = render_cube(top_down_camera(), tier) else {
            return;
        };
        let points = shape_points(&image);
        let (x0, y0, x1, y1) = bbox(&points);
        let poly = corner_polygon(&points, 2.0);
        let upper_width = width_at(&image, (y0, y1), 0.25);
        let lower_width = width_at(&image, (y0, y1), 0.75);
        println!(
            "{tier:?}: control shape px={} bbox={}x{} corners={} width_upper={} width_lower={}",
            points.len(),
            x1 - x0,
            y1 - y0,
            poly.len(),
            upper_width,
            lower_width
        );
        assert_eq!(
            poly.len(),
            4,
            "{tier:?}: the plan view of a cube must be a square, got {} corners at {poly:?}",
            poly.len()
        );
        assert_eq!(
            upper_width, lower_width,
            "{tier:?}: the control must be an unbiased (non-converging) square"
        );
        // The top-down view looks along `-Z`, and the key light is the view
        // axis offset above-left, so the visible `+Z` face is no longer exactly
        // `255` - it is `250` (dot ~0.94) instead of a head-on `1.0`. It must
        // still be clearly the brightest face of the solid: the ambient floor
        // for a face pointing away is `137`, and the four side faces are unseen.
        let face = face_shade(&image, top_down_camera(), TOP_FACE_SAMPLE);
        assert_eq!(
            face, 250,
            "{tier:?}: a top-down 3D view must show the +Z face lit by the \
             above-left key (measured 250), got {face}"
        );
        assert!(
            face > 240,
            "{tier:?}: the +Z face must stay clearly the brightest, got {face}"
        );
    }
}
