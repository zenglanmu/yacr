#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn lines_batch_has_no_triangles_or_normals() {
    let mut cache = SceneCache::default();
    let rep = line_representation(
        1,
        vec![
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
        ],
    );
    let delta = cache.build(&rep, stamp()).unwrap();
    let batch = &delta.added[0];
    assert_eq!(batch.topology, RenderTopology::Lines);
    assert!(batch.normals.is_empty());
    assert!(batch.indices.is_empty());
    assert_eq!(batch.triangle_count(), 0);
}
#[test]
pub(crate) fn line_topologies_do_not_consume_the_triangle_budget() {
    let mut cache = SceneCache::default();
    let mut points = unit_points();
    points.extend(unit_points());
    points.extend(unit_points());
    let delta = cache
        .build(&line_representation(1, points), stamp())
        .unwrap();
    let mut batch = delta.added[0].clone();
    let budget = FrameBudget {
        max_vertices: 6,
        max_triangles: 0,
        max_bytes: usize::MAX,
    };
    for topology in [RenderTopology::Lines, RenderTopology::MeshEdges] {
        batch.topology = topology;
        assert_eq!(batch.triangle_count(), 0);
        let mut usage = FrameUsage::default();
        budget
            .charge(&mut usage, batch.vertices.len(), batch.triangle_count())
            .unwrap();
        assert_eq!(usage.vertices, 6);
        assert_eq!(usage.triangles, 0);
    }
    // Non-indexed mesh batches retain their triangle-list fallback.
    batch.topology = RenderTopology::Mesh;
    assert_eq!(batch.triangle_count(), 2);
}

// ---- UV0 / base-colour texture (ADR-0038 D8) ----------------------------
/// A canonical document texture key (`<32 lowercase hex>.png`).
pub(crate) const TEXTURE_KEY: &str = "4c2f2e0a5f3d9b7c1e8a6d4b2c0f9e71.png";
pub(crate) fn textured_quad() -> Mesh {
    let mut mesh = quad();
    mesh.uvs = vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    mesh.texture = Some(TEXTURE_KEY.to_owned());
    mesh
}
#[test]
pub(crate) fn mesh_batch_carries_uvs_and_a_resource_key_for_a_textured_mesh() {
    let delta = SceneCache::default()
        .build(&mesh_representation(1, textured_quad()), stamp())
        .unwrap();
    let batch = &delta.added[0];
    assert_eq!(
        batch.uvs,
        vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]
    );
    assert_eq!(batch.uvs.len(), batch.vertices.len());
    assert_eq!(
        batch.texture.as_ref().map(|key| key.as_str()),
        Some(TEXTURE_KEY),
        "the domain String key is converted to a ResourceKey at the scene boundary"
    );
}
#[test]
pub(crate) fn untextured_mesh_uploads_no_uv_stream_even_when_it_carries_uvs() {
    // UVs without a texture cannot be sampled by any pipeline, so the batch
    // keeps the untextured form: both fields empty. This is a documented
    // sanitisation, not a silent loss of a drawable attribute.
    let mut mesh = quad();
    mesh.uvs = vec![[0.0, 0.0]; 4];
    let delta = SceneCache::default()
        .build(&mesh_representation(1, mesh), stamp())
        .unwrap();
    let batch = &delta.added[0];
    assert!(batch.uvs.is_empty());
    assert!(batch.texture.is_none());
    assert_eq!(
        batch.upload_size_bytes(),
        4 * 12 * 3 + 2 * 12 + 8 * 12,
        "no UV bytes are charged for an untextured batch"
    );
}
#[test]
pub(crate) fn a_texture_with_misaligned_or_invalid_uvs_is_sanitised_not_panicked() {
    // Wrong count: the domain requires one UV per vertex.
    let mut wrong_count = quad();
    wrong_count.uvs = vec![[0.0, 0.0], [1.0, 0.0]];
    wrong_count.texture = Some(TEXTURE_KEY.to_owned());
    let delta = SceneCache::default()
        .build(&mesh_representation(1, wrong_count), stamp())
        .unwrap();
    assert!(delta.added[0].uvs.is_empty());
    assert!(delta.added[0].texture.is_none());

    // A non-finite UV can never reach the GPU as NaN.
    let mut nan_uv = quad();
    nan_uv.uvs = vec![[f64::NAN, 0.0]; 4];
    nan_uv.texture = Some(TEXTURE_KEY.to_owned());
    let delta = SceneCache::default()
        .build(&mesh_representation(2, nan_uv), stamp())
        .unwrap();
    assert!(delta.added[0].uvs.is_empty());
    assert!(delta.added[0].texture.is_none());

    // An unsafe key is refused by the same defensive filter (cad-db validation
    // is the authority; the scene is the last line).
    let mut bad_key = quad();
    bad_key.uvs = vec![[0.0, 0.0]; 4];
    bad_key.texture = Some("../escape.png".to_owned());
    let delta = SceneCache::default()
        .build(&mesh_representation(3, bad_key), stamp())
        .unwrap();
    assert!(delta.added[0].uvs.is_empty());
    assert!(delta.added[0].texture.is_none());
}
#[test]
pub(crate) fn textured_mesh_upload_bytes_and_cpu_bytes_charge_the_uv_stream() {
    let delta = SceneCache::default()
        .build(&mesh_representation(1, textured_quad()), stamp())
        .unwrap();
    let batch = &delta.added[0];
    // positions + normals + colours (4 × 12 each) + indices (2 × 12) + edges
    // (8 × 12: the 4 boundary segments) + UVs (4 × 8).
    assert_eq!(
        batch.upload_size_bytes(),
        4 * 12 * 3 + 2 * 12 + 8 * 12 + 4 * 8
    );
    assert_eq!(batch.vertex_bytes(), 4 * 12 * 2 + 8 * 12 + 4 * 8);
    // `approx_bytes` counts the streams the cache actually holds (the batch has
    // no per-vertex colour stream) plus the UV0 stream.
    assert_eq!(batch.approx_bytes(), (4 + 4 + 8) * 12 + 2 * 12 + 4 * 8);
}
#[test]
pub(crate) fn mesh_texture_keys_are_deduplicated_and_sorted() {
    let other_key = "0f1e2d3c4b5a69788796a5b4c3d2e1f0.jpg";
    let mut second = quad();
    second.uvs = vec![[0.0, 0.0]; 4];
    second.texture = Some(other_key.to_owned());
    let representation = DisplayRepresentation {
        fragments: [
            mesh_representation(1, textured_quad()),
            mesh_representation(2, textured_quad()),
            mesh_representation(3, second),
            mesh_representation(4, quad()),
        ]
        .into_iter()
        .flat_map(|rep| rep.fragments)
        .collect(),
        completeness: Completeness::Complete,
        diagnostics: Vec::new(),
    };
    let mut cache = SceneCache::default();
    let delta = cache.build(&representation, stamp()).unwrap();
    let keys = mesh_texture_keys(delta.added.iter());
    assert_eq!(
        keys.iter().map(|key| key.as_str()).collect::<Vec<_>>(),
        vec![other_key, TEXTURE_KEY],
        "untextured batches contribute nothing; keys are deduped and sorted"
    );
    cache.publish(delta, &stamp()).unwrap();
    assert_eq!(cache.mesh_texture_keys(), keys);
}

// ---- PBR channels (ADR-0039 D6) -----------------------------------------
pub(crate) const MR_KEY: &str = "11111111111111111111111111111111.png";
pub(crate) const NORMAL_KEY: &str = "22222222222222222222222222222222.jpg";
pub(crate) const EMISSIVE_KEY: &str = "33333333333333333333333333333333.png";
pub(crate) const OCCLUSION_KEY: &str = "44444444444444444444444444444444.png";
pub(crate) fn pbr_material() -> cad_domain::MeshPbr {
    cad_domain::MeshPbr {
        metallic: 0.25,
        roughness: 0.5,
        emissive: [0.5, 0.25, 0.0],
        occlusion_strength: 0.75,
        metallic_roughness_texture: Some(MR_KEY.to_owned()),
        normal_texture: Some(NORMAL_KEY.to_owned()),
        emissive_texture: Some(EMISSIVE_KEY.to_owned()),
        occlusion_texture: Some(OCCLUSION_KEY.to_owned()),
    }
}
pub(crate) fn pbr_quad() -> Mesh {
    let mut mesh = textured_quad();
    mesh.pbr = Some(pbr_material());
    mesh
}
#[test]
pub(crate) fn mesh_batch_carries_the_converted_pbr_material() {
    let delta = SceneCache::default()
        .build(&mesh_representation(1, pbr_quad()), stamp())
        .unwrap();
    let batch = &delta.added[0];
    let pbr = batch
        .pbr
        .as_ref()
        .expect("the material survives conversion");
    assert_eq!(pbr.metallic, 0.25);
    assert_eq!(pbr.roughness, 0.5);
    assert_eq!(pbr.emissive, [0.5, 0.25, 0.0]);
    assert_eq!(pbr.occlusion_strength, 0.75);
    assert_eq!(
        pbr.metallic_roughness.as_ref().map(|k| k.as_str()),
        Some(MR_KEY)
    );
    assert_eq!(pbr.normal.as_ref().map(|k| k.as_str()), Some(NORMAL_KEY));
    assert_eq!(
        pbr.emissive_texture.as_ref().map(|k| k.as_str()),
        Some(EMISSIVE_KEY)
    );
    assert_eq!(
        pbr.occlusion.as_ref().map(|k| k.as_str()),
        Some(OCCLUSION_KEY)
    );
    assert_eq!(
        batch.texture.as_ref().map(|k| k.as_str()),
        Some(TEXTURE_KEY)
    );
    assert_eq!(batch.uvs.len(), batch.vertices.len());
}
#[test]
pub(crate) fn a_pbr_material_with_bad_or_out_of_range_factors_is_dropped_whole() {
    for break_it in [
        |pbr: &mut cad_domain::MeshPbr| pbr.metallic = 1.5,
        |pbr: &mut cad_domain::MeshPbr| pbr.roughness = f64::NAN,
        |pbr: &mut cad_domain::MeshPbr| pbr.occlusion_strength = -0.1,
        |pbr: &mut cad_domain::MeshPbr| pbr.emissive = [0.0, f64::INFINITY, 0.0],
    ] {
        let mut mesh = pbr_quad();
        let mut pbr = pbr_material();
        break_it(&mut pbr);
        mesh.pbr = Some(pbr);
        let delta = SceneCache::default()
            .build(&mesh_representation(1, mesh), stamp())
            .unwrap();
        assert!(
            delta.added[0].pbr.is_none(),
            "an unrepresentable factor drops the whole material, never a clamped guess"
        );
        // The base-colour texture channel is independent and still drawable.
        assert!(delta.added[0].texture.is_some());
    }
}
#[test]
pub(crate) fn a_pbr_texture_without_uvs_is_dropped_but_the_scalar_factors_survive() {
    let mut mesh = quad();
    // No UV stream at all: no PBR map can be sampled from UV0.
    mesh.pbr = Some(pbr_material());
    let delta = SceneCache::default()
        .build(&mesh_representation(1, mesh), stamp())
        .unwrap();
    let batch = &delta.added[0];
    let pbr = batch
        .pbr
        .as_ref()
        .expect("the scalar factors are UV-independent and survive");
    assert_eq!(pbr.metallic, 0.25);
    assert!(
        !pbr.has_textures(),
        "every PBR texture slot needs a UV stream; all four are dropped"
    );
    assert!(batch.uvs.is_empty());

    // A misaligned UV stream drops the maps the same way.
    let mut misaligned = pbr_quad();
    misaligned.uvs = vec![[0.0, 0.0], [1.0, 0.0]];
    let delta = SceneCache::default()
        .build(&mesh_representation(2, misaligned), stamp())
        .unwrap();
    let pbr = delta.added[0].pbr.as_ref().expect("scalars survive");
    assert!(!pbr.has_textures());
    assert!(delta.added[0].uvs.is_empty());

    // An unsafe PBR key is refused by the same defensive filter.
    let mut bad_key = pbr_quad();
    bad_key.pbr.as_mut().unwrap().normal_texture = Some("../escape.png".to_owned());
    let delta = SceneCache::default()
        .build(&mesh_representation(3, bad_key), stamp())
        .unwrap();
    let pbr = delta.added[0].pbr.as_ref().expect("scalars survive");
    assert!(pbr.normal.is_none(), "an unsafe key never reaches the GPU");
    assert!(pbr.metallic_roughness.is_some());
}
#[test]
pub(crate) fn pbr_material_bytes_charge_the_keys_and_the_tangent_stream() {
    let delta = SceneCache::default()
        .build(&mesh_representation(1, pbr_quad()), stamp())
        .unwrap();
    let batch = &delta.added[0];
    let pbr = batch.pbr.as_ref().expect("material");
    let key_bytes = [MR_KEY, NORMAL_KEY, EMISSIVE_KEY, OCCLUSION_KEY]
        .iter()
        .map(|key| key.len())
        .sum::<usize>();
    // The normal map needs a `Float32x4` tangent per vertex.
    let tangent_bytes = batch.vertices.len() * 16;
    assert_eq!(pbr.key_bytes(), key_bytes);
    // ADR-0044: a PBR mesh emits no triangle-derived edge overlay, so the
    // geometry term is positions + normals + colours + indices + UV0 only.
    let geometry = 4 * 12 * 3 + 2 * 12 + 4 * 8;
    assert_eq!(
        batch.upload_size_bytes(),
        geometry + key_bytes + tangent_bytes,
        "a PBR batch uploads its tangent stream and charges its key strings"
    );
    assert_eq!(
        batch.vertex_bytes(),
        4 * 12 * 2 + 4 * 8 + key_bytes + tangent_bytes
    );
    assert_eq!(
        batch.approx_bytes(),
        (4 + 4) * 12 + 2 * 12 + 4 * 8 + key_bytes + tangent_bytes
    );

    // A material without a normal map needs no tangent frame.
    let mut scalar_only = quad();
    scalar_only.pbr = Some(cad_domain::MeshPbr {
        metallic: 1.0,
        roughness: 0.2,
        ..cad_domain::MeshPbr::default()
    });
    let delta = SceneCache::default()
        .build(&mesh_representation(2, scalar_only), stamp())
        .unwrap();
    let batch = &delta.added[0];
    assert!(
        !batch.pbr.as_ref().expect("material").needs_tangents(),
        "no normal map, no tangent frame"
    );
    // With no texture channel active, nothing samples UV0, so the batch keeps
    // the untextured form and uploads no UV stream either. Its PBR material is
    // still a shaded surface, so it too carries no edge overlay (ADR-0044).
    assert!(batch.uvs.is_empty());
    assert_eq!(batch.upload_size_bytes(), 4 * 12 * 3 + 2 * 12);
}
#[test]
pub(crate) fn mesh_texture_keys_collect_the_base_colour_and_all_four_pbr_keys() {
    let delta = SceneCache::default()
        .build(&mesh_representation(1, pbr_quad()), stamp())
        .unwrap();
    let keys = mesh_texture_keys(delta.added.iter());
    let names = keys.iter().map(|key| key.as_str()).collect::<Vec<_>>();
    let mut expected = vec![TEXTURE_KEY, MR_KEY, NORMAL_KEY, EMISSIVE_KEY, OCCLUSION_KEY];
    expected.sort_unstable();
    assert_eq!(names, expected, "all five keys, deduped and sorted");
}

// ---- PBR meshes carry no triangle-derived wireframe (ADR-0044) ----------
