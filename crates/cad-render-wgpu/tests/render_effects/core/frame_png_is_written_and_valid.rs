#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn frame_png_is_written_and_valid() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    renderer
        .upload(&scene(vec![lines_batch(rectangle_lines())]))
        .expect("upload png scene");

    let target = RenderTarget::new(64, 64);
    renderer
        .render(camera_2d(), &target)
        .expect("render png frame");
    let image = renderer.read_target_rgba().expect("read png frame");
    let png = encode_png(&image).expect("encode frame png");

    assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n", "PNG signature");
    assert_eq!(&png[12..16], b"IHDR", "first chunk must be IHDR");
    let width = u32::from_be_bytes(png[16..20].try_into().unwrap());
    let height = u32::from_be_bytes(png[20..24].try_into().unwrap());
    assert_eq!((width, height), (64, 64));

    // Lossless round-trip through the `png` crate must reproduce the readback
    // exactly (`encode_png` performs no colour conversion).
    let decoder = png::Decoder::new(std::io::Cursor::new(png));
    let mut reader = decoder.read_info().expect("png read_info");
    let required = reader.output_buffer_size().expect("png output size");
    let mut decoded = vec![0u8; required];
    let info = reader.next_frame(&mut decoded).expect("png next_frame");
    assert_eq!((info.width, info.height), (64, 64));
    assert_eq!(info.color_type, png::ColorType::Rgba);
    assert_eq!(info.bit_depth, png::BitDepth::Eight);
    assert_eq!(
        &decoded[..required],
        &image.pixels[..],
        "PNG round-trip must be byte-identical to the readback"
    );
}
/// Linetype dashes are visible: a pre-subdivided dashed line lights strictly
/// fewer pixels than the solid line over the same span, and the midpoint (a
/// gap) stays at the background colour.
#[test]
pub(crate) fn dashed_line_renders_a_visible_gap() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    let target = RenderTarget::new(64, 64);
    let camera = camera_2d();

    renderer
        .upload(&scene(vec![lines_batch(solid_horizontal_lines())]))
        .expect("upload solid line");
    renderer.render(camera, &target).expect("render solid line");
    let solid = renderer.read_target_rgba().expect("read solid frame");
    let background = solid.pixel(0, 0);
    let solid_lit = solid.count_differing_from(background, 8);

    renderer.clear_batches();
    renderer
        .upload(&scene(dashed_horizontal_batches()))
        .expect("upload dashed line");
    renderer
        .render(camera, &target)
        .expect("render dashed line");
    let dashed = renderer.read_target_rgba().expect("read dashed frame");
    // A pixel in the middle of the gap (world x = 0 -> pixel x = 32) must be
    // background, while the solid frame is lit along its whole span.
    assert_eq!(
        dashed.pixel(32, 32),
        background,
        "the midpoint of a dashed line must be an unfilled gap"
    );
    let dashed_lit = dashed.count_differing_from(background, 8);
    assert!(
        dashed_lit < solid_lit,
        "dashed line ({dashed_lit} px) must light fewer pixels than solid ({solid_lit} px)"
    );
    assert!(dashed_lit > 0, "the dashes themselves must still render");
}
/// Two entities with different colours must render differently. `RenderBatch`'s
/// per-batch colour reaches the shader uniform; this is a real software-Vulkan
/// (lavapipe) frame, not a plan-level assertion.
#[test]
pub(crate) fn batches_with_different_colors_render_different_frames() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    let target = RenderTarget::new(64, 64);

    renderer
        .upload(&scene(vec![colored_line_batch([1.0, 0.0, 0.0])]))
        .expect("upload red batch");
    renderer.render(camera_2d(), &target).expect("render red");
    let red = renderer.read_target_rgba().expect("read red frame");

    renderer.clear_batches();
    renderer
        .upload(&scene(vec![colored_line_batch([0.0, 0.0, 1.0])]))
        .expect("upload blue batch");
    renderer.render(camera_2d(), &target).expect("render blue");
    let blue = renderer.read_target_rgba().expect("read blue frame");

    assert_ne!(
        red.pixels, blue.pixels,
        "the same geometry with different batch colours must produce different frames"
    );
    // The red frame must be redder than the blue frame on some pixel, and vice
    // versa, rather than merely differing by antialiasing noise.
    let redder = (0..64)
        .flat_map(|y| (0..64).map(move |x| (x, y)))
        .any(|(x, y)| red.pixel(x, y)[0] > blue.pixel(x, y)[0] + 8);
    let bluer = (0..64)
        .flat_map(|y| (0..64).map(move |x| (x, y)))
        .any(|(x, y)| blue.pixel(x, y)[2] > red.pixel(x, y)[2] + 8);
    assert!(
        redder && bluer,
        "each coloured frame must dominate its own channel"
    );
}
/// ByLayer resolves to the layer colour upstream; at the renderer the important
/// contract is that the resolved value travels into the uniform, so two batches
/// that differ only in colour (one red, one the default white) are not equal.
#[test]
pub(crate) fn resolved_layer_color_reaches_the_uniform() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    let target = RenderTarget::new(64, 64);

    let mut default_batch = lines_batch(rectangle_lines());
    default_batch.color = cad_scene::DEFAULT_BATCH_COLOR;
    renderer
        .upload(&scene(vec![default_batch]))
        .expect("upload default batch");
    renderer
        .render(camera_2d(), &target)
        .expect("render default");
    let default_frame = renderer.read_target_rgba().expect("read default");

    renderer.clear_batches();
    renderer
        .upload(&scene(vec![colored_line_batch([1.0, 0.0, 0.0])]))
        .expect("upload layer-colour batch");
    renderer
        .render(camera_2d(), &target)
        .expect("render layer-colour");
    let layer_frame = renderer
        .read_target_rgba()
        .expect("read layer-colour frame");

    assert_ne!(
        default_frame.pixels, layer_frame.pixels,
        "a batch whose colour came from the layer must render differently from \
         the default colour"
    );
}
/// Lineweight is carried but not drawn: the frame must report it explicitly.
#[test]
pub(crate) fn lineweight_is_reported_not_drawn() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    let mut batch = lines_batch(rectangle_lines());
    batch.lineweight = 0.5;
    batch.lineweight_unresolved = false;
    renderer
        .upload(&scene(vec![batch]))
        .expect("upload weighted batch");

    let target = RenderTarget::new(64, 64);
    let stats = renderer
        .render(camera_2d(), &target)
        .expect("render weighted");

    assert_eq!(
        stats.lineweight_not_drawn.len(),
        1,
        "a non-zero lineweight must be reported as not drawn"
    );
    assert!((stats.lineweight_not_drawn[0].millimeters - 0.5).abs() < 1e-6);
    let reason = stats
        .lineweight_reason
        .as_ref()
        .expect("an explicit diagnostic reason must accompany the gap");
    assert_eq!(
        reason.code,
        cad_diagnostics::codes::RENDER_LINEWEIGHT_NOT_DRAWN
    );

    // A batch that asks for no weight reports nothing.
    renderer.clear_batches();
    renderer
        .upload(&scene(vec![lines_batch(rectangle_lines())]))
        .expect("upload hairline batch");
    let stats = renderer
        .render(camera_2d(), &target)
        .expect("render hairline");
    assert!(
        stats.lineweight_not_drawn.is_empty(),
        "a zero lineweight must not be reported, got {:?}",
        stats.lineweight_not_drawn
    );
    assert!(stats.lineweight_reason.is_none());
}
