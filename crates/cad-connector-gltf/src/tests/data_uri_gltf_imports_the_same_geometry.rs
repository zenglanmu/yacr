#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn data_uri_gltf_imports_the_same_geometry() {
    let payload = base64::engine::general_purpose::STANDARD.encode(binary());
    let buffer =
        format!(r#"{{"byteLength":42,"uri":"data:application/octet-stream;base64,{payload}"}}"#);
    let bytes = triangle_json(TRIANGLE_PRIMITIVE, &buffer).into_bytes();
    assert!(sniff(&bytes), "a JSON glTF object must be sniffed");

    let drawing = import(bytes).expect("the .gltf imports");
    let meshes = meshes(&drawing);
    assert_eq!(meshes.len(), 1);
    assert_eq!(meshes[0].vertices.len(), 3);
    assert_eq!(meshes[0].triangles, vec![[0, 1, 2]]);
    assert_eq!(
        meshes[0].vertices[2],
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0
        }
    );
}
#[test]
pub(crate) fn external_buffer_is_refused_by_name() {
    let buffer = r#"{"byteLength":42,"uri":"mesh.bin"}"#;
    let bytes = triangle_json(TRIANGLE_PRIMITIVE, buffer).into_bytes();
    match import(bytes) {
        Err(CadError::Unsupported(message)) => {
            assert!(
                message.contains(DIAG_EXTERNAL_BUFFER),
                "unexpected refusal message: {message}"
            );
            assert!(message.contains("mesh.bin"));
        }
        Err(other) => panic!("expected an explicit refusal, got {other:?}"),
        Ok(_) => panic!("expected an explicit refusal, got a successful import"),
    }
}
#[test]
pub(crate) fn document_without_a_scene_is_refused() {
    let bytes = br#"{"asset":{"version":"2.0"}}"#.to_vec();
    match import(bytes) {
        Err(CadError::Unsupported(message)) => {
            assert!(
                message.contains(DIAG_NO_SCENE),
                "unexpected refusal message: {message}"
            );
        }
        Err(other) => panic!("expected a no-scene refusal, got {other:?}"),
        Ok(_) => panic!("expected a no-scene refusal, got a successful import"),
    }
}
#[test]
pub(crate) fn triangle_strip_primitive_is_skipped_as_partial() {
    // A strip beside a triangle: the triangle is imported, the strip is a
    // reported loss and the completeness verdict is Partial.
    let primitives = format!("{TRIANGLE_PRIMITIVE},{STRIP_PRIMITIVE}");
    let bytes = glb(
        &triangle_json(&primitives, r#"{"byteLength":42}"#),
        &binary(),
    );
    let drawing = import(bytes).expect("the mixed document imports");

    assert_eq!(drawing.database.entity_count(), 1);
    assert!(
        matches!(drawing.report.completeness, Completeness::Partial(_)),
        "a skipped primitive must make the import partial"
    );
    assert!(codes(&drawing).contains(&DIAG_PRIMITIVE_MODE_UNSUPPORTED));
}
#[test]
pub(crate) fn descriptor_names_both_directions() {
    assert_eq!(DESCRIPTOR_GLTF.id, "gltf");
    assert_eq!(DESCRIPTOR_GLTF.extensions, &["gltf", "glb"]);
    assert!(DESCRIPTOR_GLTF.import.is_some());
    let export = DESCRIPTOR_GLTF.export.expect("the glTF writer is declared");
    assert_eq!(export.level, FidelityLevel::L1);
    assert!(export.lossy);
    assert_eq!(export.versions, "glTF 2.0 (GLB + JSON .gltf)");
}
#[test]
pub(crate) fn sniff_rejects_other_formats() {
    assert!(!sniff(b"o tri\nv 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n"));
    let mut stl = vec![0u8; 80];
    stl.extend_from_slice(&0u32.to_le_bytes());
    assert!(!sniff(&stl));
    assert!(!sniff(b"AC1032\x00\x00\x00\x00"));
    assert!(!sniff(br#"{"format":"dxf"}"#));

    // A version-1 GLB is not glTF 2.0.
    let mut glb_v1 = b"glTF".to_vec();
    glb_v1.extend_from_slice(&1u32.to_le_bytes());
    glb_v1.extend_from_slice(&0u32.to_le_bytes());
    assert!(!sniff(&glb_v1));

    assert!(sniff(
        &triangle_json(TRIANGLE_PRIMITIVE, r#"{"byteLength":42}"#).into_bytes()
    ));
}
#[test]
pub(crate) fn a_primitive_without_a_material_keeps_the_layer_colour() {
    // `primitive.material()` invents the glTF default material (white) for a
    // primitive that names none; that is a format default, not an authored
    // colour, so it must not become an explicit white entity.
    let bytes = glb(
        &triangle_json(TRIANGLE_PRIMITIVE, r#"{"byteLength":42}"#),
        &binary(),
    );
    let drawing = import(bytes).expect("the GLB imports");

    let style = only_style(&drawing);
    assert_eq!(style.color, cad_db::EntityColor::ByLayer);
    assert_eq!(style.transparency, cad_db::EntityTransparency::ByLayer);
    assert!(!codes(&drawing).contains(&DIAG_MATERIAL_IGNORED));
    assert_eq!(drawing.report.completeness, Completeness::Complete);
}
#[test]
pub(crate) fn vertex_colours_without_a_material_keep_their_authored_linear_value() {
    // No material means the glTF default factor `[1, 1, 1]`: the vertex colour
    // is stored as authored, and the entity keeps the layer colour.
    let bytes = glb(
        &color_document_json(COLORED_PRIMITIVE, None),
        &colored_binary([[0.5, 0.5, 0.5, 1.0]; 3]),
    );
    let drawing = import(bytes).expect("the GLB imports");

    let meshes = meshes(&drawing);
    assert_eq!(meshes.len(), 1);
    let expected = crate::scene::linear_to_srgb_byte(0.5);
    for color in &meshes[0].colors {
        for channel in color {
            let delta = i32::from(*channel) - i32::from(expected);
            assert!(
                delta.abs() <= 1,
                "linear 0.5 must store sRGB {expected}, got {color:?}"
            );
        }
    }
    assert_eq!(only_style(&drawing).color, cad_db::EntityColor::ByLayer);
    assert_eq!(drawing.report.completeness, Completeness::Complete);
}
#[test]
pub(crate) fn vertex_colours_are_multiplied_by_the_material_factor() {
    // glTF 2.0: `COLOR_0` multiplies `baseColorFactor`. Linear 0.5 times linear
    // 0.5 is linear 0.25, encoded to sRGB exactly once.
    let material = r#"{"pbrMetallicRoughness":{"baseColorFactor":[0.5,0.5,0.5,1.0]}}"#;
    let bytes = glb(
        &color_document_json(COLORED_MATERIAL_PRIMITIVE, Some(material)),
        &colored_binary([[0.5, 0.5, 0.5, 1.0]; 3]),
    );
    let drawing = import(bytes).expect("the GLB imports");

    let meshes = meshes(&drawing);
    assert_eq!(meshes.len(), 1);
    let expected = crate::scene::linear_to_srgb_byte(0.25);
    for color in &meshes[0].colors {
        for channel in color {
            let delta = i32::from(*channel) - i32::from(expected);
            assert!(
                delta.abs() <= 1,
                "linear 0.25 must store sRGB {expected}, got {color:?}"
            );
        }
    }
    // The factor is baked into `COLOR_0`, so no second colour channel is stored.
    assert_eq!(only_style(&drawing).color, cad_db::EntityColor::ByLayer);
    // Multiplying the factor in is the format's own composition, not a loss.
    assert_eq!(drawing.report.completeness, Completeness::Complete);
    assert!(!codes(&drawing).contains(&DIAG_MATERIAL_IGNORED));
}
#[test]
pub(crate) fn an_opaque_material_ignores_the_factor_alpha() {
    let material = r#"{"pbrMetallicRoughness":{"baseColorFactor":[0.5,0.25,0.0,0.5]},
            "alphaMode":"OPAQUE"}"#;
    let bytes = glb(
        &document_json(MATERIAL_PRIMITIVE, Some(material), r#"{"byteLength":42}"#),
        &binary(),
    );
    let drawing = import(bytes).expect("the GLB imports");

    let style = only_style(&drawing);
    assert_eq!(
        style.color,
        cad_db::EntityColor::Explicit([188, 137, 0]),
        "the named material's RGB factor stays explicit"
    );
    assert_eq!(
        style.transparency,
        cad_db::EntityTransparency::Explicit(1.0),
        "alphaMode OPAQUE must ignore baseColorFactor[3]"
    );
    assert_eq!(drawing.report.completeness, Completeness::Complete);
}
#[test]
pub(crate) fn a_blend_material_keeps_an_alpha_below_one() {
    let material = r#"{"pbrMetallicRoughness":{"baseColorFactor":[1.0,1.0,1.0,0.5]},
            "alphaMode":"BLEND"}"#;
    let bytes = glb(
        &document_json(MATERIAL_PRIMITIVE, Some(material), r#"{"byteLength":42}"#),
        &binary(),
    );
    let drawing = import(bytes).expect("the GLB imports");

    assert_eq!(
        only_style(&drawing).transparency,
        cad_db::EntityTransparency::Explicit(0.5)
    );
    assert_eq!(drawing.report.completeness, Completeness::Complete);
}
#[test]
pub(crate) fn a_mask_material_is_imported_opaque_and_reported() {
    let material = r#"{"pbrMetallicRoughness":{"baseColorFactor":[1.0,1.0,1.0,0.5]},
            "alphaMode":"MASK","alphaCutoff":0.4}"#;
    let bytes = glb(
        &document_json(MATERIAL_PRIMITIVE, Some(material), r#"{"byteLength":42}"#),
        &binary(),
    );
    let drawing = import(bytes).expect("the GLB imports");

    assert_eq!(
        only_style(&drawing).transparency,
        cad_db::EntityTransparency::Explicit(1.0),
        "a cutout mask cannot be represented; the entity is opaque"
    );
    assert!(codes(&drawing).contains(&DIAG_ALPHA_MASK_NOT_IMPORTED));
    assert!(
        matches!(drawing.report.completeness, Completeness::Partial(_)),
        "an unrepresentable cutout must make the import partial"
    );
}
#[test]
pub(crate) fn a_non_2x_asset_version_is_refused_by_name() {
    let bytes = br#"{"asset":{"version":"1.0"}}"#.to_vec();
    match import(bytes) {
        Err(CadError::Unsupported(message)) => assert!(
            message.contains(DIAG_UNSUPPORTED_VERSION),
            "unexpected refusal message: {message}"
        ),
        Err(other) => panic!("expected a version refusal, got {other:?}"),
        Ok(_) => panic!("expected a version refusal, got a successful import"),
    }
    // A missing version is the same refusal, never a 2.0 assumption.
    match import(br#"{"asset":{}}"#.to_vec()) {
        Err(CadError::Unsupported(message)) => {
            assert!(message.contains(DIAG_UNSUPPORTED_VERSION))
        }
        Err(other) => panic!("expected a version refusal, got {other:?}"),
        Ok(_) => panic!("expected a version refusal, got a successful import"),
    }
}
#[test]
pub(crate) fn a_glb_with_a_non_2x_json_version_is_refused() {
    // The container header says version 2, but the JSON `asset.version` does
    // not: the embedded document is what decides.
    let json =
        triangle_json(TRIANGLE_PRIMITIVE, r#"{"byteLength":42}"#).replace("\"2.0\"", "\"1.0\"");
    let bytes = glb(&json, &binary());
    match import(bytes) {
        Err(CadError::Unsupported(message)) => assert!(
            message.contains(DIAG_UNSUPPORTED_VERSION),
            "unexpected refusal message: {message}"
        ),
        Err(other) => panic!("expected a version refusal, got {other:?}"),
        Ok(_) => panic!("expected a version refusal, got a successful import"),
    }
}
#[test]
pub(crate) fn a_glb_base_colour_texture_is_imported_with_its_uvs() {
    let png = png();
    let (json, bin) = textured_triangle(None, TextureImage::Bin(&png));
    let drawing = import(glb(&json, &bin)).expect("the textured GLB imports");

    assert_eq!(drawing.database.entity_count(), 1);
    let meshes = meshes(&drawing);
    assert_eq!(meshes.len(), 1);
    let mesh = meshes[0];
    // Authored values, in the authored order: UVs are surface parameters, so the
    // CAD frame conversion never touches them.
    assert_eq!(mesh.uvs, vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]]);
    let key = mesh
        .texture
        .clone()
        .expect("the base-colour texture is referenced");
    let bytes = drawing
        .database
        .texture(&key)
        .expect("the texture bytes belong to the document");
    assert_eq!(bytes.as_ref(), png.as_slice());

    // A texture that really was imported is not a loss in any form.
    let codes = codes(&drawing);
    assert!(!codes.contains(&DIAG_TEXTURE_NOT_IMPORTED));
    assert!(!codes.contains(&DIAG_UVS_DROPPED));
    assert_eq!(drawing.report.completeness, Completeness::Complete);
}
#[test]
pub(crate) fn a_data_uri_image_imports_the_same_texture() {
    let png = png();
    let payload = base64::engine::general_purpose::STANDARD.encode(&png);
    let entry = format!(r#"{{"uri":"data:image/png;base64,{payload}"}}"#);
    let (json, bin) = textured_triangle(None, TextureImage::Entry(entry));
    let json = with_data_uri_buffer(&json, &bin);
    let drawing = import(json.into_bytes()).expect("the textured .gltf imports");

    let meshes = meshes(&drawing);
    assert_eq!(meshes.len(), 1);
    assert_eq!(meshes[0].uvs, vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]]);
    let key = meshes[0]
        .texture
        .clone()
        .expect("the base-colour texture is referenced");
    let bytes = drawing
        .database
        .texture(&key)
        .expect("the texture bytes belong to the document");
    assert_eq!(bytes.as_ref(), png.as_slice());
    assert_eq!(drawing.report.completeness, Completeness::Complete);
}
#[test]
pub(crate) fn an_external_image_keeps_uvs_and_reports_the_missing_bytes() {
    let entry = r#"{"uri":"tex.png"}"#.to_string();
    let (json, bin) = textured_triangle(None, TextureImage::Entry(entry));
    let drawing = import(glb(&json, &bin)).expect("the geometry still imports");

    let meshes = meshes(&drawing);
    assert_eq!(meshes.len(), 1);
    let mesh = meshes[0];
    assert_eq!(mesh.vertices.len(), 3, "geometry is kept");
    assert_eq!(
        mesh.uvs,
        vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]],
        "UVs are kept even though the bytes are unavailable"
    );
    assert_eq!(mesh.texture, None);
    assert!(drawing.database.textures().next().is_none());

    let codes = codes(&drawing);
    assert!(codes.contains(&DIAG_EXTERNAL_IMAGE));
    assert!(codes.contains(&DIAG_TEXTURE_NOT_IMPORTED));
    assert!(matches!(
        drawing.report.completeness,
        Completeness::Partial(_)
    ));
}
#[test]
pub(crate) fn a_uv_count_mismatch_drops_the_uv_set_and_the_texture() {
    let png = png();
    let mut bin = Bin::default();
    let positions = bin.view(&position_bytes());
    // Four pairs for three vertices: the set cannot describe the geometry.
    let uvs = bin.view(&uv_bytes(&[[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]]));
    let indices = bin.view(&index_bytes());
    let image = bin.view(&png);
    let views = bin.views_json();
    let bytes = bin.bytes.len();
    let json = format!(
        r#"{{"asset":{{"version":"2.0"}},"scene":0,"scenes":[{{"nodes":[0]}}],
        "nodes":[{{"mesh":0}}],
        "meshes":[{{"primitives":[{{"attributes":{{"POSITION":{positions},"TEXCOORD_0":{uvs}}},
          "indices":{indices},"material":0}}]}}],
        "materials":[{{"pbrMetallicRoughness":{{"baseColorTexture":{{"index":0}}}}}}],
        "textures":[{{"source":0}}],
        "images":[{{"bufferView":{image},"mimeType":"image/png"}}],
        "accessors":[
          {{"bufferView":{positions},"componentType":5126,"count":3,"type":"VEC3",
            "min":[0.0,0.0,0.0],"max":[1.0,1.0,0.0]}},
          {{"bufferView":{uvs},"componentType":5126,"count":4,"type":"VEC2"}},
          {{"bufferView":{indices},"componentType":5123,"count":3,"type":"SCALAR"}}
        ],
        "bufferViews":[{views}],
        "buffers":[{{"byteLength":{bytes}}}]}}"#
    );
    let drawing = import(glb(&json, &bin.bytes)).expect("the geometry still imports");

    let meshes = meshes(&drawing);
    assert_eq!(meshes.len(), 1);
    let mesh = meshes[0];
    assert_eq!(mesh.vertices.len(), 3, "the geometry is kept");
    assert!(mesh.uvs.is_empty(), "the UV set is dropped as a whole");
    assert_eq!(mesh.texture, None);
    // No orphan image: the texture was never registered.
    assert!(drawing.database.textures().next().is_none());

    assert!(codes(&drawing).contains(&DIAG_UVS_DROPPED));
    assert!(!codes(&drawing).contains(&DIAG_TEXTURE_NOT_IMPORTED));
    assert!(matches!(
        drawing.report.completeness,
        Completeness::Partial(_)
    ));
}
