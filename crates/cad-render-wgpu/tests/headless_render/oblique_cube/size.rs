#![allow(unused_imports, unused_macros)]
use super::*;

/// Side of the rendered target, in pixels.
pub(crate) const SIZE: u32 = 256;
/// An **asymmetric** oblique camera: azimuth `27°` from `-Y` toward `+X`,
/// elevation `32°` above the horizon, so the three visible faces (`+Z`, `-Y`,
/// `+X`) receive three *different* amounts of light.
pub(crate) fn oblique_camera() -> Camera3d {
    oblique_camera_at(27.0, 32.0)
}
/// The oblique camera at an explicit azimuth/elevation, at a fixed distance.
///
/// Azimuth is measured from the `-Y` axis toward `+X`; elevation raises the eye
/// toward `+Z`. World `+Z` stays the screen up vector.
pub(crate) fn oblique_camera_at(azimuth_degrees: f64, elevation_degrees: f64) -> Camera3d {
    let azimuth = azimuth_degrees.to_radians();
    let elevation = elevation_degrees.to_radians();
    let distance = 5.0;
    Camera3d {
        eye: Point3 {
            x: distance * azimuth.sin() * elevation.cos(),
            y: -distance * azimuth.cos() * elevation.cos(),
            z: distance * elevation.sin(),
        },
        target: Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        up: Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
        fov_y: std::f64::consts::FRAC_PI_4,
        near: 0.1,
        far: 100.0,
    }
}
/// Sample point strictly inside the `-Y` face, away from its triangulation
/// diagonal (`z == x`) and from the cube edges, so the pixel is flat fill.
pub(crate) const FRONT_FACE_SAMPLE: [f64; 3] = [0.5, -1.0, -0.5];
/// Sample point strictly inside the `+X` face (same rule as above).
pub(crate) const SIDE_FACE_SAMPLE: [f64; 3] = [1.0, 0.5, -0.5];
/// Sample point strictly inside the `+Z` face (same rule as above).
pub(crate) const TOP_FACE_SAMPLE: [f64; 3] = [0.55, 0.05, 1.0];
/// The control: the same distance and field of view looking straight down `-Z`
/// (the plan orientation). This must still be a square - if it were not, the
/// "hexagon" measurement below would prove nothing.
pub(crate) fn top_down_camera() -> Camera3d {
    Camera3d {
        eye: Point3 {
            x: 0.0,
            y: 0.0,
            z: 5.0,
        },
        target: Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        up: Point3 {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        },
        fov_y: std::f64::consts::FRAC_PI_4,
        near: 0.1,
        far: 100.0,
    }
}
/// A standard **isometric** camera: the view direction is `normalize(1, 1, 1)`
/// toward the target and world `+Z` is screen up. Its view axis is equally
/// inclined to the three faces it shows, which is exactly the symmetric case a
/// pure headlight shades identically (measured on the live host: `+X`, `+Y` and
/// `+Z` all at `215`).
pub(crate) fn isometric_camera() -> Camera3d {
    let axis = 5.0 / 3.0f64.sqrt();
    Camera3d {
        eye: Point3 {
            x: axis,
            y: axis,
            z: axis,
        },
        target: Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        up: Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
        fov_y: std::f64::consts::FRAC_PI_4,
        near: 0.1,
        far: 100.0,
    }
}
/// Sample points strictly inside the isometric view's three visible faces. Each
/// avoids its face's triangulation diagonal (`+X`: `y == z`, `+Y`: `x == -z`,
/// `+Z`: `y == x`) and stays half a unit away from the cube's edges.
pub(crate) const ISO_X_SAMPLE: [f64; 3] = [1.0, 0.5, -0.5];
pub(crate) const ISO_Y_SAMPLE: [f64; 3] = [0.5, 1.0, 0.5];
pub(crate) const ISO_Z_SAMPLE: [f64; 3] = [0.55, 0.05, 1.0];
pub(crate) fn lum(image: &RgbaImage, x: u32, y: u32) -> u8 {
    image.pixel(x, y)[0]
}
/// The pixel `point` (world space) projects to, using the *same* view-projection
/// the renderer used. wgpu's viewport maps clip `+Y` to the top of the image.
pub(crate) fn project(camera: Camera3d, point: [f64; 3]) -> (u32, u32) {
    let vp = camera
        .view_projection(1.0)
        .expect("the test camera must have a usable projection");
    let mut clip = [0.0f64; 4];
    for (row, value) in clip.iter_mut().enumerate() {
        *value = (0..4)
            .map(|col| f64::from(vp[col][row]) * if col == 3 { 1.0 } else { point[col] })
            .sum();
    }
    let ndc_x = clip[0] / clip[3];
    let ndc_y = clip[1] / clip[3];
    let x = ((ndc_x + 1.0) * 0.5 * f64::from(SIZE)).round() as i64;
    let y = ((1.0 - ndc_y) * 0.5 * f64::from(SIZE)).round() as i64;
    (
        x.clamp(0, i64::from(SIZE) - 1) as u32,
        y.clamp(0, i64::from(SIZE) - 1) as u32,
    )
}
/// The flat shade of the face containing `sample`, read from the rendered frame.
pub(crate) fn face_shade(image: &RgbaImage, camera: Camera3d, sample: [f64; 3]) -> u8 {
    let (x, y) = project(camera, sample);
    lum(image, x, y)
}
pub(crate) fn is_shape(image: &RgbaImage, x: u32, y: u32) -> bool {
    lum(image, x, y) > 8
}
/// Every pixel of the shape (anything above the black clear colour).
pub(crate) fn shape_points(image: &RgbaImage) -> Vec<[f64; 2]> {
    let mut out = Vec::new();
    for y in 0..image.height {
        for x in 0..image.width {
            if is_shape(image, x, y) {
                out.push([f64::from(x), f64::from(y)]);
            }
        }
    }
    out
}
/// Monotone-chain convex hull (strictly convex: collinear points are dropped).
pub(crate) fn hull(points: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let mut p: Vec<[f64; 2]> = points.to_vec();
    p.sort_by(|a, b| {
        a[0].partial_cmp(&b[0])
            .unwrap()
            .then(a[1].partial_cmp(&b[1]).unwrap())
    });
    p.dedup();
    if p.len() < 3 {
        return p;
    }
    let cross = |o: [f64; 2], a: [f64; 2], b: [f64; 2]| {
        (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
    };
    let mut lower: Vec<[f64; 2]> = Vec::new();
    for &q in &p {
        while lower.len() >= 2 && cross(lower[lower.len() - 2], lower[lower.len() - 1], q) <= 0.0 {
            lower.pop();
        }
        lower.push(q);
    }
    let mut upper: Vec<[f64; 2]> = Vec::new();
    for &q in p.iter().rev() {
        while upper.len() >= 2 && cross(upper[upper.len() - 2], upper[upper.len() - 1], q) <= 0.0 {
            upper.pop();
        }
        upper.push(q);
    }
    lower.pop();
    upper.pop();
    lower.extend(upper);
    lower
}
/// Perpendicular distance from `p` to the line through `a` and `c`.
pub(crate) fn line_distance(p: [f64; 2], a: [f64; 2], c: [f64; 2]) -> f64 {
    let (dx, dy) = (c[0] - a[0], c[1] - a[1]);
    let len = (dx * dx + dy * dy).sqrt();
    if len < 1e-12 {
        return ((p[0] - a[0]).powi(2) + (p[1] - a[1]).powi(2)).sqrt();
    }
    ((p[0] - a[0]) * dy - (p[1] - a[1]) * dx).abs() / len
}
/// The polygon's corners: hull vertices that are at least `tol_px` away from
/// the chord through their neighbours.
///
/// Pixel-quantised, anti-aliased edges contribute hundreds of near-collinear
/// boundary points, so counting *strict* hull vertices measures the rasteriser,
/// not the silhouette. `tol_px` is therefore a real geometric tolerance (well
/// below the ~20 px corner cuts an oblique cube produces and well above the
/// sub-pixel staircase of a straight edge).
pub(crate) fn corner_polygon(points: &[[f64; 2]], tol_px: f64) -> Vec<[f64; 2]> {
    let mut h = hull(points);
    if h.len() < 3 {
        return h;
    }
    // Remove one vertex at a time (the flattest), recomputing the neighbours
    // each time. A parallel pass is order-dependent and wrong: an anti-aliased
    // corner is often flanked by two near-duplicate pixels of the *same* edge,
    // so all three look collinear and the real corner is dropped with them.
    loop {
        let n = h.len();
        if n <= 3 {
            return h;
        }
        let mut flattest = (f64::INFINITY, 0usize);
        for i in 0..n {
            let distance = line_distance(h[i], h[(i + n - 1) % n], h[(i + 1) % n]);
            if distance < flattest.0 {
                flattest = (distance, i);
            }
        }
        if flattest.0 >= tol_px {
            return h;
        }
        h.remove(flattest.1);
    }
}
/// Interior angles of a polygon, in degrees.
pub(crate) fn interior_angles(poly: &[[f64; 2]]) -> Vec<f64> {
    let n = poly.len();
    (0..n)
        .map(|i| {
            let prev = poly[(i + n - 1) % n];
            let here = poly[i];
            let next = poly[(i + 1) % n];
            let a = [prev[0] - here[0], prev[1] - here[1]];
            let b = [next[0] - here[0], next[1] - here[1]];
            let dot = a[0] * b[0] + a[1] * b[1];
            let cross = a[0] * b[1] - a[1] * b[0];
            cross.atan2(dot).to_degrees().abs()
        })
        .collect()
}
/// Bounding box of the shape as `(min_x, min_y, max_x, max_y)`.
pub(crate) fn bbox(points: &[[f64; 2]]) -> (f64, f64, f64, f64) {
    points.iter().fold(
        (
            f64::INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NEG_INFINITY,
        ),
        |(x0, y0, x1, y1), p| (x0.min(p[0]), y0.min(p[1]), x1.max(p[0]), y1.max(p[1])),
    )
}
/// Width (in pixels) of the shape on the scanline at `fraction` of its height.
pub(crate) fn width_at(image: &RgbaImage, (y0, y1): (f64, f64), fraction: f64) -> usize {
    let y = (y0 + (y1 - y0) * fraction).round() as u32;
    (0..image.width).filter(|&x| is_shape(image, x, y)).count()
}
/// Count of interior pixels that are **not** one of the flat face shades, i.e.
/// the anti-aliased mesh edge overlay drawn *inside* the silhouette.
///
/// The shape mask is eroded by `radius` so the silhouette's own anti-aliased
/// border cannot be counted. The flat faces render at constant, known values
/// (one per face, sampled from the frame itself), so an interior pixel whose
/// value is not one of those is either an edge or a blend between an edge and a
/// face. Bands cannot be used: with a camera-relative light the face shades
/// themselves sit in the mid-tones.
pub(crate) fn interior_edge_pixels(image: &RgbaImage, radius: u32, face_shades: &[u8]) -> usize {
    let mut count = 0;
    for y in radius..image.height.saturating_sub(radius) {
        for x in radius..image.width.saturating_sub(radius) {
            let all_in = (y - radius..=y + radius)
                .all(|ny| (x - radius..=x + radius).all(|nx| is_shape(image, nx, ny)));
            if !all_in {
                continue;
            }
            let v = lum(image, x, y);
            if !face_shades.contains(&v) {
                count += 1;
            }
        }
    }
    count
}
/// Render the cube with `camera` on `tier` and read the frame back.
pub(crate) fn render_cube(camera: Camera3d, tier: RenderTier) -> Option<RgbaImage> {
    render_cube_on(camera, tier, [0.0, 0.0, 0.0, 1.0])
}
/// Render the cube with `camera` on `tier` over an explicit clear colour and
/// read the frame back.
pub(crate) fn render_cube_on(
    camera: Camera3d,
    tier: RenderTier,
    clear_color: [f32; 4],
) -> Option<RgbaImage> {
    let gpu = gpu()?;
    if tier == RenderTier::Accelerated {
        let limits = gpu.device.limits();
        if limits.max_storage_buffers_per_shader_stage < 3
            || limits.max_storage_buffer_binding_size < 64 * 1024
        {
            eprintln!(
                "skipping accelerated-tier oblique cube: adapter has no vertex-stage storage"
            );
            return None;
        }
    }
    let HeadlessGpu {
        device,
        queue,
        adapter: _,
    } = gpu;
    let mut renderer = Renderer::new(BackendPreference::Auto);
    renderer.set_storage_buffer_support_override(Some(tier == RenderTier::Accelerated));
    renderer
        .initialize_with_device(device, queue)
        .expect("initialize headless renderer");
    assert_eq!(
        renderer.render_tier(),
        tier,
        "the requested render tier must be the one under test"
    );
    renderer
        .upload(&scene(vec![acis_cube(true)]))
        .expect("upload the cube mesh");
    let stats = renderer
        .render_3d(
            camera,
            &RenderTarget::new(SIZE, SIZE).with_clear_color(clear_color),
        )
        .expect("render the cube");
    assert!(
        stats.triangles >= 12,
        "{tier:?}: the 3D frame must submit the 12 fill triangles plus its overlay, got {}",
        stats.triangles
    );
    Some(renderer.read_target_rgba().expect("read the frame"))
}
