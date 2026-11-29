#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn source(entity: u128) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity: EntityId(entity),
        instance: InstancePath::default(),
        sub_element: None,
    }
}
pub(crate) fn base_batch(
    topology: RenderTopology,
    vertices: Vec<[f32; 3]>,
    entity: u128,
) -> RenderBatch {
    RenderBatch {
        uvs: Vec::new(),
        texture: None,
        pbr: None,
        conics: Vec::new(),
        local_origin: Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        topology,
        vertices,
        normals: Vec::new(),
        colors: Vec::new(),
        indices: Vec::new(),
        edges: Vec::new(),
        mirrored: false,
        alpha: 1.0,
        color: cad_scene::DEFAULT_BATCH_COLOR,
        color_unresolved: true,
        lineweight: 0.0,
        lineweight_unresolved: true,
        linetype: cad_scene::LinetypePattern::continuous(),
        linetype_unresolved: true,
        sources: vec![source(entity)],
        draw_order: 0,
        text_glyph: false,
    }
}
/// A horizontal band of line segments at `y`, spanning `x0..x1`, so a scanline is
/// guaranteed to rasterize (a single zero-width line through a pixel centre is not
/// reliably covered on every rasterizer).
pub(crate) fn line_band(y: f32, rows: u32, entity: u128, draw_order: i64) -> RenderBatch {
    let mut vertices = Vec::new();
    for row in 0..rows {
        let offset = y + row as f32 * 0.5;
        vertices.push([-20.0, offset, 0.0]);
        vertices.push([20.0, offset, 0.0]);
    }
    let mut batch = base_batch(RenderTopology::Lines, vertices, entity);
    batch.draw_order = draw_order;
    batch
}
/// A quad mesh (two triangles) centred at `(cx, cy)` with half-size `half`.
pub(crate) fn quad(cx: f32, cy: f32, half: f32, entity: u128) -> RenderBatch {
    let mut batch = base_batch(
        RenderTopology::Mesh,
        vec![
            [cx - half, cy - half, 0.0],
            [cx - half, cy + half, 0.0],
            [cx + half, cy + half, 0.0],
            [cx + half, cy - half, 0.0],
        ],
        entity,
    );
    batch.normals = vec![[0.0, 0.0, 1.0]; 4];
    // Clockwise in a Y-up world, flipped by the index order so `front_face = Ccw`
    // culling keeps it visible.
    batch.indices = vec![[0, 2, 1], [0, 3, 2]];
    batch
}
/// A quad whose source carries a sub-element (the face-overlay shape): the
/// sub-element overlay must keep picking when its entity is hidden, because
/// entity-level flags only ever match whole-entity sources.
pub(crate) fn quad_with_sub_element(cx: f32, cy: f32, half: f32, entity: u128) -> RenderBatch {
    let mut batch = quad(cx, cy, half, entity);
    batch.sources = vec![SelectionRef {
        document: DocumentId(1),
        entity: EntityId(entity),
        instance: InstancePath::default(),
        sub_element: Some(SubElementId {
            source_key: "face-a".into(),
            topology_revision: Revision(0),
        }),
    }];
    batch
}
pub(crate) fn camera_2d() -> Camera2d {
    Camera2d {
        center: Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        world_per_px: 1.0,
        z_plane: 0.0,
    }
}
pub(crate) fn scene(batches: Vec<RenderBatch>) -> SceneDelta {
    SceneDelta {
        stamp: TaskStamp::new(DocumentId(1), 0),
        added: batches,
        images: Vec::new(),
        masks: Vec::new(),
    }
}
/// A solid-colour `width`x`height` RGBA8 image.
pub(crate) fn solid_image(width: u32, height: u32, rgba: [u8; 4]) -> DecodedImage {
    let pixels: Vec<u8> = rgba
        .iter()
        .copied()
        .cycle()
        .take((width * height * 4) as usize)
        .collect();
    DecodedImage {
        width,
        height,
        rgba: pixels.into(),
    }
}
/// An image batch mapping the unit square to a 16x16 world square centred on
/// `center` (at `world_per_px == 1` that is a 16 px square, clear of other
/// geometry).
pub(crate) fn image_batch_at(resource: &str, entity: u128, center: [f64; 2]) -> ImageBatch {
    ImageBatch {
        resource: ResourceKey(resource.to_string()),
        transform: Transform3::from_basis(
            Point3 {
                x: 16.0,
                y: 0.0,
                z: 0.0,
            },
            Point3 {
                x: 0.0,
                y: 16.0,
                z: 0.0,
            },
            Point3 {
                x: center[0] - 8.0,
                y: center[1] - 8.0,
                z: 0.0,
            },
        ),
        clip: None,
        alpha: 1.0,
        draw_order: 0,
        adjust: ImageAdjust::default(),
        sources: vec![source(entity)],
    }
}

// ---------------------------------------------------------------------------
// Device / renderer setup
// ---------------------------------------------------------------------------
/// The acceptance adapter, printed before the test runs. A missing adapter — or a
/// different GPU — skips explicitly and is **not** a pass.
pub(crate) fn gpu() -> Option<HeadlessGpu> {
    match create_headless_gpu(BackendPreference::Auto) {
        Ok(gpu) => {
            eprintln!(
                "hidden-pick test adapter: {} ({}, {})",
                gpu.adapter.name, gpu.adapter.backend, gpu.adapter.device_type
            );
            if !gpu.adapter.name.contains("P620") {
                eprintln!(
                    "skipping hidden-pick GPU test: adapter {} is not the acceptance P620; NOT a pass",
                    gpu.adapter.name
                );
                return None;
            }
            Some(gpu)
        }
        Err(error) => {
            eprintln!("skipping hidden-pick GPU test: {error}; NOT a pass");
            None
        }
    }
}
pub(crate) fn init(gpu: HeadlessGpu) -> Renderer {
    let HeadlessGpu {
        device,
        queue,
        adapter: _,
    } = gpu;
    let mut renderer = Renderer::new(BackendPreference::Auto);
    // The id/colour parity fences below compare exact pixels; pin the universal
    // tier (the accelerated tier has its own fence at the end of this file).
    renderer.set_storage_buffer_support_override(Some(false));
    renderer
        .initialize_with_device(device, queue)
        .expect("initialize renderer");
    renderer.set_poll_timeout(Duration::from_secs(30));
    renderer
}
pub(crate) fn init_accelerated(gpu: HeadlessGpu) -> Option<Renderer> {
    let limits = gpu.device.limits();
    if limits.max_storage_buffers_per_shader_stage < 3
        || limits.max_storage_buffer_binding_size < 64 * 1024
    {
        eprintln!(
            "skipping hidden-pick accelerated fence: adapter lacks vertex-stage storage buffers; NOT a pass"
        );
        return None;
    }
    let HeadlessGpu {
        device,
        queue,
        adapter: _,
    } = gpu;
    let mut renderer = Renderer::new(BackendPreference::Auto);
    renderer.set_storage_buffer_support_override(Some(true));
    renderer
        .initialize_with_device(device, queue)
        .expect("initialize accelerated renderer");
    renderer.set_poll_timeout(Duration::from_secs(30));
    assert_eq!(
        renderer.render_tier(),
        RenderTier::Accelerated,
        "this fence must run on the accelerated tier or it proves nothing"
    );
    Some(renderer)
}

// ---------------------------------------------------------------------------
// Readback helpers
// ---------------------------------------------------------------------------
pub(crate) fn render(renderer: &mut Renderer, target: &RenderTarget) -> Vec<u8> {
    renderer
        .render(camera_2d(), target)
        .expect("render color frame");
    renderer.read_target_rgba().expect("read frame").pixels
}
pub(crate) fn inked(pixels: &[u8], width: u32, x: u32, y: u32) -> bool {
    let i = (y as usize * width as usize + x as usize) * 4;
    pixels[i] > 8 || pixels[i + 1] > 8 || pixels[i + 2] > 8
}
/// The first pixel the colour pass drew that the id pass also resolves.
pub(crate) fn first_pickable_pixel(
    renderer: &mut Renderer,
    pixels: &[u8],
    width: u32,
    height: u32,
) -> Option<(u32, u32)> {
    first_pickable_pixel_where(renderer, pixels, width, height, |_, _| true)
}
/// The first pixel accepted by `accept` that the colour pass drew and the id pass
/// resolves. Used to locate one entity's own pixels without assuming an exact
/// rasterization row.
pub(crate) fn first_pickable_pixel_where(
    renderer: &mut Renderer,
    pixels: &[u8],
    width: u32,
    height: u32,
    accept: impl Fn(u32, u32) -> bool,
) -> Option<(u32, u32)> {
    for y in 0..height {
        for x in 0..width {
            if accept(x, y)
                && inked(pixels, width, x, y)
                && renderer
                    .pick_at(x, y)
                    .expect("pick while scanning")
                    .is_some()
            {
                return Some((x, y));
            }
        }
    }
    None
}
pub(crate) fn entity_at(renderer: &mut Renderer, x: u32, y: u32) -> Option<u128> {
    renderer
        .pick_at(x, y)
        .expect("pick")
        .and_then(|hit| hit.source.map(|source| source.entity.0))
}

// ---------------------------------------------------------------------------
// 1. Hidden ⇒ not pickable, colour discards, unhide restores
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn hidden_entity_is_not_pickable_and_the_colour_pass_discards_it() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    let target = RenderTarget::new(96, 96);
    renderer
        .upload(&scene(vec![quad(0.0, 0.0, 8.0, 0x55)]))
        .expect("upload");

    let key = renderer.pick_key_for_batch(0).expect("batch key");
    let table_len = renderer.pick_table_len();
    let plain = render(&mut renderer, &target);
    let (x, y) = first_pickable_pixel(&mut renderer, &plain, 96, 96).expect("pickable pixel");
    assert_eq!(entity_at(&mut renderer, x, y), Some(0x55));

    // Hide the entity: the colour pass discards it and the id pass must not
    // resolve it either (nothing is beneath it, so the pick is empty).
    renderer.set_selection_flags_enabled(true);
    renderer.set_pick_key_flags(key, FLAG_HIDDEN).expect("hide");
    let hidden = render(&mut renderer, &target);
    assert!(
        !inked(&hidden, 96, x, y),
        "a hidden entity must be discarded by the colour pass"
    );
    assert_eq!(
        entity_at(&mut renderer, x, y),
        None,
        "a hidden entity must not be pickable"
    );

    // Unhide: both passes come back, and the key allocation never moved.
    renderer.set_pick_key_flags(key, 0).expect("unhide");
    let restored = render(&mut renderer, &target);
    assert!(
        inked(&restored, 96, x, y),
        "unhidden entity must draw again"
    );
    assert_eq!(
        entity_at(&mut renderer, x, y),
        Some(0x55),
        "unhiding must restore picking"
    );
    assert_eq!(renderer.pick_key_for_batch(0), Some(key));
    assert_eq!(renderer.pick_table_len(), table_len);
}

// ---------------------------------------------------------------------------
// 2. Hidden over visible: the pick resolves what is beneath, with colour parity
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn hidden_top_entity_reveals_the_entity_beneath_with_colour_parity() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    let target = RenderTarget::new(96, 96);
    // Two identical bands at the same row and depth; the higher `draw_order` is
    // drawn last, so it wins the pixel (`CompareFunction::LessEqual`). Line
    // instancing is off so each band is its own draw with its own key in *both*
    // passes — instanced runs of one stream may be coalesced into a single colour
    // draw, which would make the frame assertion about the coalesced draw rather
    // than about this batch.
    renderer.set_line_instancing(false);
    let bottom = line_band(0.0, 3, 0xB1, 0);
    let top = line_band(0.0, 3, 0xB2, 1);
    renderer
        .upload(&scene(vec![bottom.clone(), top.clone()]))
        .expect("upload");

    let any = render(&mut renderer, &target);
    let (x, y) = first_pickable_pixel(&mut renderer, &any, 96, 96).expect("pickable pixel");
    assert_eq!(
        entity_at(&mut renderer, x, y),
        Some(0xB2),
        "the fixture must start with the top band winning the pixel"
    );
    let top_key = renderer.pick_key_for_batch(1).expect("top band key");
    let bottom_key = renderer.pick_key_for_batch(0).expect("bottom band key");

    // Hide the top band: the bottom band must be revealed in *both* passes.
    renderer.set_selection_flags_enabled(true);
    renderer
        .set_pick_key_flags(top_key, FLAG_HIDDEN)
        .expect("hide the top band");
    let hidden_top = render(&mut renderer, &target);
    assert_eq!(
        entity_at(&mut renderer, x, y),
        Some(0xB1),
        "the pick must fall through to the visible band beneath"
    );

    // Colour parity: a scene with the hidden entity removed must be
    // byte-identical to the scene with it hidden (a hidden draw contributes
    // nothing to either pass).
    renderer.clear_batches();
    renderer
        .upload(&scene(vec![bottom.clone()]))
        .expect("upload bottom only");
    let bottom_only = render(&mut renderer, &target);
    assert_eq!(
        hidden_top, bottom_only,
        "hiding the top band must be indistinguishable from not having it"
    );
    assert_eq!(entity_at(&mut renderer, x, y), Some(0xB1));

    // Restore: uploading both again with no flags reproduces the original frame
    // and the top band picks again.
    renderer.clear_batches();
    renderer
        .upload(&scene(vec![bottom, top]))
        .expect("upload both again");
    let restored = render(&mut renderer, &target);
    assert_eq!(
        restored, any,
        "clearing the flags must restore the exact original frame"
    );
    assert_eq!(entity_at(&mut renderer, x, y), Some(0xB2));
    assert_eq!(renderer.pick_key_for_batch(0), Some(bottom_key));
    assert_eq!(renderer.pick_key_for_batch(1), Some(top_key));
}

// ---------------------------------------------------------------------------
// 3. The toggle off ⇒ a flagged entity stays pickable (shader short-circuit)
// ---------------------------------------------------------------------------
