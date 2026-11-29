#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn source() -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity: EntityId(1),
        instance: InstancePath::default(),
        sub_element: None,
    }
}
pub(crate) fn gpu() -> Option<HeadlessGpu> {
    match create_headless_gpu(BackendPreference::Auto) {
        Ok(gpu) => Some(gpu),
        Err(error) => {
            eprintln!("skipping headless GPU test: {error}");
            None
        }
    }
}
pub(crate) fn lines_batch(vertices: Vec<[f32; 3]>) -> RenderBatch {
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
        topology: RenderTopology::Lines,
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
        sources: vec![source()],
        draw_order: 0,
        text_glyph: false,
    }
}
/// A rectangle outline in world units, as `LineList` pairs.
pub(crate) fn rectangle_lines() -> Vec<[f32; 3]> {
    let (a, b) = (-0.8f32, 0.8f32);
    vec![
        [-a, -b, 0.0],
        [a, -b, 0.0],
        [a, -b, 0.0],
        [a, b, 0.0],
        [a, b, 0.0],
        [-a, b, 0.0],
        [-a, b, 0.0],
        [-a, -b, 0.0],
    ]
}
/// A triangle wound counter-clockwise in world/clip space, facing +Z.
pub(crate) fn triangle_mesh() -> RenderBatch {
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
        topology: RenderTopology::Mesh,
        vertices: vec![[-0.9, -0.9, 0.0], [0.0, 0.9, 0.0], [0.9, -0.9, 0.0]],
        normals: vec![[0.0, 0.0, 1.0], [0.0, 0.0, 1.0], [0.0, 0.0, 1.0]],
        colors: Vec::new(),
        indices: vec![[0, 2, 1]],
        edges: Vec::new(),
        mirrored: false,
        alpha: 1.0,
        color: cad_scene::DEFAULT_BATCH_COLOR,
        color_unresolved: true,
        lineweight: 0.0,
        lineweight_unresolved: true,
        linetype: cad_scene::LinetypePattern::continuous(),
        linetype_unresolved: true,
        sources: vec![source()],
        draw_order: 0,
        text_glyph: false,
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
pub(crate) fn init(gpu: HeadlessGpu) -> Renderer {
    let HeadlessGpu {
        device,
        queue,
        adapter: _,
    } = gpu;
    let mut renderer = Renderer::new(BackendPreference::Auto);
    // This suite pins the universal per-run path (progressive pages, non-blank
    // checks); the accelerated tier is fenced in `tests/accelerated_tier.rs`.
    renderer.set_storage_buffer_support_override(Some(false));
    renderer
        .initialize_with_device(device, queue)
        .expect("initialize headless renderer");
    renderer
}
pub(crate) fn camera_2d() -> Camera2d {
    Camera2d {
        center: Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        // 64 px span 2 world units, so [-1, 1] exactly fills the target.
        world_per_px: 2.0 / 64.0,
        z_plane: 0.0,
    }
}
/// A `2`-triangle quad covering the centre, facing +Z (same winding convention
/// as [`triangle_mesh`]). Charges 4 vertices / 2 triangles, one more vertex than
/// a minimum triangle, so a tiny paced budget can be shown to reject it.
pub(crate) fn quad_mesh() -> RenderBatch {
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
        topology: RenderTopology::Mesh,
        vertices: vec![
            [-0.5, -0.5, 0.0],
            [0.5, -0.5, 0.0],
            [0.5, 0.5, 0.0],
            [-0.5, 0.5, 0.0],
        ],
        normals: vec![[0.0, 0.0, 1.0]; 4],
        colors: Vec::new(),
        indices: vec![[0, 1, 2], [0, 2, 3]],
        edges: Vec::new(),
        mirrored: false,
        alpha: 1.0,
        color: cad_scene::DEFAULT_BATCH_COLOR,
        color_unresolved: true,
        lineweight: 0.0,
        lineweight_unresolved: true,
        linetype: cad_scene::LinetypePattern::continuous(),
        linetype_unresolved: true,
        sources: vec![source()],
        draw_order: 0,
        text_glyph: false,
    }
}
/// `n` independent one-segment line batches (each charges 6 vertices / 2
/// triangles), all in the same upload order.
pub(crate) fn line_batches(n: usize) -> Vec<RenderBatch> {
    (0..n)
        .map(|i| {
            let y = -0.8 + i as f32 * 0.1;
            lines_batch(vec![[-0.8, y, 0.0], [0.8, y, 0.0]])
        })
        .collect()
}
/// A quad mesh (world-counter-clockwise so it survives back-face culling) with an
/// explicit per-vertex colour ramp: `left` at the two x = -0.8 vertices and
/// `right` at the two x = +0.8 vertices.
pub(crate) fn gradient_quad(left: [f32; 3], right: [f32; 3]) -> RenderBatch {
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
        topology: RenderTopology::Mesh,
        vertices: vec![
            [-0.8, -0.8, 0.0],
            [-0.8, 0.8, 0.0],
            [0.8, 0.8, 0.0],
            [0.8, -0.8, 0.0],
        ],
        normals: vec![
            [0.0, 0.0, 1.0],
            [0.0, 0.0, 1.0],
            [0.0, 0.0, 1.0],
            [0.0, 0.0, 1.0],
        ],
        colors: vec![left, left, right, right],
        indices: vec![[0, 2, 1], [0, 3, 2]],
        edges: Vec::new(),
        mirrored: false,
        alpha: 1.0,
        color: cad_scene::DEFAULT_BATCH_COLOR,
        color_unresolved: true,
        lineweight: 0.0,
        lineweight_unresolved: true,
        linetype: cad_scene::LinetypePattern::continuous(),
        linetype_unresolved: false,
        sources: vec![source()],
        draw_order: 0,
        text_glyph: false,
    }
}
/// Render one gradient quad and return `(left_probe, right_probe)` from the
/// readback. The probes sit inside the quad at world x = -0.5 and +0.5, y = 0.
pub(crate) fn render_gradient_probes(left: [f32; 3], right: [f32; 3]) -> ([u8; 4], [u8; 4]) {
    let Some(gpu) = gpu() else {
        return ([0, 0, 0, 0], [0, 0, 0, 0]);
    };
    let mut renderer = init(gpu);
    renderer
        .upload(&scene(vec![gradient_quad(left, right)]))
        .expect("upload gradient quad");
    let target = RenderTarget::new(64, 64);
    let stats = renderer
        .render(camera_2d(), &target)
        .expect("render gradient frame");
    assert_eq!(stats.triangles, 2, "gradient quad should be two triangles");
    let image = renderer.read_target_rgba().expect("read gradient frame");
    // x = -0.5 -> pixel 16; x = +0.5 -> pixel 48; y = 0 -> pixel 32.
    (image.pixel(16, 32), image.pixel(48, 32))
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
/// A unit-square image batch mapping the texture to `[-0.8, 0.8]` in world
/// space, centred on the camera.
pub(crate) fn image_batch(resource: &str) -> ImageBatch {
    ImageBatch {
        resource: ResourceKey(resource.to_string()),
        transform: Transform3::from_basis(
            Point3 {
                x: 1.6,
                y: 0.0,
                z: 0.0,
            },
            Point3 {
                x: 0.0,
                y: 1.6,
                z: 0.0,
            },
            Point3 {
                x: -0.8,
                y: -0.8,
                z: 0.0,
            },
        ),
        clip: None,
        alpha: 1.0,
        draw_order: 0,
        adjust: ImageAdjust::default(),
        sources: vec![source()],
    }
}
/// A 2x2 image whose top row is red and bottom row is blue, used to prove the
/// orientation of a rendered quad.
pub(crate) fn two_tone_image() -> DecodedImage {
    DecodedImage {
        width: 2,
        height: 2,
        rgba: Arc::from(vec![
            255, 0, 0, 255, 255, 0, 0, 255, // top row: red
            0, 0, 255, 255, 0, 0, 255, 255, // bottom row: blue
        ]),
    }
}

// ---------------------------------------------------------------------------
// Chunk-level view culling (backlog §P1)
// ---------------------------------------------------------------------------
/// A single-segment line batch whose chunk origin is `(origin_x, 0, 0)`. With
/// [`Renderer::set_max_instances_per_stream`] set to `1` every batch is its own
/// chunk, so an off-screen batch is an off-screen chunk.
pub(crate) fn line_at(origin_x: f32, y: f32) -> RenderBatch {
    let mut batch = lines_batch(vec![[-0.5, y - 0.2, 0.0], [0.5, y + 0.2, 0.0]]);
    batch.local_origin = Point3 {
        x: f64::from(origin_x),
        y: 0.0,
        z: 0.0,
    };
    batch
}
/// Three on-screen chunks and two far off-screen chunks (each its own chunk).
pub(crate) fn cull_scene() -> Vec<RenderBatch> {
    vec![
        line_at(0.0, -0.5),
        line_at(0.0, 0.0),
        line_at(0.0, 0.5),
        line_at(1000.0, 0.0),
        line_at(-1000.0, 0.0),
    ]
}
