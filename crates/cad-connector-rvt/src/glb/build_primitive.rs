#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn build_primitive(
    blob: Option<&[u8]>,
    primitive: &Primitive<'_>,
    world: &[[f64; 4]; 4],
    out: &mut MeshBuild,
) -> CadResult<()> {
    let Some(positions) = primitive
        .attributes()
        .find(|(semantic, _)| *semantic == Semantic::Positions)
        .map(|(_, accessor)| accessor)
    else {
        return Err(CadError::CorruptData(format!(
            "{MESH_WITHOUT_POSITIONS}: a glTF triangle primitive has no POSITION attribute"
        )));
    };
    let local = read_positions(&positions, blob)?;
    if local.len() > u32::MAX as usize {
        return Err(CadError::InvalidInput(format!(
            "a glTF primitive has {} vertices, over the u32 mesh index range",
            local.len()
        )));
    }
    let base = out.mesh.vertices.len();
    if base + local.len() > u32::MAX as usize {
        return Err(CadError::InvalidInput(
            "one glTF node/mesh instance exceeds the u32 mesh index range".into(),
        ));
    }

    // Normals are optional in glTF and `rvt` never emits them for its bodies.
    // A present-but-unusable list is dropped as a whole (never a partial list)
    // and counted; an absent one is simply empty.
    let normals = primitive
        .attributes()
        .find(|(semantic, _)| *semantic == Semantic::Normals)
        .map(|(_, accessor)| accessor);
    let transformed_normals = match normals {
        Some(accessor) => match (read_normals(&accessor, blob), normal_matrix(world)) {
            (Some(normals), Some(matrix)) if normals.len() == local.len() => {
                Some(transform_normals(&normals, &matrix))
            }
            _ => {
                out.normals_dropped += 1;
                None
            }
        },
        None => {
            out.normals_absent = true;
            None
        }
    };

    for point in &local {
        let world_point = apply(world, *point);
        if !world_point.x.is_finite() || !world_point.y.is_finite() || !world_point.z.is_finite() {
            return Err(CadError::CorruptData(format!(
                "{NON_FINITE_VERTEX}: a glTF vertex is non-finite after its node transform"
            )));
        }
        out.mesh.vertices.push(to_cad_frame(world_point));
    }
    if let Some(normals) = &transformed_normals {
        out.mesh.normals.extend(normals.iter().copied());
    }

    let indices = read_indices(primitive, &local, blob)?;
    if !indices.len().is_multiple_of(3) {
        return Err(CadError::CorruptData(format!(
            "{GLB_INVALID}: a triangle primitive has {} indices, not a multiple of 3",
            indices.len()
        )));
    }
    let vertex_count = local.len() as u32;
    for corner in indices.as_chunks::<3>().0 {
        if corner.iter().any(|index| *index >= vertex_count) {
            return Err(CadError::CorruptData(format!(
                "{INDEX_OUT_OF_RANGE}: a triangle references a vertex outside its \
                 {vertex_count}-vertex primitive"
            )));
        }
        let placed = [
            index_to_u32(base, corner[0])?,
            index_to_u32(base, corner[1])?,
            index_to_u32(base, corner[2])?,
        ];
        if placed[0] == placed[1]
            || placed[1] == placed[2]
            || placed[0] == placed[2]
            || is_zero_area(placed, &out.mesh.vertices)
        {
            out.degenerate += 1;
            continue;
        }
        out.mesh.triangles.push(placed);
    }
    Ok(())
}
/// Resolve one primitive's `material` reference into a stored colour.
///
/// `Primitive::material()` is not used for the lookup: `gltf` 1.4.1 builds it
/// with `document.materials().nth(index).unwrap()` (`src/mesh/mod.rs:269-276`),
/// so an index the document does not contain would panic. `Gltf::from_slice`
/// currently rejects that case up front ("meshes[...].material: Index out of
/// bounds" -> [`GLB_INVALID`]), which is the honest refusal this reader wants;
/// the bounds check below is kept so the lookup cannot panic if that validation
/// ever moves or a caller loads without it.
pub(crate) fn resolve_material(
    document: &Document,
    raw: Option<&serde_json::Value>,
    mesh_index: usize,
    primitive: &Primitive<'_>,
    losses: &mut MaterialLosses,
    pbr_ignored: &mut usize,
) -> PrimitiveMaterial {
    let json = document.as_json();
    let Some(index) = json
        .meshes
        .get(mesh_index)
        .and_then(|mesh| mesh.primitives.get(primitive.index()))
        .and_then(|primitive| primitive.material.as_ref())
        .map(|index| index.value())
    else {
        return PrimitiveMaterial::Absent;
    };
    if index >= json.materials.len() {
        losses.index_out_of_range += 1;
        return PrimitiveMaterial::Unusable;
    }
    let material = document
        .materials()
        .nth(index)
        .expect("index is bounds-checked against document.materials above");
    let metallic_roughness = material.pbr_metallic_roughness();
    let factor = metallic_roughness.base_color_factor();
    let Some((color, alpha)) = validate_factor(factor, losses) else {
        return PrimitiveMaterial::Unusable;
    };
    // ADR-0039 D4: `rvt` 0.24.0 writes `metallicFactor`/`roughnessFactor` for
    // every material, derived heuristically from the material **name** (its
    // `src/ifc/pbr.rs`), so they are read as PBR scalars and reported as a
    // heuristic. A material that declares neither keeps `pbr: None` — no glTF
    // spec default is substituted. An unusable pair drops the whole PBR
    // channel and is counted; it is never clamped into a plausible value.
    let pbr = if declares_pbr_factor(raw, index) {
        let factors = validate_pbr_factors(
            metallic_roughness.metallic_factor(),
            metallic_roughness.roughness_factor(),
        );
        if factors.is_none() {
            *pbr_ignored += 1;
        }
        factors
    } else {
        None
    };
    // glTF's default `alphaMode` is OPAQUE, where the alpha value is ignored;
    // MASK is a cutout, not a translucency, and has no `Mesh` equivalent, so it
    // too is drawn opaque. Only BLEND carries an opacity the database can store.
    let opacity = match material.alpha_mode() {
        AlphaMode::Blend if alpha < 1.0 => Some(alpha),
        _ => None,
    };
    PrimitiveMaterial::Usable(MaterialStyle {
        color,
        opacity,
        alpha_chosen: opacity.is_some() && alpha_is_chosen(&material),
        pbr,
    })
}
/// Whether `rvt` chose this material's alpha instead of reading it.
///
/// The patched exporter (ADR-0035) writes `extras.alphaSource`: `"file"` when
/// the alpha is one minus the material's own Revit transparency, `"rvt-rs"`
/// when the exporter chose it — a category's default alpha, or the most
/// transparent constituent applied to a body drawn whole. A GLB without the
/// field (a synthetic fixture, or a pre-patch `rvt`) is read as the file's own
/// alpha, which is what this reader assumed before the patch.
pub(crate) fn alpha_is_chosen(material: &gltf::Material<'_>) -> bool {
    let Some(raw) = material.extras().as_ref() else {
        return false;
    };
    let Ok(extras) = serde_json::from_str::<serde_json::Value>(raw.get()) else {
        return false;
    };
    extras.get("alphaSource").and_then(|value| value.as_str()) == Some("rvt-rs")
}
/// The model-entity index a node's `extras.entityIndex` names, when it carries
/// one (`rvt` writes it on every drawable element node).
pub(crate) fn node_entity_index(node: &Node<'_>) -> Option<usize> {
    let raw = node.extras().as_ref()?;
    let extras = serde_json::from_str::<serde_json::Value>(raw.get()).ok()?;
    let index = extras.get("entityIndex")?.as_u64()?;
    usize::try_from(index).ok()
}
/// Validate a glTF `baseColorFactor` and convert its RGB to stored sRGB.
///
/// Returns the colour and the alpha, or `None` after counting the reason when
/// a component is NaN/infinite or outside `[0, 1]` (the glTF spec range). A
/// non-finite or out-of-range factor is never clamped into a plausible colour:
/// the caller keeps `ByLayer` and reports it.
pub(crate) fn validate_factor(
    factor: [f32; 4],
    losses: &mut MaterialLosses,
) -> Option<([u8; 3], f32)> {
    if factor.iter().any(|value| !value.is_finite()) {
        losses.non_finite += 1;
        return None;
    }
    if factor.iter().any(|value| !(0.0..=1.0).contains(value)) {
        losses.out_of_range += 1;
        return None;
    }
    Some((
        [
            linear_to_srgb_byte(factor[0]),
            linear_to_srgb_byte(factor[1]),
            linear_to_srgb_byte(factor[2]),
        ],
        factor[3],
    ))
}
/// Linear glTF `baseColorFactor` component -> the sRGB byte the database stores.
///
/// This is the IEC 61966-2-1 transfer function, i.e. the exact inverse of the
/// linearisation `rvt` applies to its own sRGB materials (`rvt`
/// `src/ifc/gltf.rs:828-836`), not a `powf(1.0 / 2.2)` shortcut: linear below
/// `0.0031308`, `1.055 * c^(1/2.4) - 0.055` above it. Rounded to nearest and
/// clamped to `0..=255` (callers reject out-of-range factors first; the clamp
/// is defence in depth).
pub(crate) fn linear_to_srgb_byte(linear: f32) -> u8 {
    let clamped = linear.clamp(0.0, 1.0) as f64;
    let encoded = if clamped <= 0.003_130_8 {
        12.92 * clamped
    } else {
        1.055 * clamped.powf(1.0 / 2.4) - 0.055
    };
    (encoded * 255.0).round().clamp(0.0, 255.0) as u8
}
pub(crate) fn read_positions(
    accessor: &Accessor<'_>,
    blob: Option<&[u8]>,
) -> CadResult<Vec<Point3>> {
    if accessor.data_type() != DataType::F32 || accessor.dimensions() != Dimensions::Vec3 {
        return Err(CadError::CorruptData(format!(
            "{GLB_INVALID}: a POSITION accessor is {:?}/{:?}, not F32/Vec3",
            accessor.data_type(),
            accessor.dimensions()
        )));
    }
    let (data, stride, count) = accessor_window(accessor, blob, 12)?;
    let mut out = Vec::with_capacity(count);
    for index in 0..count {
        let bytes = &data[index * stride..index * stride + 12];
        out.push(read_vec3(bytes));
    }
    Ok(out)
}
pub(crate) fn read_normals(accessor: &Accessor<'_>, blob: Option<&[u8]>) -> Option<Vec<Point3>> {
    if accessor.data_type() != DataType::F32 || accessor.dimensions() != Dimensions::Vec3 {
        return None;
    }
    let (data, stride, count) = accessor_window(accessor, blob, 12).ok()?;
    let mut out = Vec::with_capacity(count);
    for index in 0..count {
        out.push(read_vec3(&data[index * stride..index * stride + 12]));
    }
    Some(out)
}
pub(crate) fn read_indices(
    primitive: &Primitive<'_>,
    positions: &[Point3],
    blob: Option<&[u8]>,
) -> CadResult<Vec<u32>> {
    let Some(accessor) = primitive.indices() else {
        // Non-indexed triangle soup.
        if !positions.len().is_multiple_of(3) {
            return Err(CadError::CorruptData(format!(
                "{GLB_INVALID}: a non-indexed triangle primitive has {} vertices, not a \
                 multiple of 3",
                positions.len()
            )));
        }
        return Ok((0..positions.len() as u32).collect());
    };
    if accessor.dimensions() != Dimensions::Scalar
        || !matches!(
            accessor.data_type(),
            DataType::U8 | DataType::U16 | DataType::U32
        )
    {
        return Err(CadError::CorruptData(format!(
            "{GLB_INVALID}: an index accessor is {:?}/{:?}, not an unsigned scalar",
            accessor.data_type(),
            accessor.dimensions()
        )));
    }
    let element = match accessor.data_type() {
        DataType::U8 => 1,
        DataType::U16 => 2,
        DataType::U32 => 4,
        _ => unreachable!("guarded above"),
    };
    let (data, stride, count) = accessor_window(&accessor, blob, element)?;
    let mut out = Vec::with_capacity(count);
    for index in 0..count {
        let bytes = &data[index * stride..index * stride + element];
        out.push(match element {
            1 => u32::from(bytes[0]),
            2 => u32::from(u16::from_le_bytes([bytes[0], bytes[1]])),
            _ => u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]),
        });
    }
    Ok(out)
}
/// Resolve an accessor to `(slice, stride, count)`, refusing sparse accessors
/// (this lane never produces them) and every read past the BIN chunk.
pub(crate) fn accessor_window<'a>(
    accessor: &Accessor<'_>,
    blob: Option<&'a [u8]>,
    element_size: usize,
) -> CadResult<(&'a [u8], usize, usize)> {
    if accessor.sparse().is_some() {
        return Err(CadError::Unsupported(format!(
            "{SPARSE_ACCESSOR}: a sparse glTF accessor is not supported"
        )));
    }
    let Some(view) = accessor.view() else {
        return Err(CadError::CorruptData(format!(
            "{MESH_WITHOUT_POSITIONS}: a glTF accessor has no buffer view"
        )));
    };
    if view.buffer().index() != 0 {
        return Err(CadError::CorruptData(format!(
            "{GLB_INVALID}: an accessor reads buffer {}, but a GLB carries only the binary \
             chunk in buffer 0",
            view.buffer().index()
        )));
    }
    let Some(blob) = blob else {
        return Err(CadError::CorruptData(format!(
            "{GLB_INVALID}: the GLB has no binary chunk for its accessors"
        )));
    };
    let stride = view.stride().unwrap_or(element_size);
    let start = view.offset() + accessor.offset();
    let count = accessor.count();
    let end = if count == 0 {
        start
    } else {
        start
            .checked_add(stride.saturating_mul(count - 1))
            .and_then(|value| value.checked_add(element_size))
            .ok_or_else(|| {
                CadError::CorruptData(format!("{GLB_INVALID}: a glTF accessor range overflows"))
            })?
    };
    let data = blob.get(start..end).ok_or_else(|| {
        CadError::CorruptData(format!(
            "{GLB_INVALID}: a glTF accessor reads bytes {start}..{end} past the {} byte BIN chunk",
            blob.len()
        ))
    })?;
    Ok((data, stride, count))
}
pub(crate) fn read_vec3(bytes: &[u8]) -> Point3 {
    Point3 {
        x: f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) as f64,
        y: f32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]) as f64,
        z: f32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]) as f64,
    }
}
pub(crate) fn check_mesh_limits(
    name: &str,
    triangles: usize,
    limits: &ImportLimits,
) -> CadResult<()> {
    if let Some(max) = limits.max_mesh_faces {
        if triangles > max {
            return Err(CadError::InvalidInput(format!(
                "glTF node {name:?} has {triangles} triangle(s), over the {max} face import limit"
            )));
        }
    }
    if let Some(max) = limits.max_mesh_face_indices {
        let indices = triangles.saturating_mul(3);
        if indices > max {
            return Err(CadError::InvalidInput(format!(
                "glTF node {name:?} has {indices} face corner indices, over the {max} face-index \
                 import limit"
            )));
        }
    }
    Ok(())
}
/// `glTF [col][row]` -> row-major affine, in f64.
pub(crate) fn local_matrix(node: &Node<'_>) -> CadResult<[[f64; 4]; 4]> {
    let matrix = node.transform().matrix();
    let mut out = [[0.0f64; 4]; 4];
    for (row, output) in out.iter_mut().enumerate() {
        for (column, value) in output.iter_mut().enumerate() {
            *value = matrix[column][row] as f64;
        }
    }
    if !out.iter().flatten().all(|value| value.is_finite()) {
        return Err(CadError::CorruptData(format!(
            "{INVALID_TRANSFORM}: glTF node {} has a non-finite transform",
            node.index()
        )));
    }
    Ok(out)
}
