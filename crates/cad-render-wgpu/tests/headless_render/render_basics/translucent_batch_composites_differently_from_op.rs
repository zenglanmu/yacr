#![allow(unused_imports, unused_macros)]
use super::*;

/// A translucent mesh batch must composite over the background differently from
/// an opaque one, proving `RenderBatch::alpha` reaches the blend state. This is
/// a real GPU test (software Vulkan/lavapipe under `VK_ICD_FILENAMES`), not a
/// plan-level assertion.
#[test]
pub(crate) fn translucent_batch_composites_differently_from_opaque() {
    let opaque_pixel = {
        let Some(gpu) = gpu() else {
            return;
        };
        let mut renderer = init(gpu);
        let mut batch = triangle_mesh();
        batch.alpha = 1.0;
        renderer
            .upload(&scene(vec![batch]))
            .expect("upload opaque mesh");
        let target = RenderTarget::new(64, 64);
        let stats = renderer
            .render(camera_2d(), &target)
            .expect("render opaque mesh");
        assert_eq!(stats.opaque_batches, 1);
        assert_eq!(stats.transparent_batches, 0);
        renderer
            .read_target_rgba()
            .expect("read opaque frame")
            .pixel(32, 32)
    };

    // A fresh renderer (new device) so the opaque batch is not still resident.
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    let mut batch = triangle_mesh();
    batch.alpha = 0.5;
    renderer
        .upload(&scene(vec![batch]))
        .expect("upload translucent mesh");
    let target = RenderTarget::new(64, 64);
    let stats = renderer
        .render(camera_2d(), &target)
        .expect("render translucent mesh");
    assert_eq!(
        stats.opaque_batches, 0,
        "0.5 alpha must not be drawn in the opaque pass"
    );
    assert_eq!(stats.transparent_batches, 1);
    let image = renderer.read_target_rgba().expect("read translucent frame");
    let translucent_pixel = image.pixel(32, 32);
    let background = image.pixel(0, 0);

    assert_ne!(
        translucent_pixel, background,
        "the translucent triangle did not rasterize the center pixel"
    );
    assert_ne!(
        opaque_pixel, translucent_pixel,
        "alpha=0.5 must composite differently from an opaque batch (opaque {opaque_pixel:?}, \
         translucent {translucent_pixel:?})"
    );
}
#[test]
pub(crate) fn render_3d_is_not_blank() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    renderer
        .upload(&scene(vec![lines_batch(rectangle_lines())]))
        .expect("upload 3d batch");

    let camera = Camera3d {
        eye: Point3 {
            x: 0.0,
            y: 0.0,
            z: 4.0,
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
    };
    let target = RenderTarget::new(64, 64);
    renderer
        .render_3d(camera, &target)
        .expect("render 3d frame");

    let image = renderer.read_target_rgba().expect("read back 3d frame");
    let background = image.pixel(0, 0);
    assert!(
        image.count_differing_from(background, 8) > 0,
        "3D frame is blank (background {background:?})"
    );
}
#[test]
pub(crate) fn png_round_trips_dimensions_and_signature() {
    let image = RgbaImage {
        width: 3,
        height: 2,
        pixels: (0..(3 * 2 * 4)).map(|i| (i * 7) as u8).collect(),
    };
    let png = encode_png(&image).expect("encode png");
    assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n", "PNG signature");
    // First chunk is IHDR: 4-byte length, "IHDR", width u32, height u32.
    assert_eq!(&png[12..16], b"IHDR");
    let width = u32::from_be_bytes(png[16..20].try_into().unwrap());
    let height = u32::from_be_bytes(png[20..24].try_into().unwrap());
    assert_eq!((width, height), (3, 2));

    let wrong = RgbaImage {
        width: 3,
        height: 2,
        pixels: vec![0; 7],
    };
    assert!(encode_png(&wrong).is_err(), "short buffer must be rejected");
}
#[test]
pub(crate) fn readback_before_render_is_not_initialized() {
    let renderer = Renderer::new(BackendPreference::Auto);
    assert!(matches!(
        renderer.read_target_rgba(),
        Err(RenderError::NotInitialized(_))
    ));
}
/// A resident image must actually rasterize its texture colour. This is a real
/// software-Vulkan (lavapipe) frame, not a plan-level assertion.
#[test]
pub(crate) fn uploaded_image_renders_its_texture_colour() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    let mut cache = DecodedImageCache::new();
    cache
        .insert(
            ResourceKey("red".into()),
            solid_image(2, 2, [255, 0, 0, 255]),
            &ResourceLimits::default(),
        )
        .expect("insert red image");

    let report = renderer
        .upload_images(&[image_batch("red")], &cache)
        .expect("upload image");
    assert_eq!(report.uploaded, 1);
    assert!(report.unresolved.is_empty());
    assert!(
        report.diagnostic().is_none(),
        "a resolved image must not report a gap"
    );

    let target = RenderTarget::new(64, 64);
    let stats = renderer
        .render(camera_2d(), &target)
        .expect("render image frame");
    assert_eq!(stats.image_batches, 1, "the resident image must be drawn");
    assert!(stats.draw_calls >= 1);

    let image = renderer.read_target_rgba().expect("read image frame");
    let center = image.pixel(32, 32);
    // The source is opaque sRGB red and the target is `Rgba8UnormSrgb`, so the
    // encoded channel value round-trips.
    assert!(
        center[0] > 240 && center[1] < 15 && center[2] < 15,
        "centre pixel should be opaque red, got {center:?}"
    );
    // Outside the quad stays the clear colour (a bluish background), so the red
    // channel is strictly dominated by the green/blue channels there.
    let corner = image.pixel(0, 0);
    assert!(
        corner[0] < center[0].saturating_sub(100) && corner[2] >= corner[0],
        "outside the quad must stay the bluish clear colour, got {corner:?}"
    );
}
