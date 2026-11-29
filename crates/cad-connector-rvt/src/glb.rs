//! Unit 2: a single-buffer GLB -> neutral meshes in the CAD frame.
//!
//! This is the half that can be tested without any Revit file: a synthetic GLB
//! with two translated nodes proves that the **world** transform of every node
//! is applied. A naive read of mesh-local positions would stack both nodes at
//! the origin — the exact failure the STEP and IFC lanes had to prove they
//! avoided.
//!
//! Frame and units are fixed by the intermediate format, not assumed:
//!
//! * glTF 2.0 is **metres, +Y up** (spec). `rvt` writes exactly that: its
//!   element nodes are in feet, and one root node carries
//!   `Z_UP_FEET_TO_Y_UP_METRES` (`rvt` `src/ifc/gltf.rs:286`), a `0.3048`
//!   scale with a `(x, y, z) -> (x, z, -y)` axis swap. World transforms are
//!   therefore applied first, then the glTF frame is mapped back to the CAD
//!   convention `(x, y, z) -> (x, -z, y)`, so stored coordinates are **metres,
//!   +Z up**.
//! * Every node matrix is **column-major** (`gltf::scene::Transform::matrix`,
//!   `src/scene/mod.rs:13`), and a child's world matrix is
//!   `parent_world * local`.
//!
//! Only triangle primitives are converted. Non-indexed triangle soup is
//! accepted; strip/fan modes are skipped and counted so no primitive
//! disappears silently.
//!
//! **Materials are colours only.** `rvt` emits one `glTF` material per Revit
//! category, per layer colour (RE-53) and per element whose type draws in one
//! material (RE-82), each carrying a linear `pbrMetallicRoughness.
//! baseColorFactor` (`rvt` `src/ifc/gltf.rs:352-396`, `:616-646`). The factor is
//! converted back to the sRGB bytes `cad_db::EntityColor::Explicit` stores
//! (the exact inverse of `rvt`'s own `colour_material` linearisation, `rvt`
//! `src/ifc/gltf.rs:828`), and its alpha becomes
//! `cad_db::EntityTransparency::Explicit` (opacity: `1.0` opaque). `rvt` 0.24.0
//! emits **no textures at all** — no `images`/`textures`/`samplers`, no
//! `TEXCOORD_*` — and this reader imports none (ADR-0038 D6 keeps RVT textures
//! out of phase A because the patch ledger must not grow). A `TEXCOORD_*`
//! attribute or an `images`/`textures` entry is therefore counted in
//! [`GlbScene::texture_references`] and reported as
//! `import.rvt.texture_not_imported`: the only honest reading is that the
//! vendored writer changed, so the loss is named rather than silently dropped.
//!
//! A primitive without a material keeps `ByLayer`, and every unusable material
//! (out-of-range index, non-finite or out-of-range factor, or conflicting
//! materials inside one merged node) also keeps `ByLayer` and is counted, never
//! guessed.
//!
//! **PBR scalars (ADR-0039 D4).** `rvt` 0.24.0 also writes
//! `pbrMetallicRoughness.metallicFactor`/`roughnessFactor` for every material,
//! but its own `src/ifc/pbr.rs` derives them **heuristically from the material
//! name** — they are not Revit-authored values (`src/ifc/gltf.rs` says so
//! itself: "Metallic and roughness are always rvt-rs's"). This reader imports
//! them as [`MeshPbr`] with only those two scalars filled in (no emissive, no
//! textures: `rvt` 0.24.0 emits none) and reports one document-level
//! `import.rvt.pbr_heuristic` note so neither the import nor the renderer
//! presents them as the file's own material data. A factor that is non-finite
//! or outside glTF's `[0, 1]` range is **not** clamped: the primitive stores no
//! `MeshPbr` and the loss is counted for `import.rvt.pbr_ignored` (Partial).
//!
//! Whether a material *declares* either scalar is decided from the raw JSON
//! chunk, not the typed view: `gltf` 1.4.1 fills in the spec default (`1.0`)
//! for an absent key, and ADR-0039 D1 requires a material that declares no PBR
//! scalar to stay `Mesh.pbr = None` rather than acquire glTF's default (which
//! would draw an unlit CAD body as black metal).

#![allow(unused_imports, unused_macros)]
use cad_connector_core::ImportLimits;
use cad_domain::{CadError, CadResult, Mesh, MeshPbr, Point3};
use gltf::accessor::{Accessor, DataType, Dimensions};
use gltf::buffer::Source;
use gltf::material::AlphaMode;
use gltf::mesh::Mode;
use gltf::{Document, Gltf, Node, Primitive, Semantic};

use crate::pbr::{declares_pbr_factor, json_chunk, validate_pbr_factors};
use crate::{
    EMPTY_GLB, EXTERNAL_BUFFER, GLB_INVALID, INDEX_OUT_OF_RANGE, INVALID_TRANSFORM,
    MESH_WITHOUT_POSITIONS, NODE_CYCLE, NON_FINITE_VERTEX, NO_SCENE, SPARSE_ACCESSOR,
};

mod build_primitive;
mod max_node_depth;
mod multiply;
pub(crate) use build_primitive::{
    accessor_window, alpha_is_chosen, build_primitive, check_mesh_limits, linear_to_srgb_byte,
    local_matrix, node_entity_index, read_indices, read_normals, read_positions, read_vec3,
    resolve_material, validate_factor,
};
pub use max_node_depth::{read_glb, GlbScene, MaterialLosses, PlacedMesh};
pub(crate) use max_node_depth::{
    visit_node, MaterialStyle, MeshBuild, PrimitiveMaterial, IDENTITY, MAX_NODE_DEPTH,
};
pub(crate) use multiply::{
    apply, index_to_u32, is_zero_area, multiply, normal_matrix, to_cad_frame, transform_normals,
};
