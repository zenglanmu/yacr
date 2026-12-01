//! Real-GPU contract for the native cast-shadow pass.
//!
//! One ground quad and one elevated occluder are rendered twice with the same
//! document sun: once with `cast_shadows` off (the legacy frame) and once with it
//! on. The on-frame must darken a meaningful region of the ground while both
//! frames render successfully. The comparison covers the **merged-chunk** depth
//! pipeline and the **per-batch** depth pipeline.
//!
//! Requires a real adapter (P620/Vulkan). Run explicitly with
//! `cargo test -p cad-render-wgpu --lib cast_shadows_darken -- --ignored --test-threads=1`.
//! Without an adapter the test skips with a printed reason (never a pass).

use crate::headless::create_headless_gpu;
use crate::{BackendPreference, Camera3d, RenderTarget, Renderer};
use cad_domain::{DocumentId, EntityId, InstancePath, Point3, SelectionRef};
use cad_scene::{RenderBatch, RenderTopology};

const SIZE: u32 = 128;
const SUN: [f32; 3] = [0.35, -0.45, 0.82];

fn source(entity: u128) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity: EntityId(entity),
        instance: InstancePath::default(),
        sub_element: None,
    }
}

fn quad(entity: u128, half: f32, z: f32, color: [f32; 3]) -> RenderBatch {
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
            [-half, -half, z],
            [-half, half, z],
            [half, half, z],
            [half, -half, z],
        ],
        normals: vec![[0.0, 0.0, 1.0]; 4],
        colors: Vec::new(),
        indices: vec![[0, 2, 1], [0, 3, 2]],
        edges: Vec::new(),
        mirrored: false,
        alpha: 1.0,
        color,
        color_unresolved: false,
        lineweight: 0.0,
        lineweight_unresolved: true,
        linetype: cad_scene::LinetypePattern::continuous(),
        linetype_unresolved: true,
        sources: vec![source(entity)],
        draw_order: entity as i64,
        text_glyph: false,
    }
}

fn camera() -> Camera3d {
    Camera3d {
        eye: Point3 {
            x: 3.0,
            y: -4.0,
            z: 5.0,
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

/// Render the fixture once. Two headless devices are used (one per call) so the
/// cast-off frame cannot be polluted by a retained colour target.
fn render(merging: bool, cast: bool) -> Option<Vec<u8>> {
    let gpu = match create_headless_gpu(BackendPreference::Auto) {
        Ok(gpu) => gpu,
        Err(error) => {
            eprintln!("[cast-shadow-gpu] SKIP — no headless adapter ({error}); NOT a pass");
            return None;
        }
    };
    let mut renderer = Renderer::new(BackendPreference::Auto);
    renderer.set_mesh_merging(merging);
    renderer
        .initialize_with_device(gpu.device, gpu.queue)
        .expect("initialize headless renderer");
    let staged = renderer
        .prepare_upload_batches(&[
            // Ground: a large lit plane that can receive the shadow.
            quad(1, 4.0, 0.0, [0.85, 0.85, 0.85]),
            // Occluder: elevated above the ground, between it and the camera.
            quad(2, 0.8, 2.0, [0.85, 0.85, 0.85]),
        ])
        .expect("stage the shadow fixture");
    renderer
        .commit_upload(staged, 0)
        .expect("commit the shadow fixture");
    renderer.set_sun(Some(SUN));
    renderer.set_cast_shadows(cast);
    let target = RenderTarget::new(SIZE, SIZE);
    renderer
        .render_3d(camera(), &target)
        .unwrap_or_else(|error| panic!("cast={cast} merging={merging}: render failed: {error}"));
    Some(
        renderer
            .read_target_rgba()
            .expect("read back the frame")
            .pixels,
    )
}

fn darkened_pixels(off: &[u8], on: &[u8]) -> usize {
    let off = off.as_chunks::<4>().0;
    let on = on.as_chunks::<4>().0;
    off.iter()
        .zip(on.iter())
        .filter(|(off, on)| {
            let off_luma = u32::from(off[0]) + u32::from(off[1]) + u32::from(off[2]);
            let on_luma = u32::from(on[0]) + u32::from(on[1]) + u32::from(on[2]);
            on_luma + 24 < off_luma
        })
        .count()
}

#[test]
#[ignore = "hardware GPU: run explicitly on a real adapter (P620/Vulkan)"]
fn cast_shadows_darken_the_ground_under_an_occluder() {
    for merging in [true, false] {
        let Some(off) = render(merging, false) else {
            return;
        };
        let Some(on) = render(merging, true) else {
            return;
        };
        assert_eq!(off.len(), on.len());
        assert_eq!(off.len(), SIZE as usize * SIZE as usize * 4);
        // Both frames must be non-blank: the ground covers the centre.
        let centre = ((SIZE / 2) as usize * 4) + (SIZE / 2) as usize * SIZE as usize * 4;
        assert!(
            u32::from(off[centre]) + u32::from(off[centre + 1]) + u32::from(off[centre + 2]) > 0,
            "merging={merging}: the ground must be visible in the cast-off frame"
        );
        let darkened = darkened_pixels(&off, &on);
        assert!(
            darkened > 40,
            "merging={merging}: cast shadows must darken the ground under the occluder \
             (darkened {darkened} pixels)"
        );
    }
}
