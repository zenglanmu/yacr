#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) const TRIANGLE_PRIMITIVE: &str = r#"{"attributes":{"POSITION":0},"indices":1}"#;
pub(crate) const STRIP_PRIMITIVE: &str = r#"{"attributes":{"POSITION":0},"indices":1,"mode":5}"#;
pub(crate) const MATERIAL_PRIMITIVE: &str =
    r#"{"attributes":{"POSITION":0},"indices":1,"material":0}"#;
pub(crate) const COLORED_PRIMITIVE: &str =
    r#"{"attributes":{"POSITION":0,"COLOR_0":1},"indices":2}"#;
pub(crate) const COLORED_MATERIAL_PRIMITIVE: &str =
    r#"{"attributes":{"POSITION":0,"COLOR_0":1},"indices":2,"material":0}"#;
pub(crate) fn request(bytes: Vec<u8>) -> ImportRequest {
    ImportRequest {
        document: DocumentId(1),
        database: DatabaseId(1),
        bytes: Arc::from(bytes.into_boxed_slice()),
        limits: ImportLimits::default(),
        generation: 0,
        xref: None,
    }
}
pub(crate) fn import(bytes: Vec<u8>) -> cad_domain::CadResult<ImportedDrawing> {
    GltfImporter::new().import(&request(bytes), &|| false)
}
/// Three f32 positions (0,0,0), (1,0,0), (0,1,0) followed by three u16
/// indices 0,1,2 — 36 + 6 = 42 bytes for buffer 0.
pub(crate) fn binary() -> Vec<u8> {
    let mut bytes = Vec::new();
    for position in [[0.0f32, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]] {
        for component in position {
            bytes.extend_from_slice(&component.to_le_bytes());
        }
    }
    for index in [0u16, 1, 2] {
        bytes.extend_from_slice(&index.to_le_bytes());
    }
    assert_eq!(bytes.len(), 42);
    bytes
}
/// One scene, one node, one mesh whose primitives are supplied by the caller.
pub(crate) fn triangle_json(primitives: &str, buffer: &str) -> String {
    document_json(primitives, None, buffer)
}
/// Three f32 positions, three `VEC4` linear colours and three u16 indices —
/// 36 + 48 + 6 = 90 bytes for buffer 0.
pub(crate) fn colored_binary(colors: [[f32; 4]; 3]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for position in [[0.0f32, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]] {
        for component in position {
            bytes.extend_from_slice(&component.to_le_bytes());
        }
    }
    for color in colors {
        for component in color {
            bytes.extend_from_slice(&component.to_le_bytes());
        }
    }
    for index in [0u16, 1, 2] {
        bytes.extend_from_slice(&index.to_le_bytes());
    }
    assert_eq!(bytes.len(), 90);
    bytes
}
/// The same document shape as [`document_json`], with a linear `COLOR_0`
/// accessor (index 1) beside `POSITION` (index 0) and the indices (index 2).
pub(crate) fn color_document_json(primitives: &str, materials: Option<&str>) -> String {
    let materials = materials
        .map(|block| format!(",\n        \"materials\":[{block}]"))
        .unwrap_or_default();
    format!(
        r#"{{"asset":{{"version":"2.0"}},"scene":0,"scenes":[{{"nodes":[0]}}],
        "nodes":[{{"mesh":0}}],
        "meshes":[{{"primitives":[{primitives}]}}]{materials},
        "accessors":[
          {{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3",
            "min":[0.0,0.0,0.0],"max":[1.0,1.0,0.0]}},
          {{"bufferView":1,"componentType":5126,"count":3,"type":"VEC4"}},
          {{"bufferView":2,"componentType":5123,"count":3,"type":"SCALAR"}}
        ],
        "bufferViews":[
          {{"buffer":0,"byteOffset":0,"byteLength":36}},
          {{"buffer":0,"byteOffset":36,"byteLength":48}},
          {{"buffer":0,"byteOffset":84,"byteLength":6}}
        ],
        "buffers":[{{"byteLength":90}}]}}"#
    )
}
/// The same document, optionally carrying a JSON `materials` array.
pub(crate) fn document_json(primitives: &str, materials: Option<&str>, buffer: &str) -> String {
    let materials = materials
        .map(|block| format!(",\n        \"materials\":[{block}]"))
        .unwrap_or_default();
    format!(
        r#"{{"asset":{{"version":"2.0"}},"scene":0,"scenes":[{{"nodes":[0]}}],
        "nodes":[{{"mesh":0}}],
        "meshes":[{{"primitives":[{primitives}]}}]{materials},
        "accessors":[
          {{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3",
            "min":[0.0,0.0,0.0],"max":[1.0,1.0,0.0]}},
          {{"bufferView":1,"componentType":5123,"count":3,"type":"SCALAR"}}
        ],
        "bufferViews":[
          {{"buffer":0,"byteOffset":0,"byteLength":36}},
          {{"buffer":0,"byteOffset":36,"byteLength":6}}
        ],
        "buffers":[{buffer}]}}"#
    )
}
/// A GLB container: 12-byte header, JSON chunk, BIN chunk.
pub(crate) fn glb(json: &str, bin: &[u8]) -> Vec<u8> {
    let mut json = json.as_bytes().to_vec();
    while !json.len().is_multiple_of(4) {
        json.push(b' ');
    }
    let mut bin = bin.to_vec();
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
/// The three canonical positions and their 0,1,2 index list.
pub(crate) fn position_bytes() -> Vec<u8> {
    let mut bytes = Vec::new();
    for position in [[0.0f32, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]] {
        for component in position {
            bytes.extend_from_slice(&component.to_le_bytes());
        }
    }
    bytes
}
pub(crate) fn index_bytes() -> Vec<u8> {
    let mut bytes = Vec::new();
    for index in [0u16, 1, 2] {
        bytes.extend_from_slice(&index.to_le_bytes());
    }
    bytes
}
/// `[u, v]` pairs as little-endian `f32` bytes (one `VEC2` accessor's payload).
pub(crate) fn uv_bytes(pairs: &[[f32; 2]]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for pair in pairs {
        for component in pair {
            bytes.extend_from_slice(&component.to_le_bytes());
        }
    }
    bytes
}
pub(crate) fn color_bytes(colors: [[f32; 4]; 3]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for color in colors {
        for component in color {
            bytes.extend_from_slice(&component.to_le_bytes());
        }
    }
    bytes
}
/// Hand-built PNG bytes: the real container signature plus a payload.
///
/// `register_texture` sniffs the container and content-addresses the bytes, so the
/// payload only has to be recognisable and distinct — this is not a decodable
/// image, and nothing in the import path decodes it.
pub(crate) fn png() -> Vec<u8> {
    let mut bytes = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
    bytes.extend_from_slice(b"hand-built base-colour texture");
    bytes
}
/// Accumulates a BIN chunk and the matching `bufferViews` entries, so an offset
/// is computed once by the fixture instead of by hand in every test.
#[derive(Default)]
pub(crate) struct Bin {
    pub(crate) bytes: Vec<u8>,
    views: Vec<String>,
}
impl Bin {
    /// Append `bytes` as the next buffer view and return its index.
    pub(crate) fn view(&mut self, bytes: &[u8]) -> usize {
        let offset = self.bytes.len();
        self.bytes.extend_from_slice(bytes);
        self.views.push(format!(
            r#"{{"buffer":0,"byteOffset":{offset},"byteLength":{}}}"#,
            bytes.len()
        ));
        self.views.len() - 1
    }

    pub(crate) fn views_json(&self) -> String {
        self.views.join(",")
    }
}
/// Which image a fixture's `images[0]` describes.
pub(crate) enum TextureImage<'a> {
    /// These PNG bytes are appended to the BIN chunk and referenced by a view.
    Bin(&'a [u8]),
    /// The `images` entry to emit verbatim (a `data:` URI or an external path).
    Entry(String),
}
/// A one-primitive document whose material carries a base-colour texture.
///
/// The accessor order is fixed: `0` positions, `1` `TEXCOORD_0`, `2` indices and
/// — when `colors` is set — `3` `COLOR_0`. The buffer is declared without a URI;
/// a caller that wants a `.gltf` replaces it with an embedded one.
pub(crate) fn textured_triangle(
    colors: Option<[[f32; 4]; 3]>,
    image: TextureImage<'_>,
) -> (String, Vec<u8>) {
    let mut bin = Bin::default();
    let positions = bin.view(&position_bytes());
    let uvs = bin.view(&uv_bytes(&[[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]]));
    let indices = bin.view(&index_bytes());
    let mut attributes = format!(r#""POSITION":{positions},"TEXCOORD_0":{uvs}"#);
    let mut accessors = format!(
        r#"{{"bufferView":{positions},"componentType":5126,"count":3,"type":"VEC3",
            "min":[0.0,0.0,0.0],"max":[1.0,1.0,0.0]}},
           {{"bufferView":{uvs},"componentType":5126,"count":3,"type":"VEC2"}},
           {{"bufferView":{indices},"componentType":5123,"count":3,"type":"SCALAR"}}"#
    );
    if let Some(colors) = colors {
        let view = bin.view(&color_bytes(colors));
        attributes.push_str(&format!(r#","COLOR_0":{view}"#));
        accessors.push_str(&format!(
            r#",{{"bufferView":{view},"componentType":5126,"count":3,"type":"VEC4"}}"#
        ));
    }
    let image = match image {
        TextureImage::Bin(bytes) => {
            let view = bin.view(bytes);
            format!(r#"{{"bufferView":{view},"mimeType":"image/png"}}"#)
        }
        TextureImage::Entry(entry) => entry,
    };
    let bytes = bin.bytes.len();
    let views = bin.views_json();
    let json = format!(
        r#"{{"asset":{{"version":"2.0"}},"scene":0,"scenes":[{{"nodes":[0]}}],
        "nodes":[{{"mesh":0}}],
        "meshes":[{{"primitives":[{{"attributes":{{{attributes}}},"indices":{indices},
          "material":0}}]}}],
        "materials":[{{"pbrMetallicRoughness":{{"baseColorTexture":{{"index":0}}}}}}],
        "textures":[{{"source":0}}],
        "images":[{image}],
        "accessors":[{accessors}],
        "bufferViews":[{views}],
        "buffers":[{{"byteLength":{bytes}}}]}}"#
    );
    (json, bin.bytes)
}
/// Replace the fixture's `buffer` entry with an embedded base64 `data:` URI.
pub(crate) fn with_data_uri_buffer(json: &str, bin: &[u8]) -> String {
    let payload = base64::engine::general_purpose::STANDARD.encode(bin);
    let declared = format!(r#"{{"byteLength":{}}}"#, bin.len());
    let embedded = format!(
        r#"{{"byteLength":{},"uri":"data:application/octet-stream;base64,{payload}"}}"#,
        bin.len()
    );
    assert!(
        json.contains(&declared),
        "the fixture must declare its buffer without a URI"
    );
    json.replace(&declared, &embedded)
}
pub(crate) fn meshes(drawing: &ImportedDrawing) -> Vec<&cad_domain::Mesh> {
    drawing
        .database
        .entities()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Mesh(mesh) => Some(mesh),
            _ => None,
        })
        .collect()
}
pub(crate) fn codes(drawing: &ImportedDrawing) -> Vec<&str> {
    drawing
        .report
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code.as_str())
        .collect()
}
/// The render attributes of the single entity the document produced.
pub(crate) fn only_style(drawing: &ImportedDrawing) -> cad_db::EntityRenderAttributes {
    let entity = drawing
        .database
        .entities()
        .next()
        .expect("the document produced one entity");
    drawing.database.entity_render_attributes(entity.id)
}
#[test]
pub(crate) fn draco_compressed_glb_decodes_into_a_mesh() {
    // `fixtures/gltf/draco-triangle.glb` is one triangle whose POSITION,
    // NORMAL and TEXCOORD_0 attributes and indices live only in a
    // `KHR_draco_mesh_compression` stream; the glTF accessors carry no
    // bufferView. It is the end-to-end contract for the Draco path.
    let bytes = include_bytes!("../../../../fixtures/gltf/draco-triangle.glb").to_vec();
    let drawing = import(bytes).expect("a Draco-compressed GLB imports");
    let meshes = meshes(&drawing);
    assert_eq!(meshes.len(), 1, "one Draco primitive becomes one entity");
    let mesh = meshes[0];
    assert_eq!(mesh.triangles.len(), 1);
    assert_eq!(mesh.vertices.len(), 3);
    assert_eq!(mesh.normals.len(), 3);
    assert!(
        mesh.uvs.is_empty(),
        "a material with no texture samples no UV set, exactly as in the uncompressed path"
    );
    assert!(mesh.texture.is_none());
    assert!(
        mesh.pbr.is_some(),
        "the authored metallic/roughness factors apply"
    );
    let mut xyz: Vec<[f64; 3]> = mesh
        .vertices
        .iter()
        .map(|point| [point.x, point.y, point.z])
        .collect();
    xyz.sort_by(|left, right| left.partial_cmp(right).expect("finite vertices"));
    assert_eq!(
        xyz,
        vec![[0.0, 0.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]],
        "Draco positions are transformed into the CAD +Z-up frame like any other primitive"
    );
    assert_eq!(drawing.report.completeness, Completeness::Complete);
    assert!(
        !codes(&drawing)
            .iter()
            .any(|code| code.starts_with("import.gltf.draco")),
        "a valid Draco stream reports no Draco loss"
    );
}
#[test]
pub(crate) fn draco_json_gltf_with_an_embedded_buffer_decodes() {
    // The same Draco primitive as `draco-triangle.glb`, but as a JSON `.gltf`
    // whose BIN chunk is an embedded base64 data URI. This is the branch where
    // `prepare_document` re-serializes the document instead of rebuilding a GLB.
    let bytes = include_bytes!("../../../../fixtures/gltf/draco-triangle.glb");
    let glb = gltf::binary::Glb::from_slice(bytes).expect("fixture is a GLB");
    let mut json: serde_json::Value =
        serde_json::from_slice(&glb.json).expect("fixture JSON parses");
    let bin = glb.bin.as_ref().expect("fixture has a BIN chunk");
    let payload = base64::engine::general_purpose::STANDARD.encode(bin);
    json["buffers"][0]["uri"] =
        serde_json::Value::String(format!("data:application/octet-stream;base64,{payload}"));
    let document = serde_json::to_vec(&json).expect("JSON .gltf is serialized");
    let drawing = import(document).expect("a Draco JSON .gltf imports");
    assert_eq!(meshes(&drawing)[0].triangles.len(), 1);
}
#[test]
pub(crate) fn glb_triangle_imports_in_the_cad_frame() {
    let bytes = glb(
        &triangle_json(TRIANGLE_PRIMITIVE, r#"{"byteLength":42}"#),
        &binary(),
    );
    assert!(sniff(&bytes), "a version-2 GLB must be sniffed");

    let drawing = import(bytes).expect("the GLB imports");
    assert_eq!(drawing.database.entity_count(), 1);
    assert_eq!(drawing.units, UnitContext::from_meter());

    let meshes = meshes(&drawing);
    assert_eq!(meshes.len(), 1);
    let mesh = meshes[0];
    assert_eq!(mesh.vertices.len(), 3);
    assert_eq!(mesh.triangles, vec![[0, 1, 2]]);
    // glTF +Y up -> CAD +Z up: (0,1,0) becomes (0,0,1).
    assert_eq!(
        mesh.vertices,
        vec![
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0
            },
            Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.0
            },
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0
            },
        ]
    );

    assert_eq!(drawing.report.completeness, Completeness::Complete);
    assert_eq!(drawing.report.connector, None);
    assert_eq!(drawing.vendor_records.len(), 0);

    let capability = &drawing.report.capabilities[0];
    assert_eq!(capability.type_key, GLTF_MESH_TYPE_KEY);
    assert_eq!(capability.read, SupportStatus::Verified);
    assert_eq!(capability.measure, SupportStatus::Unsupported);

    let codes = codes(&drawing);
    assert!(codes.contains(&DIAG_UNITS_METRES));
    assert!(codes.contains(&DIAG_FRAME_CONVERTED));
}
