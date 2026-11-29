#![allow(unused_imports, unused_macros)]
use super::*;

/// A convex clip still fans in stored order, byte for byte: the concave path
/// (one convex fragment per ear) cannot change the convex output.
#[test]
pub(crate) fn a_four_vertex_convex_clip_keeps_the_fan_bytes() {
    use cad_representation::ImageVertex;
    use std::sync::Arc;
    let clip: Arc<[ImageVertex]> = Arc::from(
        vec![
            ImageVertex {
                position: Point3 {
                    x: 1.0,
                    y: 2.0,
                    z: 0.0,
                },
                uv: [0.0, 0.0],
            },
            ImageVertex {
                position: Point3 {
                    x: 3.0,
                    y: 2.0,
                    z: 0.0,
                },
                uv: [1.0, 0.0],
            },
            ImageVertex {
                position: Point3 {
                    x: 3.0,
                    y: 5.0,
                    z: 0.0,
                },
                uv: [1.0, 1.0],
            },
            ImageVertex {
                position: Point3 {
                    x: 1.0,
                    y: 5.0,
                    z: 0.0,
                },
                uv: [0.0, 1.0],
            },
        ]
        .into_boxed_slice(),
    );
    let batch = ImageBatch {
        resource: ResourceKey("texture".into()),
        transform: Transform3::identity(),
        clip: Some(clip),
        alpha: 1.0,
        draw_order: 0,
        sources: Vec::new(),
        adjust: ImageAdjust::default(),
    };
    let (vertices, indices) = image_quad_vertices(&batch);
    assert_eq!(vertices.len(), 4 * 20);
    assert_eq!(indices, vec![0, 1, 2, 0, 2, 3]);
    let mut expected = Vec::with_capacity(4 * 20);
    for component in [1.0f32, 2.0, 0.0, 0.0, 1.0] {
        expected.extend_from_slice(&component.to_le_bytes());
    }
    for component in [3.0f32, 2.0, 0.0, 1.0, 1.0] {
        expected.extend_from_slice(&component.to_le_bytes());
    }
    for component in [3.0f32, 5.0, 0.0, 1.0, 0.0] {
        expected.extend_from_slice(&component.to_le_bytes());
    }
    for component in [1.0f32, 5.0, 0.0, 0.0, 0.0] {
        expected.extend_from_slice(&component.to_le_bytes());
    }
    assert_eq!(vertices, expected);
}
#[test]
pub(crate) fn cad_clear_color_is_pure_black_opaque() {
    // The React host requires the CAD render target to clear to actual pure
    // black (not a DOM overlay); this is the default for every space.
    let color = CAD_CLEAR_COLOR;
    assert_eq!(
        (color.r, color.g, color.b, color.a),
        (0.0, 0.0, 0.0, 1.0),
        "the CAD render target clears to pure opaque black"
    );
}
#[test]
pub(crate) fn the_frame_input_carries_the_clear_colour_the_renderer_uses() {
    // This is the value `Renderer::render` consumes: `render_with_projection`
    // reads it for the colour attachment's clear **and** for the wipeout-mask
    // tint, so nothing else can name a second background.
    let target = RenderTarget::new(8, 8);
    assert_eq!(
        target.clear_color(),
        [0.0, 0.0, 0.0, 1.0],
        "a caller that supplies nothing keeps the documented black"
    );

    let target = RenderTarget::new(8, 8).with_clear_color([1.0, 0.5, 0.25, 1.0]);
    assert_eq!(
        target.clear_color(),
        [1.0, 0.5, 0.25, 1.0],
        "the supplied colour is the frame's clear, untouched"
    );

    // A bad caller is clamped/neutralised rather than allowed to poison the
    // clear with a NaN or an out-of-range channel.
    let target = RenderTarget::new(8, 8).with_clear_color([f32::NAN, -1.0, 2.0, 0.5]);
    assert_eq!(target.clear_color(), [0.0, 0.0, 1.0, 0.5]);
}
#[test]
pub(crate) fn background_lightness_rule_is_linear_luminance_strictly_above_half() {
    // Black is dark; pure white is light.
    assert!(!background_is_light([0.0, 0.0, 0.0, 1.0]));
    assert!(background_is_light([1.0, 1.0, 1.0, 1.0]));
    // Linear mid-grey is exactly the 0.5 boundary and the comparison is strict,
    // so it is documented as *not* light.
    assert!(!background_is_light([0.5, 0.5, 0.5, 1.0]));
    // Just above the boundary is light.
    assert!(background_is_light([0.51, 0.51, 0.51, 1.0]));
    // Rec. 709 weights: a pure-green background is lighter than pure red/blue.
    assert!(background_is_light([0.0, 0.75, 0.0, 1.0]));
    assert!(!background_is_light([1.0, 0.0, 0.0, 1.0]));
    // Alpha is irrelevant to the decision.
    assert!(background_is_light([1.0, 1.0, 1.0, 0.0]));
}
#[test]
pub(crate) fn background_lightness_rejects_non_finite_channels() {
    // A bad caller can never make the ink flip engage: NaN/inf is "not light".
    assert!(!background_is_light([f32::NAN, 1.0, 1.0, 1.0]));
    assert!(!background_is_light([1.0, f32::NAN, 1.0, 1.0]));
    assert!(!background_is_light([1.0, 1.0, f32::NAN, 1.0]));
    assert!(!background_is_light([f32::INFINITY, 1.0, 1.0, 1.0]));
    assert!(!background_is_light([1.0, f32::NEG_INFINITY, 1.0, 1.0]));
}
#[test]
pub(crate) fn the_light_uniform_gets_the_background_flag_without_moving_rgb() {
    let light = [0.25, -0.5, 1.0, 0.0];
    // Black background: the reserved word stays 0 and the direction is verbatim.
    assert_eq!(
        light_with_background_flag(light, [0.0, 0.0, 0.0, 1.0]),
        [0.25, -0.5, 1.0, 0.0]
    );
    // White background: only `.a` flips to 1.
    assert_eq!(
        light_with_background_flag(light, [1.0, 1.0, 1.0, 1.0]),
        [0.25, -0.5, 1.0, 1.0]
    );
    // Whatever the incoming reserved word was, it is replaced (never carried).
    assert_eq!(
        light_with_background_flag([0.0, 0.0, 1.0, 7.0], [1.0, 1.0, 1.0, 1.0]),
        [0.0, 0.0, 1.0, 1.0]
    );
}
#[test]
pub(crate) fn uniform_page_stays_within_the_default_binding_limit() {
    // WebGPU defaults: 64 KiB uniform binding limit, 256-byte offset alignment.
    let limits = wgpu::Limits::default();
    let (slot_size, slots) = uniform_layout_params(&limits);
    assert_eq!(
        slot_size, 256,
        "the struct is padded to the offset alignment"
    );
    assert_eq!(slots, 256, "64 KiB / 256 B = 256 slots per page");
    assert!(
        slots as u64 * u64::from(slot_size) <= limits.max_uniform_buffer_binding_size,
        "a whole page must remain a legal uniform binding"
    );
}
#[test]
pub(crate) fn uniform_slot_size_follows_the_offset_alignment() {
    // A backend with a larger offset alignment must still get aligned slots.
    let limits = wgpu::Limits {
        min_uniform_buffer_offset_alignment: 512,
        ..Default::default()
    };
    let (slot_size, _) = uniform_layout_params(&limits);
    assert_eq!(slot_size, 512);
    assert_eq!(slot_size % limits.min_uniform_buffer_offset_alignment, 0);
    // An adapter reporting a very large binding size is still capped.
    let huge = wgpu::Limits {
        max_uniform_buffer_binding_size: u64::MAX,
        ..Default::default()
    };
    let (_, slots) = uniform_layout_params(&huge);
    assert_eq!(slots, MAX_UNIFORM_SLOTS_PER_PAGE);
}
#[test]
pub(crate) fn slot_location_picks_page_and_offset_across_buffers() {
    // 3 slots per page at a 256-byte stride.
    assert_eq!(slot_location(0, 3, 256), (0, 0));
    assert_eq!(slot_location(2, 3, 256), (0, 512));
    // Slot 3 is the first slot of the *second* shared buffer.
    assert_eq!(slot_location(3, 3, 256), (1, 0));
    assert_eq!(slot_location(259, 256, 256), (1, 3 * 256));
}
#[test]
pub(crate) fn the_id_target_probe_prefers_r32uint_when_the_spec_guarantees_it_renderable() {
    // The WebGPU spec's guaranteed format features list `R32Uint` as a render
    // attachment, so a device that enabled no optional feature still gets the
    // single-channel id target. A device that did not would take the packed
    // fallback, which the headless tests exercise through the override hook.
    assert_eq!(
        Renderer::id_format_for_features(wgpu::Features::empty()),
        IdTargetFormat::R32Uint
    );
    assert_eq!(
        IdTargetFormat::R32Uint.texture_format(),
        wgpu::TextureFormat::R32Uint
    );
    assert_eq!(
        IdTargetFormat::PackedRgba8.texture_format(),
        wgpu::TextureFormat::Rgba8Unorm
    );
    assert_eq!(IdTargetFormat::R32Uint.as_str(), "r32uint");
    assert_eq!(IdTargetFormat::PackedRgba8.as_str(), "packed-rgba8");
    // A renderer with no device has no id target format.
    assert!(Renderer::default().id_target_format().is_none());
}
#[test]
pub(crate) fn the_uniform_struct_carries_the_light_without_moving_the_slot_stride() {
    // `mat4x4` (64) + tint `vec4<f32>` (16) + key_flags `vec4<u32>` (16) +
    // light `vec4<f32>` (16) + the ADR-0039 PBR words (3 × 16) + the fog words
    // (2 × 16) = 192.
    assert_eq!(UNIFORM_STRUCT_BYTES, 192);
    // The dynamic-offset slot stride stays at the 256-byte alignment, so the
    // per-page slot count is unchanged by the extra field.
    let (slot_size, slots) = uniform_layout_params(&wgpu::Limits::default());
    assert_eq!(slot_size, 256);
    assert_eq!(slots, 256);
    let uniform = uniform_bytes(
        &[1.0; 16],
        [0.25, 0.5, 0.75, 1.0],
        [7, INSTANCE_FLAG_OPAQUE, 0, 0],
        [0.0, 0.0, 1.0, 0.0],
    );
    assert_eq!(uniform.len(), UNIFORM_STRUCT_BYTES as usize);
    // Word 16..20 = tint, 20..24 = key/flags, 24..28 = light (little-endian
    // words).
    assert_eq!(
        f32::from_le_bytes(uniform[64..68].try_into().unwrap()),
        0.25
    );
    assert_eq!(u32::from_le_bytes(uniform[80..84].try_into().unwrap()), 7);
    assert_eq!(
        u32::from_le_bytes(uniform[84..88].try_into().unwrap()),
        INSTANCE_FLAG_OPAQUE
    );
    assert_eq!(
        f32::from_le_bytes(uniform[96..100].try_into().unwrap()),
        0.0
    );
    assert_eq!(
        f32::from_le_bytes(uniform[100..104].try_into().unwrap()),
        0.0
    );
    assert_eq!(
        f32::from_le_bytes(uniform[104..108].try_into().unwrap()),
        1.0
    );
    assert_eq!(
        f32::from_le_bytes(uniform[108..112].try_into().unwrap()),
        0.0
    );
    // The non-PBR path writes the default PBR payload: zero factors, no channel
    // enabled, no emissive and no eye (ADR-0039 D6).
    let pbr_default = uniform_bytes_pbr(
        &[1.0; 16],
        [0.25, 0.5, 0.75, 1.0],
        [7, INSTANCE_FLAG_OPAQUE, 0, 0],
        [0.0, 0.0, 1.0, 0.0],
        PbrUniforms::default(),
        [0.0; 3],
        [0.0; 8],
    );
    assert_eq!(
        &pbr_default[..112],
        &uniform[..112],
        "the prefix is unchanged"
    );
    let pbr = uniform_bytes_pbr(
        &[1.0; 16],
        [1.0; 4],
        [7, 0, 0, 0],
        [0.0, 0.0, 1.0, 0.0],
        PbrUniforms {
            metallic: 0.25,
            roughness: 0.5,
            occlusion_strength: 0.75,
            channels: PBR_CHANNEL_BASE_COLOUR | PBR_CHANNEL_NORMAL,
            emissive: [0.125, 0.25, 0.5],
            ibl: false,
        },
        [10.0, 20.0, 30.0],
        [0.0; 8],
    );
    // Word 28..32 = factors + channel bits, 32..36 = emissive, 36..40 = eye.
    assert_eq!(f32::from_le_bytes(pbr[112..116].try_into().unwrap()), 0.25);
    assert_eq!(f32::from_le_bytes(pbr[116..120].try_into().unwrap()), 0.5);
    assert_eq!(f32::from_le_bytes(pbr[120..124].try_into().unwrap()), 0.75);
    assert_eq!(
        f32::from_le_bytes(pbr[124..128].try_into().unwrap()) as u32,
        PBR_CHANNEL_BASE_COLOUR | PBR_CHANNEL_NORMAL,
        "channel bits ride an exactly-representable float word"
    );
    assert_eq!(f32::from_le_bytes(pbr[128..132].try_into().unwrap()), 0.125);
    assert_eq!(f32::from_le_bytes(pbr[132..136].try_into().unwrap()), 0.25);
    assert_eq!(f32::from_le_bytes(pbr[136..140].try_into().unwrap()), 0.5);
    assert_eq!(f32::from_le_bytes(pbr[144..148].try_into().unwrap()), 10.0);
    assert_eq!(f32::from_le_bytes(pbr[152..156].try_into().unwrap()), 30.0);
    // Word 35 stays reserved/zero and word 39 is the procedural-IBL flag
    // (`Camera.pbr_eye.w`, ADR-0044). This payload has it off.
    assert_eq!(
        u32::from_le_bytes(pbr[140..144].try_into().unwrap()),
        0,
        "word 35 (`pbr_emissive.w`) is reserved and must stay zero"
    );
    assert_eq!(
        u32::from_le_bytes(pbr[156..160].try_into().unwrap()),
        0.0f32.to_bits(),
        "an IBL-off payload writes 0.0 into `pbr_eye.w`"
    );
    // The non-PBR path writes zero everywhere past the shared prefix, so its
    // `pbr_eye.w` is exactly the legacy `0.0` bit pattern too.
    assert_eq!(u32::from_le_bytes(uniform[140..144].try_into().unwrap()), 0);
    assert_eq!(
        u32::from_le_bytes(uniform[156..160].try_into().unwrap()),
        0.0f32.to_bits()
    );
    // IBL on: exactly one float word flips, `pbr_eye.w` = 1.0, and the struct
    // size/slot stride are untouched.
    let ibl_payload = PbrUniforms {
        metallic: 0.25,
        roughness: 0.5,
        occlusion_strength: 0.75,
        channels: PBR_CHANNEL_BASE_COLOUR | PBR_CHANNEL_NORMAL,
        emissive: [0.125, 0.25, 0.5],
        ibl: true,
    };
    let ibl = uniform_bytes_pbr(
        &[1.0; 16],
        [1.0; 4],
        [7, 0, 0, 0],
        [0.0, 0.0, 1.0, 0.0],
        ibl_payload,
        [10.0, 20.0, 30.0],
        [0.0; 8],
    );
    assert_eq!(ibl.len(), UNIFORM_STRUCT_BYTES as usize);
    assert_eq!(ibl.len(), pbr.len());
    assert_eq!(
        u32::from_le_bytes(ibl[156..160].try_into().unwrap()),
        1.0f32.to_bits(),
        "`ibl: true` writes 1.0 into `pbr_eye.w`"
    );
    assert_eq!(
        u32::from_le_bytes(ibl[140..144].try_into().unwrap()),
        0,
        "the IBL flag never moves into the reserved word 35"
    );
    assert_eq!(
        &ibl[..156],
        &pbr[..156],
        "only `pbr_eye.w` differs between IBL on and off for the same payload"
    );
    let (slot_size_ibl, slots_ibl) = uniform_layout_params(&wgpu::Limits::default());
    assert_eq!(slot_size_ibl, slot_size);
    assert_eq!(slots_ibl, slots);
}
