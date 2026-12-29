//! Offline WGSL validation (spec §5.2, audit F14).
//!
//! Every shader file is parsed and validated with the same `naga` version that
//! `wgpu 30.0.1` embeds, so a syntax or type error in a shader fails this test
//! without needing a GPU. This is static validation only: it does not compile
//! the pipelines or execute a draw.

use naga::valid::{Capabilities, ValidationFlags, Validator};

use cad_render_wgpu::{pick_id_shader_sources, IdTargetFormat};

fn validate_wgsl(name: &str, source: &str) -> Result<(), String> {
    let module = naga::front::wgsl::parse_str(source)
        .map_err(|e| format!("{name}: WGSL parse error: {}", e.emit_to_string(source)))?;
    let mut validator = Validator::new(ValidationFlags::all(), Capabilities::empty());
    validator
        .validate(&module)
        .map_err(|e| format!("{name}: WGSL validation error: {e:?}"))?;
    // A shader with no entry points would silently pass; require both stages.
    let has = |entry: &str, stage: naga::ShaderStage| {
        module
            .entry_points
            .iter()
            .any(|e| e.name == entry && e.stage == stage)
    };
    assert!(
        has("vs_main", naga::ShaderStage::Vertex),
        "{name}: missing vertex entry point vs_main"
    );
    assert!(
        has("fs_main", naga::ShaderStage::Fragment),
        "{name}: missing fragment entry point fs_main"
    );
    Ok(())
}

#[test]
fn line_shader_is_valid_wgsl() {
    validate_wgsl("line.wgsl", include_str!("../shaders/line.wgsl"))
        .expect("line shader must validate");
}

#[test]
fn line_instanced_shader_is_valid_wgsl() {
    validate_wgsl(
        "line_instanced.wgsl",
        include_str!("../shaders/line_instanced.wgsl"),
    )
    .expect("instanced line shader must validate");
}

#[test]
fn arc_shader_is_valid_wgsl() {
    validate_wgsl("arc.wgsl", include_str!("../shaders/arc.wgsl"))
        .expect("SDF conic shader must validate");
}

#[test]
fn mesh_shader_is_valid_wgsl() {
    validate_wgsl("mesh.wgsl", include_str!("../shaders/mesh.wgsl"))
        .expect("mesh shader must validate");
}

/// The solid mesh shader carries the per-batch alpha (`camera.tint.a`) into the
/// fragment output unchanged, so a translucent X-Ray body fill batch can reuse
/// the existing transparent mesh pipeline (alpha blending, depth write off,
/// back-to-front pass). Opaque fills have `tint.a == 1.0` and are unchanged.
#[test]
fn mesh_shader_carries_the_batch_alpha_into_the_fragment_output() {
    let source = include_str!("../shaders/mesh.wgsl");
    validate_wgsl("mesh.wgsl", source).expect("mesh shader must validate");
    assert!(
        source.contains("let shaded = flag_tint(vec4<f32>(lit, camera.tint.a), key);"),
        "the mesh fragment must take the batch alpha from camera.tint.a"
    );
    assert!(
        source.contains(
            "return vec4<f32>(fog_mix(ink_for_background(shaded.rgb), in.world_position), shaded.a);"
        ),
        "the fragment output must keep shaded.a (fog/ink-flip touch RGB only)"
    );
}

#[test]
fn mesh_merged_shader_is_valid_wgsl() {
    validate_wgsl(
        "mesh_merged.wgsl",
        include_str!("../shaders/mesh_merged.wgsl"),
    )
    .expect("merged mesh shader must validate");
}

#[test]
fn mesh_textured_shader_is_valid_wgsl() {
    validate_wgsl(
        "mesh_textured.wgsl",
        include_str!("../shaders/mesh_textured.wgsl"),
    )
    .expect("textured mesh shader must validate");
}

/// The PBR channel (ADR-0039 D6) must validate with `Capabilities::empty()`: it
/// uses only five `texture_2d<f32>` + one sampler, an integer flags texture and
/// plain vertex attributes, so it is WebGL2-safe (`vs_main`/`vs_flat` share one
/// `fs_main`).
#[test]
fn mesh_pbr_shader_is_valid_wgsl() {
    validate_wgsl("mesh_pbr.wgsl", include_str!("../shaders/mesh_pbr.wgsl"))
        .expect("PBR mesh shader must validate");
    let source = include_str!("../shaders/mesh_pbr.wgsl");
    for entry in ["fn vs_main", "fn vs_uv", "fn vs_flat", "fn fs_main"] {
        assert!(
            source.contains(entry),
            "mesh_pbr.wgsl: missing {entry} (every vertex layout shares fs_main)"
        );
    }
    assert!(
        !source.contains("var<storage"),
        "mesh_pbr.wgsl must stay WebGL2-safe: no storage buffers"
    );
    // The `Camera` uniform is the shared per-batch layout. Adding the procedural
    // IBL flag (ADR-0044) reuses the reserved `pbr_eye.w` word, so the declared
    // struct must stay 160 B with every preceding member at its old offset —
    // `UNIFORM_STRUCT_BYTES` and the 256 B dynamic-offset slot stride are derived
    // from this declaration.
    let module = naga::front::wgsl::parse_str(source)
        .expect("mesh_pbr.wgsl must parse for layout inspection");
    let (members, span) = module
        .types
        .iter()
        .find_map(|(_, ty)| match (ty.name.as_deref(), &ty.inner) {
            (Some("Camera"), naga::TypeInner::Struct { members, span }) => Some((members, *span)),
            _ => None,
        })
        .expect("mesh_pbr.wgsl must declare the `Camera` uniform struct");
    assert_eq!(
        span, 192,
        "the `Camera` uniform must stay 192 bytes (mat4x4 + 8 vec4: the PBR \
         payload plus the fog colour/range words)"
    );
    let offsets: Vec<u32> = members.iter().map(|member| member.offset).collect();
    assert_eq!(
        offsets,
        vec![0, 64, 80, 96, 112, 128, 144, 160, 176],
        "the `Camera` members must keep their offsets \
         (transform/tint/key_flags/light/pbr_factors/pbr_emissive/pbr_eye/fog_color/fog_range)"
    );
}

/// The two accelerated-tier shaders use vertex-stage storage buffers, so they
/// are **not** WebGL2-safe and are deliberately excluded from the GLSL ES 300
/// back-translation test below. They must still parse and validate as WGSL.
#[test]
fn pulled_shaders_are_valid_wgsl() {
    validate_wgsl(
        "line_pulled.wgsl",
        include_str!("../shaders/line_pulled.wgsl"),
    )
    .expect("pulled line shader must validate");
    validate_wgsl(
        "mesh_pulled.wgsl",
        include_str!("../shaders/mesh_pulled.wgsl"),
    )
    .expect("pulled mesh shader must validate");
}

#[test]
fn mask_shader_is_valid_wgsl() {
    validate_wgsl("mask.wgsl", include_str!("../shaders/mask.wgsl"))
        .expect("wipeout mask shader must validate");
}

#[test]
fn image_shader_is_valid_wgsl() {
    validate_wgsl("image.wgsl", include_str!("../shaders/image.wgsl"))
        .expect("image shader must validate");
}

/// The light-background ink flip is a **display-time** transform: the eight
/// colour shaders must apply it and the image / textured-mesh / id-pass / mask
/// shaders must not. Pinned by source contract because the rule is deliberately
/// textual and the uniform word it keys off (`light.a`) travels through every
/// pipeline.
///
/// A textured mesh is excluded on purpose: a base-colour map is authored art, not
/// near-white ink, so flipping it on a light background would recolour the
/// texture (ADR-0038 D9). The PBR channel **does** apply it, following
/// `mesh.wgsl`'s display convention (ADR-0039 D6): it is a lit surface channel
/// whose untextured output is the same kind of near-white ink. That means a PBR
/// surface with a near-white *scalar* albedo flips on a light background too — an
/// explicit display convention, not a material change.
#[test]
fn only_the_eight_colour_shaders_carry_the_light_background_ink_flip() {
    let with_flip = [
        ("line.wgsl", include_str!("../shaders/line.wgsl")),
        (
            "line_instanced.wgsl",
            include_str!("../shaders/line_instanced.wgsl"),
        ),
        (
            "line_pulled.wgsl",
            include_str!("../shaders/line_pulled.wgsl"),
        ),
        ("arc.wgsl", include_str!("../shaders/arc.wgsl")),
        ("mesh.wgsl", include_str!("../shaders/mesh.wgsl")),
        (
            "mesh_merged.wgsl",
            include_str!("../shaders/mesh_merged.wgsl"),
        ),
        (
            "mesh_pulled.wgsl",
            include_str!("../shaders/mesh_pulled.wgsl"),
        ),
        ("mesh_pbr.wgsl", include_str!("../shaders/mesh_pbr.wgsl")),
    ];
    for (name, source) in with_flip {
        assert!(
            source.contains("fn ink_for_background"),
            "{name}: missing the light-background ink transform"
        );
        assert!(
            source.contains("camera.light.a > 0.5"),
            "{name}: the transform must key off the per-frame light.a flag"
        );
        assert!(
            source.contains("min(rgb.r, min(rgb.g, rgb.b)) >= 0.75"),
            "{name}: only near-white ink (min channel >= 0.75) may flip"
        );
        // The transform is applied to the final colour, alpha preserved. The
        // universal tier also wraps it in the fog pass (`fog_mix(ink_for_background(..))`);
        // the vertex-pulling tier's `PullCamera` has no fog words yet.
        assert!(
            source.contains("fog_mix(ink_for_background(")
                || source.contains("vec4<f32>(ink_for_background("),
            "{name}: the transform must wrap the final RGB, keeping alpha"
        );
    }
    let without_flip = [
        ("image.wgsl", include_str!("../shaders/image.wgsl")),
        (
            "mesh_textured.wgsl",
            include_str!("../shaders/mesh_textured.wgsl"),
        ),
        ("mask.wgsl", include_str!("../shaders/mask.wgsl")),
        ("pick_arc.wgsl", include_str!("../shaders/pick_arc.wgsl")),
        (
            "pick_image.wgsl",
            include_str!("../shaders/pick_image.wgsl"),
        ),
        ("pick_line.wgsl", include_str!("../shaders/pick_line.wgsl")),
        (
            "pick_line_instanced.wgsl",
            include_str!("../shaders/pick_line_instanced.wgsl"),
        ),
        ("pick_mesh.wgsl", include_str!("../shaders/pick_mesh.wgsl")),
        (
            "pick_mesh_merged.wgsl",
            include_str!("../shaders/pick_mesh_merged.wgsl"),
        ),
    ];
    for (name, source) in without_flip {
        assert!(
            !source.contains("ink_for_background"),
            "{name}: images, masks and the id pass must not apply the ink flip"
        );
    }
}

/// The solid mesh pipelines (per-batch, flat-merged, vertex-pulled) must remap
/// a near-white *base* colour to a dark neutral value **before** lighting on a
/// light background. Flipping only the post-lighting colour catches just the
/// fully lit facets, so a white solid's top face turns black while its sides
/// stay near-white — a black-topped block. Remapping the base lets every facet
/// keep one diffuse shading range. The rule stays display-only (no stored
/// colour, scene-cache, pick/mask/image change), dark backgrounds keep the
/// exact old output, and the line/arc ink flip plus the PBR/textured shader
/// conventions are deliberately not touched.
#[test]
fn solid_mesh_shaders_remap_near_white_base_before_lighting() {
    let solid = [
        ("mesh.wgsl", include_str!("../shaders/mesh.wgsl")),
        (
            "mesh_merged.wgsl",
            include_str!("../shaders/mesh_merged.wgsl"),
        ),
        (
            "mesh_pulled.wgsl",
            include_str!("../shaders/mesh_pulled.wgsl"),
        ),
    ];
    for (name, source) in solid {
        assert!(
            source.contains("fn surface_for_background(base: vec3<f32>) -> vec3<f32>"),
            "{name}: missing the pre-lighting near-white base remap"
        );
        assert!(
            source.contains("camera.light.a > 0.5 && min(base.r, min(base.g, base.b)) >= 0.75"),
            "{name}: the remap must key off the frame's light.a flag and only touch near-white base colours"
        );
        assert!(
            source.contains("const LIGHT_BACKGROUND_SURFACE_SCALE: f32 = 0.2;"),
            "{name}: the remapped base must be a dark neutral value (0.2), not near-white"
        );
        let call = source
            .find("let base = surface_for_background(")
            .unwrap_or_else(|| panic!("{name}: base colour must be remapped before lighting"));
        let lit = source
            .find("let lit = base *")
            .unwrap_or_else(|| panic!("{name}: missing the lit expression"));
        assert!(
            call < lit,
            "{name}: the base remap must run before the diffuse lighting product"
        );
    }
    let untouched = [
        ("mesh_pbr.wgsl", include_str!("../shaders/mesh_pbr.wgsl")),
        (
            "mesh_textured.wgsl",
            include_str!("../shaders/mesh_textured.wgsl"),
        ),
        ("line.wgsl", include_str!("../shaders/line.wgsl")),
        (
            "line_instanced.wgsl",
            include_str!("../shaders/line_instanced.wgsl"),
        ),
        (
            "line_pulled.wgsl",
            include_str!("../shaders/line_pulled.wgsl"),
        ),
        ("arc.wgsl", include_str!("../shaders/arc.wgsl")),
    ];
    for (name, source) in untouched {
        assert!(
            !source.contains("surface_for_background"),
            "{name}: only the solid mesh shaders remap a near-white base; line/arc flip and the PBR/textured conventions stay as they were"
        );
    }
}

/// The id-pass shaders are *assembled*: `shaders/pick_*.wgsl` provide the
/// uniform, the vertex stage and `fs_key`, and a generated fragment tail declares
/// the entry point for the active id-target format. Validating the file alone
/// would therefore only prove the body parses; this validates the exact module
/// text the pipelines compile, for both id-target formats.
///
/// The list length is a **contract**: a textured mesh is picked through the same
/// `pick_mesh` id shader as an untextured one (the id pass ignores UV0/texture),
/// so adding a set of have-texture draw items must not add an id-pass class.
#[test]
fn id_pass_shaders_validate_for_both_target_formats() {
    for format in [IdTargetFormat::R32Uint, IdTargetFormat::PackedRgba8] {
        let sources = pick_id_shader_sources(format);
        assert_eq!(
            sources.len(),
            6,
            "every visible draw class needs an id-pass shader"
        );
        for (name, source) in sources {
            validate_wgsl(&format!("{name} ({})", format.as_str()), &source)
                .unwrap_or_else(|e| panic!("{e}"));
        }
    }
}

/// The five color shaders carry a selection-flags block — an integer
/// `texture_2d<u32>` `textureLoad`, a `discard`, and (for the instanced/merged
/// paths) a `flat u32` varying — that is claimed to be WebGL2-safe. WGSL
/// validation alone does not test that claim: the browser tier compiles GLSL ES
/// 3.00. Back-translate each color shader to GLSL ES 3.00 with the same naga
/// wgpu embeds, for both entry points, so the tier claim is tested, not assumed.
#[test]
fn color_shaders_back_translate_to_glsl_es_300() {
    let shaders = [
        ("line.wgsl", include_str!("../shaders/line.wgsl")),
        (
            "line_instanced.wgsl",
            include_str!("../shaders/line_instanced.wgsl"),
        ),
        ("arc.wgsl", include_str!("../shaders/arc.wgsl")),
        ("mesh.wgsl", include_str!("../shaders/mesh.wgsl")),
        (
            "mesh_merged.wgsl",
            include_str!("../shaders/mesh_merged.wgsl"),
        ),
        ("image.wgsl", include_str!("../shaders/image.wgsl")),
        (
            "mesh_textured.wgsl",
            include_str!("../shaders/mesh_textured.wgsl"),
        ),
        ("mesh_pbr.wgsl", include_str!("../shaders/mesh_pbr.wgsl")),
        ("mask.wgsl", include_str!("../shaders/mask.wgsl")),
    ];
    for (name, source) in shaders {
        let module = naga::front::wgsl::parse_str(source)
            .unwrap_or_else(|e| panic!("{name}: WGSL parse error: {}", e.emit_to_string(source)));
        let info = naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::empty(),
        )
        .validate(&module)
        .unwrap_or_else(|e| panic!("{name}: WGSL validation error: {e:?}"));
        // A pipeline declares one vertex entry point; each of `mesh_pbr.wgsl`'s
        // two layouts must independently back-translate.
        let entries: &[&str] = if name == "mesh_pbr.wgsl" {
            &["vs_main", "vs_uv", "vs_flat", "fs_main"]
        } else {
            &["vs_main", "fs_main"]
        };
        for entry in entries {
            let stage = if *entry == "fs_main" {
                naga::ShaderStage::Fragment
            } else {
                naga::ShaderStage::Vertex
            };
            let options = naga::back::glsl::Options {
                version: naga::back::glsl::Version::new_gles(300),
                ..Default::default()
            };
            let mut glsl = String::new();
            naga::back::glsl::Writer::new(
                &mut glsl,
                &module,
                &info,
                &options,
                &naga::back::glsl::PipelineOptions {
                    shader_stage: stage,
                    entry_point: entry.to_string(),
                    multiview: None,
                },
                naga::proc::BoundsCheckPolicies::default(),
            )
            .unwrap_or_else(|e| panic!("{name} {entry}: GLSL ES 300 writer error: {e:?}"))
            .write()
            .unwrap_or_else(|e| panic!("{name} {entry}: GLSL ES 300 write error: {e:?}"));
            assert!(
                glsl.contains("#version 300 es"),
                "{name} {entry}: expected a GLSL ES 300 header, got:\n{glsl}"
            );
        }
    }
}

#[test]
fn deliberately_broken_shader_fails_validation() {
    // Guards against the validator test being a no-op.
    let broken = r#"
@vertex
fn vs_main() -> @builtin(position) vec4<f32> {
    let x: i32 = 1.0;
    return vec4<f32>(0.0, 0.0, 0.0, 1.0);
}
@fragment
fn fs_main() -> @location(0) vec4<f32> { return vec4<f32>(1.0); }
"#;
    assert!(validate_wgsl("broken", broken).is_err());
}

/// The depth-only cast-shadow pass has no fragment stage by design: it writes
/// light-space depth only. Validate it separately from [`validate_wgsl`], which
/// requires both entry points for the visible colour shaders.
#[test]
fn shadow_depth_shader_is_valid_wgsl() {
    let source = include_str!("../shaders/shadow_mesh.wgsl");
    let module = naga::front::wgsl::parse_str(source)
        .map_err(|e| {
            format!(
                "shadow_mesh.wgsl: WGSL parse error: {}",
                e.emit_to_string(source)
            )
        })
        .expect("shadow depth shader must parse");
    naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::empty(),
    )
    .validate(&module)
    .expect("shadow depth shader must validate");
    assert!(
        module
            .entry_points
            .iter()
            .any(|e| e.name == "vs_main" && e.stage == naga::ShaderStage::Vertex),
        "shadow_mesh.wgsl: missing vertex entry point vs_main"
    );
    assert!(
        !module
            .entry_points
            .iter()
            .any(|e| e.stage == naga::ShaderStage::Fragment),
        "the shadow pass is depth-only: it must not declare a fragment stage"
    );
}

/// Every visible mesh shader (including the unlit textured channel, which binds
/// the group but does not consume it) declares the same group-2 shadow state:
/// one 80-byte per-object uniform, the depth map and a comparison sampler. The
/// shared `Camera` stays 192 bytes (pinned above); shadows never grow it.
#[test]
fn mesh_shaders_declare_the_eighty_byte_shadow_group() {
    let shaders = [
        ("mesh.wgsl", include_str!("../shaders/mesh.wgsl")),
        (
            "mesh_merged.wgsl",
            include_str!("../shaders/mesh_merged.wgsl"),
        ),
        (
            "mesh_textured.wgsl",
            include_str!("../shaders/mesh_textured.wgsl"),
        ),
        ("mesh_pbr.wgsl", include_str!("../shaders/mesh_pbr.wgsl")),
    ];
    for (name, source) in shaders {
        assert!(
            source.contains("@group(2) @binding(0) var<uniform> shadow"),
            "{name}: missing the group-2 shadow uniform"
        );
        assert!(
            source.contains("texture_depth_2d"),
            "{name}: missing the depth-map binding"
        );
        assert!(
            source.contains("sampler_comparison"),
            "{name}: missing the comparison sampler"
        );
        let module = naga::front::wgsl::parse_str(source)
            .unwrap_or_else(|e| panic!("{name}: parse error: {}", e.emit_to_string(source)));
        let (members, span) = module
            .types
            .iter()
            .find_map(|(_, ty)| match (ty.name.as_deref(), &ty.inner) {
                (Some("ShadowUniform"), naga::TypeInner::Struct { members, span }) => {
                    Some((members, *span))
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("{name}: must declare the `ShadowUniform` struct"));
        assert_eq!(span, 80, "{name}: the shadow uniform must be 80 bytes");
        let offsets: Vec<u32> = members.iter().map(|member| member.offset).collect();
        assert_eq!(offsets, vec![0, 64], "{name}: light_view_proj then params");
    }
    // The textured/PBR material textures moved off group 2 so every mesh
    // pipeline shares one shadow group index.
    for (name, source) in [
        (
            "mesh_textured.wgsl",
            include_str!("../shaders/mesh_textured.wgsl"),
        ),
        ("mesh_pbr.wgsl", include_str!("../shaders/mesh_pbr.wgsl")),
    ] {
        assert!(
            source.contains("@group(3) @binding(0) var"),
            "{name}: the material texture channel must be group 3"
        );
    }
}

#[test]
fn mesh_cluster_cull_shader_is_valid_compute_wgsl() {
    let source = include_str!("../shaders/mesh_cluster_cull.wgsl");
    let module = naga::front::wgsl::parse_str(source).expect("mesh cluster cull shader must parse");
    let mut validator = Validator::new(ValidationFlags::all(), Capabilities::empty());
    validator
        .validate(&module)
        .expect("mesh cluster cull shader must validate");
    assert!(
        module
            .entry_points
            .iter()
            .any(|e| e.name == "main" && e.stage == naga::ShaderStage::Compute),
        "mesh cluster cull shader must expose a compute entry point `main`"
    );
}
