#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) const SIZE: u32 = 64;
/// A canonical document texture key (`<32 lowercase hex>.png`).
pub(crate) const BASE_KEY: &str = "4c2f2e0a5f3d9b7c1e8a6d4b2c0f9e71.png";
pub(crate) const MR_KEY: &str = "11111111111111111111111111111111.png";
pub(crate) const NORMAL_KEY: &str = "22222222222222222222222222222222.png";
pub(crate) const EMISSIVE_KEY: &str = "33333333333333333333333333333333.png";
pub(crate) const OCCLUSION_KEY: &str = "44444444444444444444444444444444.png";
/// A dark base colour, so a metal's `f0` stays on the rising part of the IBL
/// display curve instead of its shoulder (see `ibl_roughness_selects_...`).
pub(crate) const DARK_BASE_KEY: &str = "55555555555555555555555555555555.png";
pub(crate) fn gpu_or_skip(what: &str) -> Option<HeadlessGpu> {
    match create_headless_gpu(BackendPreference::Auto) {
        Ok(gpu) => {
            eprintln!(
                "[mesh-pbr-gpu] {what}: adapter backend={} name={} device_type={} driver={}",
                gpu.adapter.backend, gpu.adapter.name, gpu.adapter.device_type, gpu.adapter.driver
            );
            Some(gpu)
        }
        Err(error) => {
            eprintln!("[mesh-pbr-gpu] {what}: SKIP — no headless adapter ({error}); NOT a pass");
            None
        }
    }
}
pub(crate) fn init(gpu: &HeadlessGpu) -> Renderer {
    let mut renderer = Renderer::new(BackendPreference::Auto);
    renderer.set_poll_timeout(Duration::from_secs(30));
    renderer
        .initialize_with_device(gpu.device.clone(), gpu.queue.clone())
        .expect("initialize the renderer");
    renderer
}
/// A 3D camera on `+Z` looking at the origin, so a `+Z`-normal quad faces both the
/// camera and the camera-relative key light.
pub(crate) fn camera() -> Camera3d {
    Camera3d::plan_view(
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 5.0,
        },
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
    )
}
pub(crate) fn source(entity: u128) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity: EntityId(entity),
        instance: InstancePath::default(),
        sub_element: None,
    }
}
/// A world-space quad (`[-2, 2]²` at z = 0) with UV0 covering the unit square.
///
/// `normal` is a vertex attribute, not a geometric fact: a `-Z` normal is a
/// surface the light cannot reach while its winding stays visible.
pub(crate) fn pbr_quad(normal: [f32; 3], uvs: Vec<[f32; 2]>, pbr: RenderPbr) -> RenderBatch {
    RenderBatch {
        uvs,
        texture: None,
        pbr: Some(pbr),
        conics: Vec::new(),
        local_origin: Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        topology: RenderTopology::Mesh,
        vertices: vec![
            [-2.0, -2.0, 0.0],
            [2.0, -2.0, 0.0],
            [2.0, 2.0, 0.0],
            [-2.0, 2.0, 0.0],
        ],
        normals: vec![normal; 4],
        colors: Vec::new(),
        indices: vec![[0, 1, 2], [0, 2, 3]],
        edges: Vec::new(),
        mirrored: false,
        alpha: 1.0,
        color: [1.0, 1.0, 1.0],
        color_unresolved: false,
        lineweight: 0.0,
        lineweight_unresolved: true,
        linetype: cad_scene::LinetypePattern::continuous(),
        linetype_unresolved: true,
        sources: vec![source(9)],
        draw_order: 0,
        text_glyph: false,
    }
}
pub(crate) fn unit_uvs() -> Vec<[f32; 2]> {
    vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]
}
/// A scalar-only material: no texture channel is active.
pub(crate) fn scalar(metallic: f32, roughness: f32, emissive: [f32; 3]) -> RenderPbr {
    RenderPbr {
        metallic,
        roughness,
        emissive,
        occlusion_strength: 0.0,
        metallic_roughness: None,
        normal: None,
        emissive_texture: None,
        occlusion: None,
    }
}
/// A cache holding one opaque 1x1 texture per entry.
pub(crate) fn texture_cache(entries: &[(&str, [u8; 4])]) -> DecodedImageCache {
    let mut cache = DecodedImageCache::new();
    for (key, rgba) in entries {
        cache
            .insert(
                ResourceKey((*key).to_owned()),
                DecodedImage {
                    width: 1,
                    height: 1,
                    rgba: Arc::from(rgba.as_slice()),
                },
                &ResourceLimits::default(),
            )
            .expect("the fixture texture fits the resource budget");
    }
    cache
}
/// Commit `batch`, resolve its texture keys and render one frame.
pub(crate) fn draw(
    renderer: &mut Renderer,
    batch: &RenderBatch,
    cache: &DecodedImageCache,
) -> [u8; 4] {
    renderer
        .prepare_upload_batches(std::slice::from_ref(batch))
        .and_then(|staged| renderer.commit_upload(staged, 0))
        .expect("commit the PBR scene");
    let keys = cad_scene::mesh_texture_keys(std::iter::once(batch));
    let report = renderer
        .upload_mesh_textures(&keys, cache)
        .expect("upload the PBR material textures");
    assert!(
        report.unresolved.is_empty(),
        "the fixtures resolve, got {:?}",
        report.unresolved
    );
    renderer
        .render_3d(camera(), &RenderTarget::new(SIZE, SIZE))
        .expect("render");
    centre_pixel(renderer)
}
pub(crate) fn centre_pixel(renderer: &Renderer) -> [u8; 4] {
    let image = renderer
        .read_target_rgba()
        .expect("read the presented frame");
    assert_eq!((image.width, image.height), (SIZE, SIZE));
    let at = (((SIZE / 2) * SIZE + SIZE / 2) * 4) as usize;
    [
        image.pixels[at],
        image.pixels[at + 1],
        image.pixels[at + 2],
        image.pixels[at + 3],
    ]
}
pub(crate) fn luma(pixel: [u8; 4]) -> f32 {
    0.2126 * f32::from(pixel[0]) + 0.7152 * f32::from(pixel[1]) + 0.0722 * f32::from(pixel[2])
}
#[test]
pub(crate) fn the_base_colour_map_tints_the_pbr_response() {
    let Some(gpu) = gpu_or_skip("base colour map") else {
        return;
    };
    let mut renderer = init(&gpu);
    let mut batch = pbr_quad([0.0, 0.0, 1.0], unit_uvs(), scalar(0.0, 0.5, [0.0; 3]));
    // `Mesh.texture` is the base-colour key; the PBR channel samples it at slot 0.
    batch.texture = Some(ResourceKey(BASE_KEY.to_owned()));
    let pixel = draw(
        &mut renderer,
        &batch,
        &texture_cache(&[(BASE_KEY, [255, 0, 0, 255])]),
    );
    assert!(
        pixel[0] > 180 && pixel[1] < 100 && pixel[2] < 100 && pixel[0] > pixel[1] + 100,
        "the base-colour map must tint the shaded surface (the small neutral \
         component is the dielectric specular lobe), got {pixel:?}"
    );
}
#[test]
pub(crate) fn the_metallic_roughness_map_modulates_the_scalar_factors() {
    let Some(gpu) = gpu_or_skip("metallic-roughness map") else {
        return;
    };
    let mut renderer = init(&gpu);
    // The scalar says "metal", but `metallic = scalar * mr.b`: a map with b = 0
    // pulls it back to a dielectric, which is visibly brighter under this light.
    let mut material = scalar(1.0, 1.0, [0.0; 3]);
    material.metallic_roughness = Some(ResourceKey(MR_KEY.to_owned()));
    let dielectric = draw(
        &mut renderer,
        &pbr_quad([0.0, 0.0, 1.0], unit_uvs(), material.clone()),
        &texture_cache(&[(MR_KEY, [255, 255, 0, 255])]),
    );
    let metal = draw(
        &mut renderer,
        &pbr_quad([0.0, 0.0, 1.0], unit_uvs(), material),
        &texture_cache(&[(MR_KEY, [255, 255, 255, 255])]),
    );
    assert!(
        luma(dielectric) > luma(metal) + 30.0,
        "the mr map's blue channel must scale metallic: dielectric={dielectric:?} \
         metal={metal:?}"
    );
    // Picking is unchanged: a PBR batch is a legacy per-batch draw, so the id
    // pass resolves it through the same pick key as an untextured mesh. (The key
    // is allocated per commit, so a second scene on one renderer owns a later
    // key: assert the *source*, not the ordinal.)
    let hit = renderer
        .pick_at(SIZE / 2, SIZE / 2)
        .expect("run the id pass")
        .expect("the quad covers the centre");
    assert!(hit.entity_key >= 1, "the resident batch owns a pick key");
    assert_eq!(
        hit.source.expect("exact single-source hit").entity,
        EntityId(9)
    );
}
#[test]
pub(crate) fn a_normal_map_changes_pixels_versus_the_flat_identity_normal() {
    let Some(gpu) = gpu_or_skip("normal map") else {
        return;
    };
    let mut renderer = init(&gpu);
    let flat = draw(
        &mut renderer,
        &pbr_quad([0.0, 0.0, 1.0], unit_uvs(), scalar(0.0, 0.5, [0.0; 3])),
        &DecodedImageCache::new(),
    );

    // A normal map that tilts the surface strongly toward +X (tangent space
    // `(1, 0, 0)`): the light is mostly +Z, so the mapped surface is much darker.
    let mut material = scalar(0.0, 0.5, [0.0; 3]);
    material.normal = Some(ResourceKey(NORMAL_KEY.to_owned()));
    let mapped = draw(
        &mut renderer,
        &pbr_quad([0.0, 0.0, 1.0], unit_uvs(), material),
        &texture_cache(&[(NORMAL_KEY, [255, 128, 128, 255])]),
    );

    assert!(
        (luma(flat) - luma(mapped)).abs() > 20.0,
        "a normal map must change the shaded pixels: flat={flat:?} mapped={mapped:?}"
    );
    assert_eq!(
        renderer.pbr_tangent_unavailable(),
        0,
        "a valid UV quad must produce a tangent frame (none is invented when it fails)"
    );
}
#[test]
pub(crate) fn metallic_one_differs_from_metallic_zero_under_the_same_light() {
    let Some(gpu) = gpu_or_skip("metallic response") else {
        return;
    };
    let mut renderer = init(&gpu);
    let dielectric = draw(
        &mut renderer,
        &pbr_quad([0.0, 0.0, 1.0], unit_uvs(), scalar(0.0, 0.5, [0.0; 3])),
        &DecodedImageCache::new(),
    );
    let metal = draw(
        &mut renderer,
        &pbr_quad([0.0, 0.0, 1.0], unit_uvs(), scalar(1.0, 0.5, [0.0; 3])),
        &DecodedImageCache::new(),
    );
    assert!(
        (luma(dielectric) - luma(metal)).abs() > 30.0,
        "metallic must change the response (diffuse removed, F0 = base): \
         dielectric={dielectric:?} metal={metal:?}"
    );
    assert!(
        luma(dielectric) > luma(metal),
        "a pure metal keeps only the specular lobe, so it is darker here: \
         dielectric={dielectric:?} metal={metal:?}"
    );
}
#[test]
pub(crate) fn emissive_is_visible_with_the_light_facing_away() {
    let Some(gpu) = gpu_or_skip("emissive") else {
        return;
    };
    let mut renderer = init(&gpu);
    // A `-Z` vertex normal cannot face the key light, and `metallic = 1` removes
    // the diffuse and ambient terms: without emission the surface is black.
    let dark = draw(
        &mut renderer,
        &pbr_quad([0.0, 0.0, -1.0], unit_uvs(), scalar(1.0, 1.0, [0.0; 3])),
        &DecodedImageCache::new(),
    );
    let mut material = scalar(1.0, 1.0, [1.0, 1.0, 0.0]);
    material.emissive_texture = Some(ResourceKey(EMISSIVE_KEY.to_owned()));
    let glowing = draw(
        &mut renderer,
        &pbr_quad([0.0, 0.0, -1.0], unit_uvs(), material),
        // The emissive map is a colour texture (sRGB), so white is full emission.
        &texture_cache(&[(EMISSIVE_KEY, [255, 255, 255, 255])]),
    );
    assert!(
        luma(dark) < 10.0,
        "an unlit metal with no emission must be black, got {dark:?}"
    );
    assert!(
        glowing[0] > 180 && glowing[1] > 180 && glowing[2] < 60,
        "emissive (yellow) must be visible without any incoming light, got {glowing:?}"
    );
}
#[test]
pub(crate) fn an_occlusion_map_darkens_the_surface() {
    let Some(gpu) = gpu_or_skip("occlusion") else {
        return;
    };
    let mut renderer = init(&gpu);
    let open = draw(
        &mut renderer,
        &pbr_quad([0.0, 0.0, 1.0], unit_uvs(), scalar(0.0, 0.5, [0.0; 3])),
        &DecodedImageCache::new(),
    );
    let mut material = scalar(0.0, 0.5, [0.0; 3]);
    material.occlusion_strength = 1.0;
    material.occlusion = Some(ResourceKey(OCCLUSION_KEY.to_owned()));
    let occluded = draw(
        &mut renderer,
        &pbr_quad([0.0, 0.0, 1.0], unit_uvs(), material),
        // `r = 0` with `strength = 1` gives `ao = 0`: diffuse and ambient vanish.
        &texture_cache(&[(OCCLUSION_KEY, [0, 0, 0, 255])]),
    );
    assert!(
        luma(open) - luma(occluded) > 40.0,
        "occlusion must darken the diffuse/ambient terms: open={open:?} occluded={occluded:?}"
    );
}
#[test]
pub(crate) fn degenerate_uvs_disable_the_normal_map_instead_of_inventing_a_tangent() {
    let Some(gpu) = gpu_or_skip("degenerate UV frame") else {
        return;
    };
    let mut renderer = init(&gpu);
    // All UVs identical: every triangle has zero UV area, so no tangent can be
    // derived. The batch still draws (the scalar factors are valid).
    let mut material = scalar(0.0, 0.5, [0.0; 3]);
    material.normal = Some(ResourceKey(NORMAL_KEY.to_owned()));
    let batch = pbr_quad([0.0, 0.0, 1.0], vec![[0.5, 0.5]; 4], material);
    let pixel = draw(
        &mut renderer,
        &batch,
        &texture_cache(&[(NORMAL_KEY, [255, 128, 128, 255])]),
    );
    assert!(
        pixel[3] > 0,
        "the batch must still be drawn (scalars are valid), got {pixel:?}"
    );
    assert_eq!(
        renderer.pbr_tangent_unavailable(),
        1,
        "the missing tangent frame is counted as `render.pbr.tangent_unavailable`"
    );
}

// --- procedural IBL (ADR-0044) ---------------------------------------------
/// The legacy `AMBIENT` floor, mirroring `mesh_pbr.wgsl`'s constant. Duplicated
/// deliberately: this is the ADR-0039 value the IBL-off branch must preserve.
pub(crate) const AMBIENT: f32 = 0.25;
/// The surface response with no incoming direct light and no environment.
///
/// A `-Z` vertex normal (the same fixture the emissive test uses) makes
/// `n_dot_l = 0`, so the diffuse and GGX lobes vanish; with `metallic = 1` the
/// legacy ambient term vanishes too (it is albedo-scaled). That isolates "what
/// does the environment contribute" from the direct-light maths — the reported
/// defect is exactly that an unlit metal is black without one.
pub(crate) fn unlit_metal() -> RenderBatch {
    pbr_quad([0.0, 0.0, -1.0], unit_uvs(), scalar(1.0, 0.35, [0.0; 3]))
}
/// sRGB-encode one linear channel the way the `Rgba8UnormSrgb` target does, so a
/// legacy expectation is stated in the readback's own units.
pub(crate) fn srgb_byte(linear: f32) -> f32 {
    let encoded = if linear <= 0.003_130_8 {
        linear * 12.92
    } else {
        1.055 * linear.powf(1.0 / 2.4) - 0.055
    };
    (encoded * 255.0).round()
}
/// The IBL display transform, mirrored from `mesh_pbr.wgsl`
/// (`IBL_EXPOSURE` + `tonemap_aces`). Duplicated deliberately: these are the
/// numbers ADR-0044 §6 fixes, and a test that re-derived them from the shader
/// could not notice the shader changing them.
pub(crate) const IBL_EXPOSURE: f32 = 0.72;
/// `tonemap_aces(x)` from `mesh_pbr.wgsl`: the ACES fit, clamped to `[0, 1]`.
pub(crate) fn aces(x: f32) -> f32 {
    let v = x * (2.51 * x + 0.03) / (x * (2.43 * x + 0.59) + 0.14);
    v.clamp(0.0, 1.0)
}
/// The readback byte a **scene-linear** IBL value must produce after the sRGB
/// encode: `rgb = tonemap_aces(scene * IBL_EXPOSURE)` runs before the write.
pub(crate) fn ibl_byte(scene_linear: f32) -> f32 {
    srgb_byte(aces(scene_linear * IBL_EXPOSURE))
}
