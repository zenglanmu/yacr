//! The glTF 2.0 / GLB container writer.
//!
//! The JSON document is built by hand with `serde_json` instead of through
//! `gltf-json` constructors: the output is a closed, deterministic shell around
//! one tightly-packed binary buffer, and an explicit object graph makes the
//! byte layout auditable. There is exactly one buffer and no external file
//! references; `materials[]` exists only for an explicit entity colour and for a
//! base-colour texture.
//!
//! glTF colours are **linear**: stored sRGB vertex colours are decoded once into
//! `COLOR_0` `VEC4` floats, and an explicit entity colour becomes a linear
//! `baseColorFactor` with the entity opacity as alpha.
//!
//! Textures (ADR-0038 D11) are document-owned: a mesh with UV0 **and** resolved
//! texture bytes writes `TEXCOORD_0` plus one `images[]` entry whose bufferView
//! points into the same single buffer, one `textures[]` entry, one explicit
//! linear/repeat `samplers[]` entry, and a material whose
//! `pbrMetallicRoughness` carries `baseColorTexture` (and `baseColorFactor` when
//! the entity also has an explicit colour). A mesh without a texture writes
//! exactly the bytes it wrote before this capability existed.
//!
//! PBR channels (ADR-0039 D5) follow the same shape: `metallicFactor`,
//! `roughnessFactor` and `metallicRoughnessTexture` join `pbrMetallicRoughness`,
//! `normalTexture` (with the authored `scale: 1.0` — the domain stores no separate
//! scale), `occlusionTexture` (with `strength`), `emissiveTexture` and
//! `emissiveFactor` join the material, and every distinct texture key becomes one
//! `images[]`/`textures[]` pair. A mesh with `pbr: None` writes **no** PBR key at
//! all, so an untextured, un-PBR export is byte-identical to the pre-ADR-0039
//! output; a PBR slot whose bytes the document lacks is one
//! `texture_not_written` conversion, and the rest of the material is written.
//!
//! Frame: `cad-db` is +Z up in source units; glTF is **metres, +Y up**. The
//! conversion `(x, y, z) -> (x * s, z * s, -y * s)` is applied once here, at the
//! boundary. Normals get the same rotation without the scale; UVs are a surface
//! parameterisation and are never touched by it.

#![allow(unused_imports, unused_macros)]
use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use cad_db::{EntityColor, EntityTransparency};
use cad_domain::{CadError, CadResult, Point3, Unit, UnitContext};
use serde_json::{json, Value};

use std::collections::BTreeMap;

use crate::export::collect::{Collected, SourceMesh, SourcePbr};
use crate::export::pbr::{self, PbrKey, PbrTextures};
use crate::export::report::ReportBuilder;
use crate::export::texture::{base_colour_texture, Textures, Uv0};
use crate::export::GltfContainer;

mod materials;
mod mismatched_descriptor;
pub(crate) use materials::{assemble_glb, writable_triangles, Builder, MaterialKey, Materials};
pub(crate) use mismatched_descriptor::{
    frame, frame_normal, metres_per_source_unit, normals, opacity, positions, srgb_byte_to_linear,
    write, Written, ARRAY_BUFFER, CHUNK_BIN, CHUNK_JSON, COLORS_DROPPED, DATA_URI_PREFIX,
    DEGENERATE_TRIANGLE, ELEMENT_ARRAY_BUFFER, ENTITY_COLOR_OVERRIDDEN, FLOAT, FRAME_TO_Y_UP,
    LAYER_APPEARANCE, LINEAR, MISMATCHED_DESCRIPTOR, NORMALS_DROPPED, NO_GEOMETRY, REPEAT,
    STORED_EDGES_NOT_WRITTEN, TEXTURE_NOT_WRITTEN, TRIANGLES, UNITS_TO_METRES, UNITS_UNKNOWN,
    UNSIGNED_INT, UNSUPPORTED_GEOMETRY, VERTEX_COLOR_OPACITY,
};
