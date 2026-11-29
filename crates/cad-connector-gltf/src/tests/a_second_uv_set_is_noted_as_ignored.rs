#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn a_second_uv_set_is_noted_as_ignored() {
    let png = png();
    let mut bin = Bin::default();
    let positions = bin.view(&position_bytes());
    let uvs0 = bin.view(&uv_bytes(&[[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]]));
    // The material names set 0; this set is simply not the one it samples.
    let uvs1 = bin.view(&uv_bytes(&[[0.5, 0.5], [0.5, 0.5], [0.5, 0.5]]));
    let indices = bin.view(&index_bytes());
    let image = bin.view(&png);
    let views = bin.views_json();
    let bytes = bin.bytes.len();
    let json = format!(
        r#"{{"asset":{{"version":"2.0"}},"scene":0,"scenes":[{{"nodes":[0]}}],
        "nodes":[{{"mesh":0}}],
        "meshes":[{{"primitives":[{{"attributes":{{"POSITION":{positions},
          "TEXCOORD_0":{uvs0},"TEXCOORD_1":{uvs1}}},"indices":{indices},"material":0}}]}}],
        "materials":[{{"pbrMetallicRoughness":{{"baseColorTexture":{{"index":0}}}}}}],
        "textures":[{{"source":0}}],
        "images":[{{"bufferView":{image},"mimeType":"image/png"}}],
        "accessors":[
          {{"bufferView":{positions},"componentType":5126,"count":3,"type":"VEC3",
            "min":[0.0,0.0,0.0],"max":[1.0,1.0,0.0]}},
          {{"bufferView":{uvs0},"componentType":5126,"count":3,"type":"VEC2"}},
          {{"bufferView":{uvs1},"componentType":5126,"count":3,"type":"VEC2"}},
          {{"bufferView":{indices},"componentType":5123,"count":3,"type":"SCALAR"}}
        ],
        "bufferViews":[{views}],
        "buffers":[{{"byteLength":{bytes}}}]}}"#
    );
    let drawing = import(glb(&json, &bin.bytes)).expect("the document imports");

    let meshes = meshes(&drawing);
    assert_eq!(
        meshes[0].uvs,
        vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]],
        "the set the material names is the one that is read"
    );
    assert!(meshes[0].texture.is_some());
    assert!(codes(&drawing).contains(&DIAG_UV_SET_IGNORED));
    // An ignored second set is a note, not a loss of this import.
    assert_eq!(drawing.report.completeness, Completeness::Complete);
}
#[test]
pub(crate) fn a_textured_primitive_with_vertex_colours_keeps_both() {
    let png = png();
    let (json, bin) = textured_triangle(Some([[0.5, 0.25, 0.0, 1.0]; 3]), TextureImage::Bin(&png));
    let drawing = import(glb(&json, &bin)).expect("the GLB imports");

    let meshes = meshes(&drawing);
    assert_eq!(meshes.len(), 1);
    let mesh = meshes[0];
    assert_eq!(mesh.uvs, vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]]);
    assert!(mesh.texture.is_some());
    assert_eq!(mesh.colors.len(), 3, "COLOR_0 is kept beside the texture");
    // `COLOR_0` still carries the composed colour; the texture multiplies into it
    // in the renderer, so it is not folded into the entity colour as well.
    assert_eq!(only_style(&drawing).color, cad_db::EntityColor::ByLayer);
    assert_eq!(drawing.report.completeness, Completeness::Complete);
}
// Sampler wrap: the renderer samples REPEAT, so any other declaration is named.
#[test]
pub(crate) fn a_non_repeat_sampler_wrap_is_named_not_reinterpreted() {
    let png = png();
    let (json, bin) = textured_triangle(None, TextureImage::Bin(&png));
    let json = with_sampler(&json, r#"{"wrapS":33071,"wrapT":33071}"#);
    let drawing = import(glb(&json, &bin)).expect("the textured primitive still imports");

    assert!(meshes(&drawing)[0].texture.is_some(), "the texture imports");
    assert!(
        codes(&drawing).contains(&DIAG_SAMPLER_WRAP_NOT_IMPORTED),
        "a declared ClampToEdge wrap must be reported, not silently treated as REPEAT"
    );
    let diagnostic = drawing
        .report
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == DIAG_SAMPLER_WRAP_NOT_IMPORTED)
        .expect("the wrap diagnostic is present");
    assert!(
        diagnostic.message.contains("baseColorTexture")
            && diagnostic.message.contains("33071")
            && diagnostic.message.contains("REPEAT"),
        "the diagnostic must name the slot, the declared wrap and the REPEAT the \
         renderer actually samples: {}",
        diagnostic.message
    );
    assert!(matches!(
        drawing.report.completeness,
        Completeness::Partial(_)
    ));
}
#[test]
pub(crate) fn a_repeat_or_absent_sampler_wrap_is_not_reported() {
    // glTF 2.0's default is REPEAT; a `{}` sampler and a document with no
    // `samplers` array both mean exactly what the renderer already does.
    let png = png();
    let (json, bin) = textured_triangle(None, TextureImage::Bin(&png));

    let empty_sampler = with_sampler(&json, "{}");
    let drawing = import(glb(&empty_sampler, &bin)).expect("an empty sampler imports");
    assert!(
        !codes(&drawing).contains(&DIAG_SAMPLER_WRAP_NOT_IMPORTED),
        "an empty sampler is glTF's REPEAT default and must not be reported"
    );
    assert_eq!(drawing.report.completeness, Completeness::Complete);

    // An explicit `10497` is the same declaration spelled out.
    let explicit_repeat = with_sampler(&json, r#"{"wrapS":10497,"wrapT":10497}"#);
    let drawing = import(glb(&explicit_repeat, &bin)).expect("an explicit REPEAT imports");
    assert!(!codes(&drawing).contains(&DIAG_SAMPLER_WRAP_NOT_IMPORTED));

    // No sampler at all: the default REPEAT, nothing to report.
    let drawing = import(glb(&json, &bin)).expect("a sampler-free document imports");
    assert!(!codes(&drawing).contains(&DIAG_SAMPLER_WRAP_NOT_IMPORTED));
    assert_eq!(drawing.report.completeness, Completeness::Complete);
}
/// Point `textures[0]` at sampler 0 and add the given `samplers` array.
pub(crate) fn with_sampler(json: &str, samplers: &str) -> String {
    let textures = r#""textures":[{"source":0}]"#;
    assert!(
        json.contains(textures),
        "the fixture must carry exactly one sampler-free texture"
    );
    json.replace(
        textures,
        &format!(r#""textures":[{{"sampler":0,"source":0}}],"samplers":[{samplers}]"#),
    )
}
