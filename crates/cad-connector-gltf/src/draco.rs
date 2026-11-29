//! `KHR_draco_mesh_compression` support for the glTF importer.
//!
//! The glTF crate does not decode Draco. A document that marks
//! `KHR_draco_mesh_compression` as required fails its parser outright, and a
//! Draco primitive's accessors have no `bufferView` (the vertices live inside
//! the compressed stream), which the crate's validator also rejects. This module
//! does two things, both explicit:
//!
//! * [`prepare_document`] rewrites the JSON so the crate's *ordinary* validator
//!   accepts the document: each Draco accessor gets the compressed bufferView as
//!   a placeholder (the typed reader is never used for those accessors), and the
//!   extension is removed from `extensionsRequired` only after this importer has
//!   claimed it. Every other validation rule still runs, so a malformed document
//!   keeps failing before any geometry is touched.
//! * [`geometry`] decodes one primitive's Draco stream with `draco-oxide` and
//!   returns the same neutral attribute arrays the uncompressed path reads:
//!   positions, optional normals, optional vertex colours, every `TEXCOORD_n`
//!   set, and triangle indices. A semantic this importer cannot represent is
//!   reported, never silently dropped.
//!
//! The compressed bytes are never written to the CAD document. Draco is a
//! transport encoding; the stored mesh is the decoded triangle geometry on the
//! same layer/colour path as any other glTF primitive.

use std::borrow::Cow;
use std::collections::BTreeMap;

use cad_connector_core::MeshImport;
use cad_domain::{CadError, CadResult, Diagnostic};
use draco_oxide_core::attribute::Attribute;
use draco_oxide_core::types::{NdVector, PointIdx, Vector};
use draco_oxide_decoder::decode_mesh;
use serde_json::Value;

use crate::buffers::ResolvedBuffer;
use crate::{
    DIAG_DRACO_ATTRIBUTE_MISSING, DIAG_DRACO_ATTRIBUTE_UNSUPPORTED, DIAG_DRACO_BUFFER,
    DIAG_DRACO_DECODE,
};

/// The glTF extension name this module handles.
pub(crate) const EXTENSION: &str = "KHR_draco_mesh_compression";

/// One decoded Draco primitive, in the glTF (+Y up, metres) frame.
pub(crate) struct DracoGeometry {
    pub(crate) positions: Vec<[f32; 3]>,
    pub(crate) normals: Option<Vec<[f32; 3]>>,
    pub(crate) colors: Option<Vec<[f32; 4]>>,
    pub(crate) uvs: BTreeMap<u32, Vec<[f32; 2]>>,
    pub(crate) indices: Vec<u32>,
}

impl DracoGeometry {
    fn empty() -> Self {
        Self {
            positions: Vec::new(),
            normals: None,
            colors: None,
            uvs: BTreeMap::new(),
            indices: Vec::new(),
        }
    }
}

/// Rewrite the document JSON so the `gltf` crate's validator accepts Draco
/// primitives, returning rebuilt bytes when the document carries at least one.
///
/// Only the two facts a Draco primitive legitimately violates are changed: the
/// accessor `bufferView` placeholder and the `extensionsRequired` entry. A body
/// that is invalid for any other reason still fails `gltf::Gltf::from_slice`,
/// so this is not a general validation bypass.
pub(crate) fn prepare_document(json: &mut Value, bytes: &[u8]) -> CadResult<Option<Vec<u8>>> {
    let Some(meshes) = json.get("meshes").and_then(Value::as_array) else {
        return Ok(None);
    };
    // Collect first: the object we read from cannot stay borrowed while the
    // accessor array is mutated.
    let mut placeholders: Vec<(usize, u64)> = Vec::new();
    let mut found = false;
    for mesh in meshes {
        let Some(primitives) = mesh.get("primitives").and_then(Value::as_array) else {
            continue;
        };
        for primitive in primitives {
            let Some(extension) = primitive
                .get("extensions")
                .and_then(|extensions| extensions.get(EXTENSION))
            else {
                continue;
            };
            found = true;
            let buffer_view = extension
                .get("bufferView")
                .and_then(Value::as_u64)
                .ok_or_else(|| {
                    CadError::CorruptData(format!(
                        "{DIAG_DRACO_BUFFER}: a {EXTENSION} primitive has no integer bufferView"
                    ))
                })?;
            // The primitive's own `attributes` map names glTF accessors; the
            // extension's map names Draco unique attribute ids and is read by
            // `geometry` instead.
            if let Some(attributes) = primitive.get("attributes").and_then(Value::as_object) {
                for accessor in attributes.values().filter_map(Value::as_u64) {
                    let accessor = usize::try_from(accessor).map_err(|_| {
                        CadError::CorruptData(format!(
                            "{DIAG_DRACO_BUFFER}: a Draco primitive names accessor {accessor}, \
                             which is outside this target's usize"
                        ))
                    })?;
                    placeholders.push((accessor, buffer_view));
                }
            }
            if let Some(accessor) = primitive.get("indices").and_then(Value::as_u64) {
                let accessor = usize::try_from(accessor).map_err(|_| {
                    CadError::CorruptData(format!(
                        "{DIAG_DRACO_BUFFER}: a Draco primitive names index accessor {accessor}, \
                         which is outside this target's usize"
                    ))
                })?;
                placeholders.push((accessor, buffer_view));
            }
        }
    }
    if !found {
        return Ok(None);
    }

    let accessors = json
        .get_mut("accessors")
        .and_then(Value::as_array_mut)
        .ok_or_else(|| {
            CadError::CorruptData(format!(
                "{DIAG_DRACO_BUFFER}: the document has a Draco primitive but no accessors array"
            ))
        })?;
    for (accessor, buffer_view) in placeholders {
        let entry = accessors.get_mut(accessor).ok_or_else(|| {
            CadError::CorruptData(format!(
                "{DIAG_DRACO_BUFFER}: a Draco attribute names accessor {accessor}, which the \
                 document does not declare"
            ))
        })?;
        let object = entry.as_object_mut().ok_or_else(|| {
            CadError::CorruptData(format!(
                "{DIAG_DRACO_BUFFER}: accessor {accessor} is not a JSON object"
            ))
        })?;
        // Only a Draco accessor's missing view is filled in. An exporter that
        // left a real bufferView on one attribute keeps it; the typed reader is
        // still not used for this primitive.
        if object.contains_key("bufferView") {
            continue;
        }
        object.insert("bufferView".to_string(), Value::from(buffer_view));
        // The compressed view is not laid out like the accessor, so a source
        // byteOffset would be meaningless. The typed reader is never used for a
        // Draco accessor; this keeps the placeholder honest.
        object.remove("byteOffset");
    }

    // This importer owns the extension; removing it from `extensionsRequired`
    // only stops the crate's generic "unsupported extension" rule. The geometry
    // is decoded below, and a stream that fails to decode is a named refusal.
    if let Some(required) = json
        .get_mut("extensionsRequired")
        .and_then(Value::as_array_mut)
    {
        required.retain(|extension| extension.as_str() != Some(EXTENSION));
    }

    let json = serde_json::to_vec(json)
        .map_err(|error| CadError::CorruptData(format!("{DIAG_DRACO_BUFFER}: {error}")))?;
    if bytes.starts_with(b"glTF") {
        let glb = gltf::binary::Glb::from_slice(bytes)
            .map_err(|error| CadError::CorruptData(format!("{DIAG_DRACO_BUFFER}: {error}")))?;
        let rebuilt = gltf::binary::Glb {
            header: glb.header,
            json: Cow::Owned(json),
            bin: glb.bin,
        }
        .to_vec()
        .map_err(|error| CadError::CorruptData(format!("{DIAG_DRACO_BUFFER}: {error}")))?;
        Ok(Some(rebuilt))
    } else {
        Ok(Some(json))
    }
}

/// Decode one primitive's Draco stream, or `None` when it carries no extension.
///
/// Semantics this importer cannot store are recorded on `import`; a malformed
/// extension or stream is a named [`CadError`], never an empty mesh.
pub(crate) fn geometry(
    json: &Value,
    buffers: &[ResolvedBuffer<'_>],
    mesh_index: usize,
    primitive_index: usize,
    label: &str,
    import: &mut MeshImport,
) -> CadResult<Option<DracoGeometry>> {
    let Some(extension) = json
        .get("meshes")
        .and_then(|meshes| meshes.get(mesh_index))
        .and_then(|mesh| mesh.get("primitives"))
        .and_then(|primitives| primitives.get(primitive_index))
        .and_then(|primitive| primitive.get("extensions"))
        .and_then(|extensions| extensions.get(EXTENSION))
    else {
        return Ok(None);
    };
    let buffer_view = extension
        .get("bufferView")
        .and_then(Value::as_u64)
        .ok_or_else(|| {
            CadError::CorruptData(format!(
                "{DIAG_DRACO_BUFFER}: {label}: {EXTENSION} has no integer bufferView"
            ))
        })?;
    let attributes = extension
        .get("attributes")
        .and_then(Value::as_object)
        .ok_or_else(|| {
            CadError::CorruptData(format!(
                "{DIAG_DRACO_BUFFER}: {label}: {EXTENSION} has no attributes object"
            ))
        })?;
    let bytes = buffer_view_bytes(json, buffers, buffer_view, label)?;
    let mesh = decode_mesh(bytes)
        .map_err(|error| CadError::CorruptData(format!("{DIAG_DRACO_DECODE}: {label}: {error}")))?;

    if mesh.faces.is_empty() {
        // The primitive declares triangles but the stream carries none. Return
        // an empty geometry so the ordinary "no POSITION / no triangle" path
        // reports it instead of inventing a mesh.
        return Ok(Some(DracoGeometry::empty()));
    }

    let position_id = attributes.get("POSITION").and_then(Value::as_u64);
    let Some(position_id) = position_id else {
        return Ok(Some(DracoGeometry::empty()));
    };
    let positions = read_vec3(attribute(&mesh, position_id, label)?, label)?;
    if positions.is_empty() {
        return Ok(Some(DracoGeometry::empty()));
    }

    let normals = match attributes.get("NORMAL").and_then(Value::as_u64) {
        Some(id) => Some(read_vec3(attribute(&mesh, id, label)?, label)?),
        None => None,
    };
    let colors = match attributes.get("COLOR_0").and_then(Value::as_u64) {
        Some(id) => Some(read_colors(attribute(&mesh, id, label)?, label)?),
        None => None,
    };
    let mut uvs = BTreeMap::new();
    for (semantic, id) in attributes {
        if let Some(set) = semantic
            .strip_prefix("TEXCOORD_")
            .and_then(|set| set.parse::<u32>().ok())
        {
            let Some(id) = id.as_u64() else { continue };
            uvs.insert(set, read_vec2(attribute(&mesh, id, label)?, label)?);
        } else if !matches!(semantic.as_str(), "POSITION" | "NORMAL" | "COLOR_0") {
            import.record(
                Diagnostic {
                    object: None,
                    code: DIAG_DRACO_ATTRIBUTE_UNSUPPORTED.into(),
                    message: format!(
                        "{label}: Draco attribute `{semantic}` has no neutral-mesh channel and \
                         was not imported"
                    ),
                },
                Some(format!(
                    "{label}: a Draco attribute `{semantic}` was not imported"
                )),
            );
        }
    }

    let mut indices = Vec::with_capacity(mesh.faces.len() * 3);
    for face in &mesh.faces {
        for point in face {
            let index = usize::from(*point);
            let index = u32::try_from(index).map_err(|_| {
                CadError::CorruptData(format!(
                    "{DIAG_DRACO_DECODE}: {label}: a Draco point index is outside the u32 range"
                ))
            })?;
            if index as usize >= positions.len() {
                return Err(CadError::CorruptData(format!(
                    "{}: {label}: a Draco triangle references point {index}, outside the \
                     {}-point primitive",
                    crate::DIAG_INDEX_OUT_OF_RANGE,
                    positions.len()
                )));
            }
            indices.push(index);
        }
    }

    Ok(Some(DracoGeometry {
        positions,
        normals,
        colors,
        uvs,
        indices,
    }))
}

/// Find a decoded attribute by its Draco unique id.
fn attribute<'a>(
    mesh: &'a draco_oxide_core::mesh::Mesh,
    id: u64,
    label: &str,
) -> CadResult<&'a Attribute> {
    mesh.attributes
        .iter()
        .find(|attribute| attribute.get_id().as_usize() as u64 == id)
        .ok_or_else(|| {
            CadError::CorruptData(format!(
                "{DIAG_DRACO_ATTRIBUTE_MISSING}: {label}: the extension names Draco attribute \
                 unique id {id}, which the decoded stream does not contain"
            ))
        })
}

/// Read `N`-component attributes into f32 vectors for every decoded point.
///
/// `decode_mesh` applies Draco's dequantization transform, so a float attribute
/// arrives as `f32`. Integer component types still reach this function for
/// attributes the encoder stored verbatim; they are widened exactly.
macro_rules! read_components {
    ($n:literal, $ty:ty, $attribute:ident) => {{
        let points = $attribute.len();
        let mut out = Vec::with_capacity(points);
        for point in 0..points {
            let value: NdVector<$n, $ty> = $attribute.get(PointIdx::from(point));
            let mut vector = [0.0f32; $n];
            for (index, slot) in vector.iter_mut().enumerate() {
                *slot = *value.get(index) as f32;
            }
            out.push(vector);
        }
        out
    }};
}

macro_rules! define_read_vec {
    ($name:ident, $n:literal) => {
        fn $name(attribute: &Attribute, label: &str) -> CadResult<Vec<[f32; $n]>> {
            if attribute.get_num_components() != $n {
                return Err(CadError::CorruptData(format!(
                    "{DIAG_DRACO_DECODE}: {label}: a Draco attribute has {} components where \
                     {} were needed",
                    attribute.get_num_components(),
                    $n
                )));
            }
            let values = match attribute.get_component_type() {
                draco_oxide_core::attribute::ComponentDataType::F32 => {
                    read_components!($n, f32, attribute)
                }
                draco_oxide_core::attribute::ComponentDataType::U8 => {
                    read_components!($n, u8, attribute)
                }
                draco_oxide_core::attribute::ComponentDataType::U16 => {
                    read_components!($n, u16, attribute)
                }
                draco_oxide_core::attribute::ComponentDataType::U32 => {
                    read_components!($n, u32, attribute)
                }
                draco_oxide_core::attribute::ComponentDataType::I8 => {
                    read_components!($n, i8, attribute)
                }
                draco_oxide_core::attribute::ComponentDataType::I16 => {
                    read_components!($n, i16, attribute)
                }
                draco_oxide_core::attribute::ComponentDataType::I32 => {
                    read_components!($n, i32, attribute)
                }
                other => {
                    return Err(CadError::Unsupported(format!(
                        "{DIAG_DRACO_DECODE}: {label}: Draco attribute component type {other:?} \
                         is not representable"
                    )));
                }
            };
            // Non-finite values are handled by the shared primitive path exactly
            // as in the uncompressed case: positions are refused by
            // `DIAG_NON_FINITE_VERTEX`, normals/colours/UVs are dropped as a
            // whole with their own diagnostics. Aborting here would make a
            // single bad normal lose the geometry.
            Ok(values)
        }
    };
}

define_read_vec!(read_vec2, 2);
define_read_vec!(read_vec3, 3);
define_read_vec!(read_vec4, 4);

/// `COLOR_0` is VEC3 or VEC4; the neutral mesh stores linear RGBA for the
/// existing sRGB conversion.
fn read_colors(attribute: &Attribute, label: &str) -> CadResult<Vec<[f32; 4]>> {
    match attribute.get_num_components() {
        3 => Ok(read_vec3(attribute, label)?
            .into_iter()
            .map(|[r, g, b]| [r, g, b, 1.0])
            .collect()),
        4 => read_vec4(attribute, label),
        components => Err(CadError::CorruptData(format!(
            "{DIAG_DRACO_DECODE}: {label}: COLOR_0 has {components} components, not 3 or 4"
        ))),
    }
}

/// Slice one buffer view out of its resolved buffer, with every bound checked.
fn buffer_view_bytes<'a>(
    json: &Value,
    buffers: &'a [ResolvedBuffer<'a>],
    index: u64,
    label: &str,
) -> CadResult<&'a [u8]> {
    let view = json
        .get("bufferViews")
        .and_then(Value::as_array)
        .and_then(|views| views.get(index as usize))
        .ok_or_else(|| {
            CadError::CorruptData(format!(
                "{DIAG_DRACO_BUFFER}: {label}: Draco bufferView {index} does not exist"
            ))
        })?;
    let buffer = view.get("buffer").and_then(Value::as_u64).ok_or_else(|| {
        CadError::CorruptData(format!(
            "{DIAG_DRACO_BUFFER}: {label}: Draco bufferView {index} names no buffer"
        ))
    })?;
    let offset = view.get("byteOffset").and_then(Value::as_u64).unwrap_or(0);
    let length = view
        .get("byteLength")
        .and_then(Value::as_u64)
        .ok_or_else(|| {
            CadError::CorruptData(format!(
                "{DIAG_DRACO_BUFFER}: {label}: Draco bufferView {index} has no byteLength"
            ))
        })?;
    let buffer = buffers.get(buffer as usize).ok_or_else(|| {
        CadError::CorruptData(format!(
            "{DIAG_DRACO_BUFFER}: {label}: Draco bufferView {index} names buffer {buffer}, which \
             the document does not declare"
        ))
    })?;
    let start = usize::try_from(offset).map_err(|_| {
        CadError::CorruptData(format!(
            "{DIAG_DRACO_BUFFER}: {label}: Draco bufferView {index} offset is outside usize"
        ))
    })?;
    let length = usize::try_from(length).map_err(|_| {
        CadError::CorruptData(format!(
            "{DIAG_DRACO_BUFFER}: {label}: Draco bufferView {index} length is outside usize"
        ))
    })?;
    let end = start.checked_add(length).ok_or_else(|| {
        CadError::CorruptData(format!(
            "{DIAG_DRACO_BUFFER}: {label}: Draco bufferView {index} overflows"
        ))
    })?;
    buffer.as_slice().get(start..end).ok_or_else(|| {
        CadError::CorruptData(format!(
            "{DIAG_DRACO_BUFFER}: {label}: Draco bufferView {index} {start}..{end} is outside a \
             {}-byte buffer",
            buffer.as_slice().len()
        ))
    })
}
