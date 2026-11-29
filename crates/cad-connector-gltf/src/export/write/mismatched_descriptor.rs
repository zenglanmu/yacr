#![allow(unused_imports, unused_macros)]
use super::*;

/// The exporter was handed a registry key it does not write.
pub(crate) const MISMATCHED_DESCRIPTOR: &str = "export.gltf.mismatched_descriptor";
/// The job carries no usable source unit, so a metre scale cannot be derived.
pub(crate) const UNITS_UNKNOWN: &str = "export.gltf.units_unknown";
/// A source geometry has no glTF mesh representation.
pub(crate) const UNSUPPORTED_GEOMETRY: &str = "export.gltf.unsupported_geometry";
/// A triangle is degenerate (zero area or repeated/out-of-range indices).
pub(crate) const DEGENERATE_TRIANGLE: &str = "export.gltf.degenerate_triangle";
/// The document has no writable mesh at all.
pub(crate) const NO_GEOMETRY: &str = "export.gltf.no_geometry";
/// Per-vertex normals were dropped (the document is only partially normalised).
pub(crate) const NORMALS_DROPPED: &str = "export.gltf.normals_dropped";
/// Per-vertex colours were dropped (the document is only partially coloured).
pub(crate) const COLORS_DROPPED: &str = "export.gltf.colors_dropped";
/// Provenance note: coordinates were scaled from the source unit to metres.
pub(crate) const UNITS_TO_METRES: &str = "export.gltf.units_to_metres";
/// Provenance note: the CAD +Z-up frame was rotated to glTF +Y up.
pub(crate) const FRAME_TO_Y_UP: &str = "export.gltf.frame_to_y_up";
/// Provenance note: layer-driven colour/opacity (`ByLayer`/`ByBlock`) has no
/// glTF representation, because glTF has no layers.
pub(crate) const LAYER_APPEARANCE: &str = "export.gltf.layer_appearance_not_written";
/// Per-vertex colours won a primitive, so its explicit entity colour was not
/// written as a material (the vertex attribute already carries the display
/// colour, and applying both would double the colour).
pub(crate) const ENTITY_COLOR_OVERRIDDEN: &str = "export.gltf.entity_color_overridden";
/// Per-vertex colours carry the display colour, but `COLOR_0` alpha is written
/// opaque, so an explicit entity opacity below `1.0` is not stored.
pub(crate) const VERTEX_COLOR_OPACITY: &str = "export.gltf.vertex_color_opacity_not_written";
/// UV0 or a base-colour texture existed on a written mesh but could not be
/// written (no texture bytes, no texture key, or bytes that do not match the
/// key's extension).
pub(crate) const TEXTURE_NOT_WRITTEN: &str = "export.gltf.texture_not_written";
/// A written body's stored display edges have no glTF channel here: the writer
/// emits triangle primitives only.
pub(crate) const STORED_EDGES_NOT_WRITTEN: &str = "export.gltf.stored_edges_not_written";
/// `ARRAY_BUFFER` bufferView target.
pub(crate) const ARRAY_BUFFER: u32 = 34962;
/// `ELEMENT_ARRAY_BUFFER` bufferView target.
pub(crate) const ELEMENT_ARRAY_BUFFER: u32 = 34963;
/// `FLOAT` accessor component type.
pub(crate) const FLOAT: u32 = 5126;
/// `UNSIGNED_LONG` (32-bit) accessor component type.
pub(crate) const UNSIGNED_INT: u32 = 5125;
/// glTF triangle-list primitive mode.
pub(crate) const TRIANGLES: u32 = 4;
/// `LINEAR` sampler magnification/minification filter.
pub(crate) const LINEAR: u32 = 9729;
/// `REPEAT` sampler wrapping mode.
pub(crate) const REPEAT: u32 = 10497;
/// GLB JSON chunk type (`JSON` as little-endian ASCII).
pub(crate) const CHUNK_JSON: u32 = 0x4E4F_534A;
/// GLB BIN chunk type (`BIN\0`).
pub(crate) const CHUNK_BIN: u32 = 0x004E_4942;
/// Prefix of the embedded `.gltf` buffer URI.
pub(crate) const DATA_URI_PREFIX: &str = "data:application/octet-stream;base64,";
/// The declared source-unit scale: metres per one `cad-db` coordinate unit.
///
/// glTF positions are metres, so the scale is mandatory. `Unit::DrawingUnits`,
/// a missing context or a non-finite factor is refused: assuming millimetres or
/// metres would silently rescale the model.
pub(crate) fn metres_per_source_unit(units: Option<&UnitContext>) -> CadResult<f64> {
    let units = units.ok_or_else(|| {
        CadError::Unsupported(format!(
            "{UNITS_UNKNOWN}: the job has no unit context; glTF positions are metres and the \
             source scale cannot be assumed"
        ))
    })?;
    let scale: f64 = match units.source {
        Unit::Millimeter => 0.001,
        Unit::Centimeter => 0.01,
        Unit::Meter => 1.0,
        Unit::Inch => 0.0254,
        Unit::Foot => 0.3048,
        Unit::DrawingUnits => {
            return Err(CadError::Unsupported(format!(
                "{UNITS_UNKNOWN}: source unit is DrawingUnits; the document does not declare a \
                 length"
            )))
        }
    };
    if !scale.is_finite() || scale <= 0.0 {
        return Err(CadError::Unsupported(format!(
            "{UNITS_UNKNOWN}: source unit scale {scale} is not a finite positive ratio"
        )));
    }
    Ok(scale)
}
/// The written container plus the part of the verdict only the writer knows.
pub(crate) struct Written {
    pub bytes: Vec<u8>,
    /// Source meshes written without losing a triangle, a UV set or a texture.
    pub exact_meshes: usize,
}
/// Write `collected` into `container`, recording every conversion and drop.
pub(crate) fn write(
    collected: &Collected,
    metres_per_unit: f64,
    container: GltfContainer,
    report: &mut ReportBuilder,
) -> CadResult<Written> {
    // Attribute policy is global: a partially present set is dropped everywhere
    // and reported once, rather than inventing values for the missing vertices.
    let include_normals = collected.normals_complete();
    let include_colors = collected.colors_complete();
    if collected.has_any_normals() && !include_normals {
        report.converted(
            NORMALS_DROPPED,
            "not every vertex has a finite normal; NORMAL was omitted from every primitive so \
             the file stays self-consistent"
                .to_string(),
        );
    }
    if collected.has_any_colors() && !include_colors {
        report.converted(
            COLORS_DROPPED,
            "not every vertex has a colour; COLOR_0 was omitted from every primitive so the file \
             stays self-consistent"
                .to_string(),
        );
    }

    let mut builder = Builder::default();
    let mut materials = Materials::default();
    let mut textures = Textures::default();
    let mut meshes_json = Vec::new();
    let mut nodes_json = Vec::new();
    let mut exact_meshes = 0usize;
    // glTF has no layers, so a layer-driven appearance is one documented gap no
    // matter how many entities inherit it.
    let mut layer_appearance = false;

    for mesh in &collected.meshes {
        let positions = positions(mesh, metres_per_unit);
        if positions
            .iter()
            .any(|position| position.iter().any(|value| !value.is_finite()))
        {
            // A coordinate outside the f32 range cannot be stored honestly; the
            // entity is refused by name instead of being written as infinity.
            report.lost_entity(crate::export::collect::DropEntry {
                object: mesh.object,
                type_key: mesh.type_key.clone(),
                code: UNSUPPORTED_GEOMETRY.to_string(),
                message: "a vertex is outside the f32 range glTF can store".to_string(),
            });
            continue;
        }

        let (triangles, degenerate) = writable_triangles(mesh);
        if degenerate > 0 {
            report.lost_triangles(
                mesh.object,
                &mesh.type_key,
                degenerate,
                DEGENERATE_TRIANGLE,
                format!(
                    "{degenerate} degenerate glTF triangle(s) were dropped (zero area or invalid \
                     vertex index); the source triangle cannot be written"
                ),
            );
        }
        if triangles.is_empty() {
            // Every triangle was degenerate; an empty primitive is invalid glTF
            // and the dropped triangles are already reported.
            continue;
        }
        // The primitive is written, but a body's stored display edges have no
        // glTF channel here (triangle primitives only). One conversion per
        // affected entity, and it does not change `exact`.
        if mesh.edge_polylines > 0 {
            report.converted_entity(
                STORED_EDGES_NOT_WRITTEN,
                mesh.object,
                &mesh.type_key,
                format!(
                    "entity #{} ({}) carries {} stored display edge segment(s); glTF writes \
                     surfaces only, so the stored edge set was not written",
                    mesh.object.0, mesh.type_key, mesh.edge_segments
                ),
            );
        }

        let mut attributes = Vec::new();
        let position_accessor = builder.push_positions(&positions);
        attributes.push(("POSITION".to_string(), position_accessor));
        if include_normals {
            let normals = normals(mesh);
            attributes.push(("NORMAL".to_string(), builder.push_normals(&normals)));
        }

        // UV0 and the textures: `TEXCOORD_0` is only written for a mesh that
        // also has a writable image to sample it, so a written primitive never
        // claims a parameterisation the file cannot use. Anything dropped here
        // is one reported conversion (`texture_not_written`).
        let uv0 = Uv0::of(mesh);
        let texture_index = base_colour_texture(mesh, &uv0, &mut textures, &mut builder, report);
        let (pbr_textures, pbr_lost) = mesh.pbr.as_ref().map_or((None, false), |pbr| {
            let (indices, lost) =
                pbr::pbr_textures(mesh.object, pbr, &uv0, &mut textures, &mut builder, report);
            (Some(indices), lost)
        });
        let pbr_material = mesh.pbr.as_ref().zip(pbr_textures.as_ref());
        let any_pbr_texture = pbr_textures.as_ref().is_some_and(pbr::PbrTextures::any);
        if let Some(pairs) = uv0.pairs() {
            if texture_index.is_some() || any_pbr_texture {
                attributes.push(("TEXCOORD_0".to_string(), builder.push_uvs(pairs)));
            }
        }
        // A mesh that declared a texture but lost it is not written exactly,
        // even when every triangle survived.
        let texture_lost = texture_index.is_none()
            && (mesh.texture.is_some() || mesh.missing_texture.is_some() || mesh.uvs_dropped);
        // UV0 with nothing to sample it is not written either (`TEXCOORD_0` only
        // exists for an image); a mesh that declared PBR channels already has
        // those losses reported instead.
        let uv_unsampled = !mesh.uvs.is_empty()
            && texture_index.is_none()
            && mesh.texture.is_none()
            && mesh.missing_texture.is_none()
            && mesh.pbr.is_none();
        if uv_unsampled {
            report.converted(
                TEXTURE_NOT_WRITTEN,
                format!(
                    "entity #{} has UV0 but no writable texture; TEXCOORD_0 was not written",
                    mesh.object.0
                ),
            );
        }

        let mut material_index = None;
        if include_colors {
            // `colors_complete` is a whole-document predicate, so a mesh written
            // with `COLOR_0` carries a colour for every vertex.
            attributes.push(("COLOR_0".to_string(), builder.push_colors(&mesh.colors)));
            if matches!(mesh.color, EntityColor::Explicit(_)) {
                // Vertex colours are the display colour; a material factor would
                // multiply on top of them and darken the surface.
                report.converted(
                    ENTITY_COLOR_OVERRIDDEN,
                    format!(
                        "entity #{} has an explicit colour but also per-vertex colours; \
                         COLOR_0 was written and the entity colour was not, so the vertex \
                         colours stay authoritative",
                        mesh.object.0
                    ),
                );
            }
            if texture_index.is_some() || pbr_material.is_some() {
                // The material exists for the texture/PBR channels. `COLOR_0`
                // stays the authoritative tint, so no `baseColorFactor` is
                // written, and the entity opacity rides on the material alpha that
                // `COLOR_0` (always opaque) cannot carry.
                let (alpha, from_layer) = opacity(mesh.transparency);
                layer_appearance |= from_layer;
                material_index =
                    Some(materials.index_for(None, alpha, texture_index, pbr_material));
            } else {
                // `COLOR_0` alpha is written opaque, so an explicit opacity below
                // `1.0` cannot be carried by the vertex attribute and is reported
                // rather than silently dropped. A non-finite value is equally
                // unusable, so it takes the same conversion entry. `ByLayer`/
                // `ByBlock` opacity has no glTF equivalent and stays a layer note.
                match mesh.transparency {
                    EntityTransparency::Explicit(alpha) if alpha.is_finite() && alpha >= 1.0 => {}
                    EntityTransparency::Explicit(alpha) => {
                        report.converted(
                            VERTEX_COLOR_OPACITY,
                            format!(
                                "entity #{} has an explicit opacity of {alpha} but also per-vertex \
                                 colours; COLOR_0 was written opaque, so the entity opacity was not \
                                 stored",
                                mesh.object.0
                            ),
                        );
                    }
                    EntityTransparency::ByLayer | EntityTransparency::ByBlock => {
                        layer_appearance = true;
                    }
                }
            }
        } else {
            let (alpha, from_layer) = opacity(mesh.transparency);
            match mesh.color {
                EntityColor::Explicit(rgb) => {
                    layer_appearance |= from_layer;
                    material_index =
                        Some(materials.index_for(Some(rgb), alpha, texture_index, pbr_material));
                }
                EntityColor::ByLayer | EntityColor::ByBlock => {
                    layer_appearance = true;
                    if texture_index.is_some() || pbr_material.is_some() {
                        // A texture or a PBR channel needs a material even without
                        // an explicit entity colour: the base-colour factor stays
                        // the glTF default `[1, 1, 1, 1]`.
                        material_index =
                            Some(materials.index_for(None, alpha, texture_index, pbr_material));
                    }
                }
            }
        }
        let index_accessor = builder.push_indices(&triangles);
        let mut primitive = json!({
            "attributes": attributes
                .into_iter()
                .map(|(name, accessor)| (name, Value::from(accessor)))
                .collect::<serde_json::Map<String, Value>>(),
            "indices": index_accessor,
            "mode": TRIANGLES,
        });
        if let Some(material) = material_index {
            primitive["material"] = Value::from(material);
        }
        let mesh_index = meshes_json.len();
        meshes_json.push(json!({
            "name": mesh.name,
            "primitives": [primitive],
        }));
        nodes_json.push(json!({
            "name": mesh.name,
            "mesh": mesh_index,
        }));
        if degenerate == 0 && !texture_lost && !uv_unsampled && !pbr_lost {
            exact_meshes += 1;
        }
    }

    if meshes_json.is_empty() {
        return Err(CadError::Unsupported(format!(
            "{NO_GEOMETRY}: no source mesh survived geometry filtering, so no file was written"
        )));
    }

    if layer_appearance {
        report.note(
            LAYER_APPEARANCE,
            "at least one entity takes its colour or opacity from its layer (ByLayer/ByBlock); \
             glTF has no layers, so the resolved appearance is not written"
                .to_string(),
        );
    }

    let (root, bin) =
        builder.into_document(meshes_json, nodes_json, materials.json, textures, container);
    let json_bytes = serde_json::to_vec(&root)
        .map_err(|error| CadError::Invariant(format!("export.gltf.json: {error}")))?;
    let bytes = match container {
        GltfContainer::Gltf => json_bytes,
        GltfContainer::Glb => assemble_glb(json_bytes, &bin)?,
    };
    Ok(Written {
        bytes,
        exact_meshes,
    })
}
/// The scaled, frame-rotated positions in metres / glTF +Y up.
pub(crate) fn positions(mesh: &SourceMesh, metres_per_unit: f64) -> Vec<[f32; 3]> {
    mesh.vertices
        .iter()
        .map(|vertex| frame(vertex, metres_per_unit))
        .collect()
}
/// Rotate one CAD point into the glTF frame and scale it to metres.
pub(crate) fn frame(point: &Point3, metres_per_unit: f64) -> [f32; 3] {
    [
        (point.x * metres_per_unit) as f32,
        (point.z * metres_per_unit) as f32,
        (-(point.y * metres_per_unit)) as f32,
    ]
}
/// Rotate one CAD normal into the glTF frame (no scale).
pub(crate) fn frame_normal(normal: &Point3) -> [f32; 3] {
    [normal.x as f32, normal.z as f32, (-normal.y) as f32]
}
pub(crate) fn normals(mesh: &SourceMesh) -> Vec<[f32; 3]> {
    mesh.normals.iter().map(frame_normal).collect()
}
/// sRGB byte -> linear glTF component (the IEC 61966-2-1 decode).
///
/// Exact inverse of `crate::scene`'s `linear_to_srgb_byte`, so an
/// export/import round trip returns the stored byte (± rounding). Both halves
/// of the piecewise curve are used: the linear segment below the 0.0031308
/// breakpoint and the 2.4-power segment above it.
pub(crate) fn srgb_byte_to_linear(byte: u8) -> f32 {
    let encoded = f64::from(byte) / 255.0;
    let linear = if encoded <= 0.040_45 {
        encoded / 12.92
    } else {
        ((encoded + 0.055) / 1.055).powf(2.4)
    };
    linear as f32
}
/// The written material alpha and whether it had to fall back to opaque
/// because the opacity is inherited from a layer (or is unusable).
pub(crate) fn opacity(transparency: EntityTransparency) -> (f32, bool) {
    match transparency {
        EntityTransparency::Explicit(alpha) if alpha.is_finite() => (alpha.clamp(0.0, 1.0), false),
        EntityTransparency::Explicit(_) => (1.0, true),
        EntityTransparency::ByLayer | EntityTransparency::ByBlock => (1.0, true),
    }
}
