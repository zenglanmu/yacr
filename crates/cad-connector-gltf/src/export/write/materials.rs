#![allow(unused_imports, unused_macros)]
use super::*;

/// Deduplicated `materials[]` entries for explicit entity colours, textures and
/// declared PBR channels.
///
/// Two primitives that resolve to the same sRGB byte triple, opacity, texture and
/// PBR tuple share one material, so a drawing that colours thousands of entities
/// from a handful of colours and one image produces a handful of materials. A
/// primitive with only a texture or only PBR channels (no explicit entity colour)
/// gets a material whose base-colour factor stays the glTF default
/// `[1, 1, 1, 1]`. A mesh with `pbr: None` writes no PBR key at all, so its
/// material is byte-identical to the pre-ADR-0039 output.
#[derive(Default)]
pub(crate) struct Materials {
    pub(crate) json: Vec<Value>,
    indices: BTreeMap<MaterialKey, usize>,
}
/// What makes two primitives share a material: the explicit colour (if any),
/// the stored opacity, the base-colour texture it samples and its PBR tuple.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct MaterialKey {
    rgb: Option<[u8; 3]>,
    alpha_bits: u32,
    texture: Option<usize>,
    pbr: Option<PbrKey>,
}
impl Materials {
    /// The index of the material for `rgb` (sRGB bytes, `None` for no factor),
    /// `alpha`, the base-colour `textures[]` index and the PBR channels, adding
    /// it if needed.
    pub(crate) fn index_for(
        &mut self,
        rgb: Option<[u8; 3]>,
        alpha: f32,
        texture: Option<usize>,
        pbr: Option<(&SourcePbr, &PbrTextures)>,
    ) -> usize {
        let key = MaterialKey {
            rgb,
            alpha_bits: alpha.to_bits(),
            texture,
            pbr: pbr.map(|(pbr, textures)| PbrKey::new(pbr, textures)),
        };
        if let Some(index) = self.indices.get(&key) {
            return *index;
        }
        let mut metallic_roughness = serde_json::Map::new();
        if let Some(rgb) = rgb {
            let factor = [
                srgb_byte_to_linear(rgb[0]),
                srgb_byte_to_linear(rgb[1]),
                srgb_byte_to_linear(rgb[2]),
                alpha,
            ];
            let factor: Vec<Value> = factor
                .into_iter()
                .map(|value| Value::from(f64::from(value)))
                .collect();
            metallic_roughness.insert("baseColorFactor".to_string(), Value::Array(factor));
        }
        if let Some(texture) = texture {
            metallic_roughness.insert(
                "baseColorTexture".to_string(),
                json!({ "index": texture, "texCoord": 0 }),
            );
        }
        if let Some((pbr, textures)) = pbr {
            for (name, value) in pbr::metallic_roughness_fields(pbr, textures) {
                metallic_roughness.insert(name.to_string(), value);
            }
        }
        // Deterministic name: the colour bytes, the texture index and the PBR
        // marker, never a clock or a counter that depends on hash order.
        let mut parts = Vec::new();
        if let Some(rgb) = rgb {
            parts.push(format!("entity_color_{}_{}_{}", rgb[0], rgb[1], rgb[2]));
        }
        // Only a texture: the base-colour factor stays the glTF default
        // `[1, 1, 1, 1]`, so the material carries the image alone.
        if let Some(texture) = texture {
            parts.push(format!("texture_{texture}"));
        }
        if pbr.is_some() {
            parts.push("pbr".to_string());
        }
        // Unreachable with an empty list: a material is only requested for a
        // colour, a texture or a PBR channel.
        let name = if parts.is_empty() {
            "material".to_string()
        } else {
            parts.join("_")
        };
        let mut material = json!({
            "name": name,
            "pbrMetallicRoughness": Value::Object(metallic_roughness),
        });
        if let Some((pbr, textures)) = pbr {
            for (field, value) in pbr::material_fields(pbr, textures) {
                material[field] = value;
            }
        }
        if alpha < 1.0 {
            // The glTF default is OPAQUE; BLEND is only needed when the stored
            // opacity actually lets background through.
            material["alphaMode"] = Value::from("BLEND");
        }
        self.json.push(material);
        let index = self.json.len() - 1;
        self.indices.insert(key, index);
        index
    }
}
/// The triangles that can be written plus the number of degenerate ones.
///
/// A triangle is degenerate when it repeats an index, names a vertex that does
/// not exist, or has zero (or non-finite) area after the source transform.
pub(crate) fn writable_triangles(mesh: &SourceMesh) -> (Vec<[u32; 3]>, usize) {
    let mut writable = Vec::with_capacity(mesh.triangles.len());
    let mut degenerate = 0usize;
    for triangle in &mesh.triangles {
        let points = (
            mesh.vertices.get(triangle[0] as usize),
            mesh.vertices.get(triangle[1] as usize),
            mesh.vertices.get(triangle[2] as usize),
        );
        let (Some(a), Some(b), Some(c)) = points else {
            degenerate += 1;
            continue;
        };
        if triangle[0] == triangle[1] || triangle[1] == triangle[2] || triangle[0] == triangle[2] {
            degenerate += 1;
            continue;
        }
        let u = [b.x - a.x, b.y - a.y, b.z - a.z];
        let v = [c.x - a.x, c.y - a.y, c.z - a.z];
        let normal = [
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ];
        let length_squared = normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2];
        if !length_squared.is_finite() || length_squared == 0.0 {
            degenerate += 1;
            continue;
        }
        writable.push(*triangle);
    }
    (writable, degenerate)
}
/// One tightly packed buffer, its bufferViews and its accessors.
#[derive(Default)]
pub(crate) struct Builder {
    bin: Vec<u8>,
    views: Vec<Value>,
    accessors: Vec<Value>,
}
impl Builder {
    /// Append `bytes` (4-byte aligned) and return the new bufferView index.
    ///
    /// `target` is `None` for image data: the glTF schema only allows `target`
    /// on accessor buffer views, so an image view must omit it.
    pub(crate) fn push_view(&mut self, bytes: &[u8], target: Option<u32>) -> usize {
        while !self.bin.len().is_multiple_of(4) {
            self.bin.push(0);
        }
        let offset = self.bin.len();
        self.bin.extend_from_slice(bytes);
        let mut view = json!({
            "buffer": 0,
            "byteOffset": offset,
            "byteLength": bytes.len(),
        });
        if let Some(target) = target {
            view["target"] = Value::from(target);
        }
        self.views.push(view);
        self.views.len() - 1
    }

    fn push_accessor(&mut self, accessor: Value) -> usize {
        self.accessors.push(accessor);
        self.accessors.len() - 1
    }

    /// Positions: f32 `VEC3` with the mandatory `min`/`max`.
    pub(crate) fn push_positions(&mut self, positions: &[[f32; 3]]) -> usize {
        let mut bytes = Vec::with_capacity(positions.len() * 12);
        let mut min = [f32::INFINITY; 3];
        let mut max = [f32::NEG_INFINITY; 3];
        for position in positions {
            for (axis, value) in position.iter().enumerate() {
                bytes.extend_from_slice(&value.to_le_bytes());
                min[axis] = min[axis].min(*value);
                max[axis] = max[axis].max(*value);
            }
        }
        let view = self.push_view(&bytes, Some(ARRAY_BUFFER));
        let component = |values: [f32; 3]| -> Vec<Value> {
            values
                .into_iter()
                .map(|value| Value::from(f64::from(value)))
                .collect()
        };
        self.push_accessor(json!({
            "bufferView": view,
            "componentType": FLOAT,
            "count": positions.len(),
            "type": "VEC3",
            "min": component(min),
            "max": component(max),
        }))
    }

    pub(crate) fn push_normals(&mut self, normals: &[[f32; 3]]) -> usize {
        let mut bytes = Vec::with_capacity(normals.len() * 12);
        for normal in normals {
            for value in normal {
                bytes.extend_from_slice(&value.to_le_bytes());
            }
        }
        let view = self.push_view(&bytes, Some(ARRAY_BUFFER));
        self.push_accessor(json!({
            "bufferView": view,
            "componentType": FLOAT,
            "count": normals.len(),
            "type": "VEC3",
        }))
    }

    /// Colours: `VEC4` `FLOAT`, linear RGB and an opaque alpha.
    ///
    /// glTF 2.0 defines `COLOR_0` values as **linear**; `cad-db` stores sRGB
    /// bytes, so each channel is decoded exactly once here instead of being
    /// written raw (which would display a gamma-shifted colour and would not
    /// round-trip through the importer).
    pub(crate) fn push_colors(&mut self, colors: &[[u8; 3]]) -> usize {
        let mut bytes = Vec::with_capacity(colors.len() * 16);
        for color in colors {
            for channel in color {
                bytes.extend_from_slice(&srgb_byte_to_linear(*channel).to_le_bytes());
            }
            bytes.extend_from_slice(&1.0f32.to_le_bytes());
        }
        let view = self.push_view(&bytes, Some(ARRAY_BUFFER));
        self.push_accessor(json!({
            "bufferView": view,
            "componentType": FLOAT,
            "count": colors.len(),
            "type": "VEC4",
        }))
    }

    pub(crate) fn push_indices(&mut self, triangles: &[[u32; 3]]) -> usize {
        let mut bytes = Vec::with_capacity(triangles.len() * 12);
        for triangle in triangles {
            for index in triangle {
                bytes.extend_from_slice(&index.to_le_bytes());
            }
        }
        let view = self.push_view(&bytes, Some(ELEMENT_ARRAY_BUFFER));
        self.push_accessor(json!({
            "bufferView": view,
            "componentType": UNSIGNED_INT,
            "count": triangles.len() * 3,
            "type": "SCALAR",
        }))
    }

    /// UV0: `VEC2` `FLOAT`, one pair per vertex, never normalized.
    ///
    /// Written only for a primitive that also references an image (ADR-0038
    /// D11); the count is therefore the position count by construction.
    pub(crate) fn push_uvs(&mut self, uvs: &[[f32; 2]]) -> usize {
        let mut bytes = Vec::with_capacity(uvs.len() * 8);
        for uv in uvs {
            for value in uv {
                bytes.extend_from_slice(&value.to_le_bytes());
            }
        }
        let view = self.push_view(&bytes, Some(ARRAY_BUFFER));
        self.push_accessor(json!({
            "bufferView": view,
            "componentType": FLOAT,
            "count": uvs.len(),
            "type": "VEC2",
        }))
    }

    /// Finish the document shell and hand back its binary payload. The bin
    /// buffer is padded to 4 bytes and its `byteLength` covers that padding, so
    /// the GLB BIN chunk length matches it exactly.
    pub(crate) fn into_document(
        mut self,
        meshes: Vec<Value>,
        nodes: Vec<Value>,
        materials: Vec<Value>,
        textures: Textures,
        container: GltfContainer,
    ) -> (Value, Vec<u8>) {
        while !self.bin.len().is_multiple_of(4) {
            self.bin.push(0);
        }
        let buffer = match container {
            GltfContainer::Gltf => json!({
                "byteLength": self.bin.len(),
                "uri": format!("{DATA_URI_PREFIX}{}", STANDARD.encode(&self.bin)),
            }),
            GltfContainer::Glb => json!({ "byteLength": self.bin.len() }),
        };
        let mut root = json!({
            "asset": { "version": "2.0", "generator": "yacr" },
            "scene": 0,
            "scenes": [{ "nodes": (0..nodes.len()).collect::<Vec<usize>>() }],
            "nodes": nodes,
            "meshes": meshes,
            "buffers": [buffer],
            "bufferViews": self.views,
            "accessors": self.accessors,
        });
        if !textures.is_empty() {
            // Omitted when nothing is textured, so an untextured export keeps the
            // exact byte shape it had before textures existed. One explicit
            // sampler is enough: it states linear filtering and repeat wrapping
            // instead of relying on the (equivalent) glTF defaults.
            root["samplers"] = json!([{
                "magFilter": LINEAR,
                "minFilter": LINEAR,
                "wrapS": REPEAT,
                "wrapT": REPEAT,
            }]);
            root["images"] = Value::Array(textures.images);
            root["textures"] = Value::Array(textures.textures);
        }
        if !materials.is_empty() {
            // Omitted when no entity had an explicit colour: an empty array
            // would be valid but would claim a material list that does not exist.
            root["materials"] = Value::Array(materials);
        }
        (root, self.bin)
    }
}
/// Wrap the JSON document into the binary glTF container.
pub(crate) fn assemble_glb(mut json_bytes: Vec<u8>, bin: &[u8]) -> CadResult<Vec<u8>> {
    while !json_bytes.len().is_multiple_of(4) {
        json_bytes.push(b' ');
    }
    let total = 12 + 8 + json_bytes.len() + 8 + bin.len();
    let total = u32::try_from(total).map_err(|_| {
        CadError::InvalidInput("export.gltf.too_large: GLB container exceeds 4 GiB".to_string())
    })?;
    let mut out = Vec::with_capacity(total as usize);
    out.extend_from_slice(b"glTF");
    out.extend_from_slice(&2u32.to_le_bytes());
    out.extend_from_slice(&total.to_le_bytes());
    out.extend_from_slice(&(json_bytes.len() as u32).to_le_bytes());
    out.extend_from_slice(&CHUNK_JSON.to_le_bytes());
    out.extend_from_slice(&json_bytes);
    out.extend_from_slice(&(bin.len() as u32).to_le_bytes());
    out.extend_from_slice(&CHUNK_BIN.to_le_bytes());
    out.extend_from_slice(bin);
    Ok(out)
}
