#![allow(unused_imports, unused_macros)]
use super::*;

/// A one-triangle PBR document with UV0 and one image behind every slot.
pub(crate) fn pbr_document() -> Vec<u8> {
    let png = round_trip_png();
    let mut bin = Vec::new();
    for position in [[0.0f32, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]] {
        for component in position {
            bin.extend_from_slice(&component.to_le_bytes());
        }
    }
    let uvs_offset = bin.len();
    for uv in [[0.0f32, 0.0], [1.0, 0.0], [0.0, 1.0]] {
        for component in uv {
            bin.extend_from_slice(&component.to_le_bytes());
        }
    }
    let indices_offset = bin.len();
    for index in [0u16, 1, 2] {
        bin.extend_from_slice(&index.to_le_bytes());
    }
    let image_offset = bin.len();
    bin.extend_from_slice(&png);

    let json = format!(
        r#"{{"asset":{{"version":"2.0"}},"scene":0,"scenes":[{{"nodes":[0]}}],
        "nodes":[{{"mesh":0}}],
        "meshes":[{{"primitives":[{{"attributes":{{"POSITION":0,"TEXCOORD_0":1}},
          "indices":2,"material":0}}]}}],
        "materials":[{{"pbrMetallicRoughness":{{"metallicFactor":0.25,
          "roughnessFactor":0.75,"metallicRoughnessTexture":{{"index":0}}}},
          "normalTexture":{{"index":0}},
          "occlusionTexture":{{"index":0,"strength":0.6}},
          "emissiveTexture":{{"index":0}},
          "emissiveFactor":[0.1,0.2,0.3]}}],
        "textures":[{{"source":0}}],
        "images":[{{"bufferView":3,"mimeType":"image/png"}}],
        "accessors":[
          {{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3",
            "min":[0.0,0.0,0.0],"max":[1.0,1.0,0.0]}},
          {{"bufferView":1,"componentType":5126,"count":3,"type":"VEC2"}},
          {{"bufferView":2,"componentType":5123,"count":3,"type":"SCALAR"}}
        ],
        "bufferViews":[
          {{"buffer":0,"byteOffset":0,"byteLength":36}},
          {{"buffer":0,"byteOffset":{uvs_offset},"byteLength":24}},
          {{"buffer":0,"byteOffset":{indices_offset},"byteLength":6}},
          {{"buffer":0,"byteOffset":{image_offset},"byteLength":{}}}
        ],
        "buffers":[{{"byteLength":{}}}]}}"#,
        png.len(),
        bin.len()
    );

    let mut json = json.as_bytes().to_vec();
    while !json.len().is_multiple_of(4) {
        json.push(b' ');
    }
    while !bin.len().is_multiple_of(4) {
        bin.push(0);
    }
    let total = 12 + 8 + json.len() + 8 + bin.len();
    let mut out = Vec::with_capacity(total);
    out.extend_from_slice(b"glTF");
    out.extend_from_slice(&2u32.to_le_bytes());
    out.extend_from_slice(&(total as u32).to_le_bytes());
    out.extend_from_slice(&(json.len() as u32).to_le_bytes());
    out.extend_from_slice(b"JSON");
    out.extend_from_slice(&json);
    out.extend_from_slice(&(bin.len() as u32).to_le_bytes());
    out.extend_from_slice(b"BIN\0");
    out.extend_from_slice(&bin);
    out
}
pub(crate) fn assert_close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-6,
        "expected {expected}, got {actual}"
    );
}
#[test]
pub(crate) fn import_export_import_keeps_every_pbr_channel() {
    let first = import_bytes(pbr_document());
    let original = imported_mesh(&first)
        .pbr
        .clone()
        .expect("the fixture declares PBR");

    let output = export(GltfContainer::Glb, &first.database);
    assert!(
        matches!(output.report.completeness, Completeness::Complete),
        "the imported channels are all writable: {:?}",
        output.report.completeness
    );

    let second = import_bytes(output.bytes);
    let round_tripped = imported_mesh(&second)
        .pbr
        .clone()
        .expect("the export still declares PBR");

    assert_close(round_tripped.metallic, original.metallic);
    assert_close(round_tripped.roughness, original.roughness);
    for (actual, expected) in round_tripped.emissive.into_iter().zip(original.emissive) {
        assert_close(actual, expected);
    }
    assert_close(
        round_tripped.occlusion_strength,
        original.occlusion_strength,
    );
    // The keys are content addressed, so the same image returns the same key.
    for (actual, expected) in [
        (
            &round_tripped.metallic_roughness_texture,
            &original.metallic_roughness_texture,
        ),
        (&round_tripped.normal_texture, &original.normal_texture),
        (&round_tripped.emissive_texture, &original.emissive_texture),
        (
            &round_tripped.occlusion_texture,
            &original.occlusion_texture,
        ),
    ] {
        assert_eq!(
            actual, expected,
            "a channel key changed across the round trip"
        );
        assert!(actual.is_some(), "every channel of the fixture is present");
    }
}
