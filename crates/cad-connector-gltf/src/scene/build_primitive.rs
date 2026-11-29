#![allow(unused_imports, unused_macros)]
use super::*;

#[allow(clippy::too_many_arguments)]
pub(crate) fn build_primitive(
    primitive: &Primitive<'_>,
    draco: Option<&crate::draco::DracoGeometry>,
    world: &[[f64; 4]; 4],
    buffers: &[ResolvedBuffer<'_>],
    limits: &ImportLimits,
    transformed_materials: &BTreeSet<usize>,
    pbr_declarations: &BTreeMap<usize, PbrDecl>,
    wrap_declarations: &BTreeMap<usize, WrapDeclaration>,
    import: &mut MeshImport,
) -> CadResult<PrimitiveBuild> {
    let style = material_style(primitive);
    // glTF 2.0: `COLOR_0` multiplies the material's linear `baseColorFactor`.
    // A primitive with no material (or an unusable factor) uses `[1, 1, 1]`, so
    // the vertex colours are stored as authored.
    let color_factor = style.factor.unwrap_or([1.0, 1.0, 1.0]);
    let mut build = PrimitiveBuild {
        color: style.color,
        transparency: style.transparency,
        material_invalid: style.material_invalid,
        alpha_mask_not_imported: style.alpha_mask_not_imported,
        ..Default::default()
    };

    // PBR channels (ADR-0039 D4). Only a material whose JSON declares a PBR
    // channel becomes a `MeshPbr`: the crate's getters would otherwise answer
    // with glTF's spec defaults (`metallicFactor = 1`), which would draw an
    // unlit `baseColorFactor`-only asset as black metal. The scalars are
    // validated before any texture byte is registered, so an unusable factor
    // leaves no orphan image in the document.
    let declaration = style
        .material_index
        .and_then(|index| pbr_declarations.get(&index));
    let pbr_channels = declaration
        .filter(|decl| decl.declared)
        .map(|_| PbrChannels::read(primitive));
    if let Some(decl) = declaration {
        build.pbr = PbrLosses::declared(decl);
    }
    if let Some(channels) = &pbr_channels {
        if let Some(invalid) = channels.invalid_scalars() {
            build.pbr.ignore(invalid);
        }
        build
            .pbr
            .set_normal_scale(channels.unauthored_normal_scale());
    }

    // The one UV set this primitive reads. The base-colour slot keeps owning it
    // when it names one (ADR-0038 D6); otherwise a PBR texture slot that samples
    // set 0 makes set 0 the imported set, because every PBR channel is stored
    // against UV0.
    let uv_set = style
        .base_color_texture
        .as_ref()
        .map(TextureInfo::tex_coord)
        .or_else(|| pbr_channels.as_ref().and_then(PbrChannels::uv_set));

    // `accessor::Iter` returns `None` for sparse accessors (they have no buffer
    // view), which would make positions "absent" and indices look like triangle
    // soup. Refuse by name instead of misreading them. The UV set this primitive
    // samples is part of the list for the same reason: a sparse `TEXCOORD_n`
    // would otherwise read as "no UV set" and be indistinguishable from an
    // absent one.
    let mut accessors = vec![
        primitive.get(&Semantic::Positions),
        primitive.get(&Semantic::Normals),
        primitive.get(&Semantic::Colors(0)),
        primitive.indices(),
    ];
    if let Some(set) = uv_set {
        accessors.push(primitive.get(&Semantic::TexCoords(set)));
    }
    for accessor in accessors.into_iter().flatten() {
        if accessor.sparse().is_some() {
            return Err(CadError::Unsupported(format!(
                "{DIAG_SPARSE_ACCESSOR}: a sparse glTF accessor is not supported"
            )));
        }
    }

    if primitive.get(&Semantic::Positions).is_none() {
        build.missing_positions = true;
        return Ok(build);
    }
    let reader = primitive.reader(|buffer| buffers.get(buffer.index()).map(|b| b.as_slice()));
    let local: Vec<Point3> = match draco {
        Some(geometry) if !geometry.positions.is_empty() => geometry
            .positions
            .iter()
            .map(|position| Point3 {
                x: f64::from(position[0]),
                y: f64::from(position[1]),
                z: f64::from(position[2]),
            })
            .collect(),
        Some(_) => {
            build.missing_positions = true;
            return Ok(build);
        }
        None => {
            let Some(positions) = reader.read_positions() else {
                build.missing_positions = true;
                return Ok(build);
            };
            positions
                .map(|position| Point3 {
                    x: f64::from(position[0]),
                    y: f64::from(position[1]),
                    z: f64::from(position[2]),
                })
                .collect()
        }
    };
    if local.len() > u32::MAX as usize {
        return Err(CadError::InvalidInput(format!(
            "a glTF primitive has {} vertices, over the u32 mesh index range",
            local.len()
        )));
    }

    let mut vertices = Vec::with_capacity(local.len());
    for point in &local {
        let world_point = apply(world, *point);
        if !world_point.x.is_finite() || !world_point.y.is_finite() || !world_point.z.is_finite() {
            return Err(CadError::CorruptData(format!(
                "{DIAG_NON_FINITE_VERTEX}: a glTF vertex is non-finite after its node transform"
            )));
        }
        vertices.push(to_cad_frame(world_point));
    }

    let indices = match draco {
        Some(geometry) => geometry.indices.clone(),
        None => match primitive.indices() {
            Some(_) => match reader.read_indices() {
                Some(indices) => indices.into_u32().collect::<Vec<u32>>(),
                None => {
                    return Err(CadError::CorruptData(format!(
                        "{DIAG_TRIANGLE_INDEX_COUNT}: an index accessor is not an unsigned scalar"
                    )));
                }
            },
            None => {
                if !vertices.len().is_multiple_of(3) {
                    return Err(CadError::CorruptData(format!(
                        "{DIAG_TRIANGLE_INDEX_COUNT}: a non-indexed triangle primitive has {} \
                         vertices, not a multiple of 3",
                        vertices.len()
                    )));
                }
                (0..vertices.len() as u32).collect()
            }
        },
    };
    if !indices.len().is_multiple_of(3) {
        return Err(CadError::CorruptData(format!(
            "{DIAG_TRIANGLE_INDEX_COUNT}: a triangle primitive has {} indices, not a multiple of 3",
            indices.len()
        )));
    }
    check_mesh_limits(limits, indices.len() / 3)?;

    let vertex_count = vertices.len() as u32;
    let mut triangles = Vec::with_capacity(indices.len() / 3);
    for corner in indices.as_chunks::<3>().0 {
        if corner.iter().any(|index| *index >= vertex_count) {
            return Err(CadError::CorruptData(format!(
                "{DIAG_INDEX_OUT_OF_RANGE}: a triangle references a vertex outside its \
                 {vertex_count}-vertex primitive"
            )));
        }
        if corner[0] == corner[1]
            || corner[1] == corner[2]
            || corner[0] == corner[2]
            || is_zero_area(*corner, &vertices)
        {
            build.degenerate += 1;
            continue;
        }
        triangles.push(*corner);
    }

    let mut normals = Vec::new();
    if primitive.get(&Semantic::Normals).is_some() {
        let raw: Option<Vec<Point3>> = match draco {
            Some(geometry) => geometry.normals.as_ref().map(|normals| {
                normals
                    .iter()
                    .map(|normal| Point3 {
                        x: f64::from(normal[0]),
                        y: f64::from(normal[1]),
                        z: f64::from(normal[2]),
                    })
                    .collect()
            }),
            None => reader.read_normals().map(|read| {
                read.map(|normal| Point3 {
                    x: f64::from(normal[0]),
                    y: f64::from(normal[1]),
                    z: f64::from(normal[2]),
                })
                .collect()
            }),
        };
        match raw {
            Some(raw) => {
                let usable = if raw.len() == vertices.len() {
                    normal_matrix(world).and_then(|matrix| transform_normals(&raw, &matrix))
                } else {
                    None
                };
                match usable {
                    Some(transformed) => normals = transformed,
                    None => build.normals_dropped += 1,
                }
            }
            None => build.normals_dropped += 1,
        }
    }

    let mut colors = Vec::new();
    if primitive.get(&Semantic::Colors(0)).is_some() {
        let rgba: Option<Vec<[f32; 4]>> = match draco {
            Some(geometry) => geometry.colors.clone(),
            None => reader
                .read_colors(0)
                .map(|read| read.into_rgba_f32().collect()),
        };
        match rgba {
            Some(rgba) => {
                if rgba.len() != vertices.len()
                    || rgba.iter().flatten().any(|value| !value.is_finite())
                {
                    build.colors_dropped += 1;
                } else {
                    let mut translucent = 0usize;
                    colors = rgba
                        .into_iter()
                        .map(|color| {
                            if color[3] < 1.0 {
                                translucent += 1;
                            }
                            [
                                linear_to_srgb_byte(color[0] * color_factor[0]),
                                linear_to_srgb_byte(color[1] * color_factor[1]),
                                linear_to_srgb_byte(color[2] * color_factor[2]),
                            ]
                        })
                        .collect();
                    build.alpha_dropped = translucent;
                }
            }
            None => build.colors_dropped += 1,
        }
    }
    if !colors.is_empty() {
        // Per-vertex colours drive the display. The material's linear RGB factor
        // is already multiplied into them (glTF 2.0 `COLOR_0` semantics), so an
        // explicit entity colour would double-apply it. The material alpha is
        // still stored.
        build.color = EntityColor::ByLayer;
    }
    if triangles.is_empty() {
        return Ok(build);
    }

    // Textures (ADR-0038 D6, ADR-0039 D4). Only the one UV set this primitive
    // reads is stored, and only the encoded bytes the document itself carries can
    // become a document-owned texture. UVs and a texture key are stored together
    // or not at all: a texture with no UV could never be sampled, so `cad-db`
    // refuses that combination and this reader never builds it.
    let mut uvs = Vec::new();
    let mut texture = None;
    if let Some(set) = uv_set {
        for (semantic, _) in primitive.attributes() {
            if let Semantic::TexCoords(other) = semantic {
                if other != set {
                    build.ignored_uv_sets.push(other);
                }
            }
        }
        let values: Option<Vec<[f64; 2]>> = match draco {
            Some(geometry) => geometry.uvs.get(&set).map(|uvs| {
                uvs.iter()
                    .map(|uv| [f64::from(uv[0]), f64::from(uv[1])])
                    .collect()
            }),
            None => reader.read_tex_coords(set).map(|read| {
                read.into_f32()
                    .map(|uv| [f64::from(uv[0]), f64::from(uv[1])])
                    .collect()
            }),
        };
        // The whole set is kept or dropped: a partial list or a `NaN` component
        // would put the texture somewhere the document never authored it.
        match values {
            Some(values)
                if values.len() == vertices.len()
                    && values.iter().flatten().all(|value| value.is_finite()) =>
            {
                uvs = values;
            }
            _ => build.uvs_dropped += 1,
        }
    }
    if !uvs.is_empty() {
        if let Some(info) = &style.base_color_texture {
            match resolve_texture_info(info, buffers)? {
                TextureImage::Embedded(bytes) => match import.register_texture(&bytes) {
                    Ok(key) => {
                        texture = Some(key);
                        build.texture_transform_not_imported = style
                            .material_index
                            .is_some_and(|index| transformed_materials.contains(&index));
                        // The bytes are resident, so the renderer will sample the
                        // texture with its REPEAT sampler; name any other wrap.
                        build.sampler_wraps.record(
                            "baseColorTexture",
                            &info.texture(),
                            wrap_declarations,
                        );
                    }
                    Err(error) => {
                        // A budget/format refusal loses the texture only: the
                        // geometry and its UVs stay, reported by the refusal's own
                        // stable marker.
                        let message = error.to_string();
                        build.texture_refused =
                            Some((refusal_marker(&message).to_string(), message));
                    }
                },
                TextureImage::Unavailable { uri } => {
                    build.texture_unavailable = Some(uri);
                    build.texture_not_imported = true;
                }
            }
        }
    }

    // PBR channels (ADR-0039 D3/D4). Only a material with usable scalars gets a
    // `MeshPbr`; each texture slot then either imports its bytes or is reported.
    // The channels share UV0, so a slot on any other `TEXCOORD` set cannot be
    // sampled and is left unset (`uv_set_ignored`), and every slot stays unset
    // when the UV set was unusable (`uvs_dropped`) — the scalars still apply.
    let mut pbr = None;
    if let Some(channels) = pbr_channels.as_ref().filter(|_| !build.pbr.is_ignored()) {
        pbr = channels.import(
            uv_set,
            !uvs.is_empty(),
            buffers,
            import,
            &mut build.pbr,
            wrap_declarations,
            &mut build.sampler_wraps,
        )?;
        let ignored = std::mem::take(&mut build.pbr.ignored_uv_sets);
        build.ignored_uv_sets.extend(ignored);
    }

    build.mesh = Some(Mesh {
        vertices,
        triangles,
        normals,
        face_sources: Vec::new(),
        colors,
        uvs,
        texture,
        pbr,
    });
    Ok(build)
}
/// What the primitive's material contributes, plus every loss it incurs.
#[derive(Default)]
pub(crate) struct MaterialStyle<'a> {
    pub(crate) color: EntityColor,
    pub(crate) transparency: EntityTransparency,
    /// The named material's linear RGB factor, when it is usable; multiplied
    /// into any `COLOR_0` vertex colours. `None` means `[1, 1, 1]`.
    pub(crate) factor: Option<[f32; 3]>,
    /// The material's base-colour texture reference, when it names one.
    pub(crate) base_color_texture: Option<TextureInfo<'a>>,
    /// The named material's JSON index (the default material has none).
    pub(crate) material_index: Option<usize>,
    pub(crate) material_invalid: bool,
    pub(crate) alpha_mask_not_imported: bool,
}
