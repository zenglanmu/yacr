//! Scene traversal: node world transforms into neutral CAD meshes.
//!
//! glTF node matrices are **column-major** (`gltf::scene::Transform::matrix`),
//! and a child's world transform is `parent_world * local`. Positions are
//! transformed in the glTF frame first (metres, +Y up) and then mapped to the
//! CAD frame (metres, +Z up) as `(x, y, z) -> (x, -z, y)`.

#![allow(unused_imports, unused_macros)]
use std::collections::{BTreeMap, BTreeSet};

use cad_connector_core::{ImportLimits, MeshImport};
use cad_db::{EntityColor, EntityRenderAttributes, EntityTransparency};
use cad_domain::{CadError, CadResult, Diagnostic, Mesh, ObjectId, Point3};
use gltf::{
    material::AlphaMode, mesh::Mode, texture::Info as TextureInfo, Node, Primitive, Semantic,
};

use crate::buffers::ResolvedBuffer;
use crate::geometry::{
    apply, check_mesh_limits, is_zero_area, local_matrix, multiply, normal_matrix, to_cad_frame,
    transform_normals,
};
use crate::pbr::{PbrChannels, PbrLosses};
use crate::texture::{
    refusal_marker, resolve_texture_info, PbrDecl, TextureImage, WrapDeclaration, WrapLosses,
};
use crate::{
    DIAG_ALPHA_MASK_NOT_IMPORTED, DIAG_ANIMATION_IGNORED, DIAG_CAMERA_IGNORED, DIAG_COLORS_DROPPED,
    DIAG_DEGENERATE_TRIANGLE, DIAG_EXTERNAL_IMAGE, DIAG_INDEX_OUT_OF_RANGE, DIAG_INVALID_TRANSFORM,
    DIAG_MATERIAL_IGNORED, DIAG_MESH_WITHOUT_POSITIONS, DIAG_NODE_CYCLE, DIAG_NODE_DEPTH,
    DIAG_NON_FINITE_VERTEX, DIAG_NORMALS_DROPPED, DIAG_PRIMITIVE_MODE_IGNORED,
    DIAG_PRIMITIVE_MODE_UNSUPPORTED, DIAG_SKIN_IGNORED, DIAG_SPARSE_ACCESSOR,
    DIAG_TEXTURE_NOT_IMPORTED, DIAG_TEXTURE_TRANSFORM_NOT_IMPORTED, DIAG_TRIANGLE_INDEX_COUNT,
    DIAG_UNREFERENCED_MESH, DIAG_UVS_DROPPED, DIAG_UV_SET_IGNORED, DIAG_VERTEX_ALPHA_DROPPED,
};

mod build_primitive;
mod material_style;
mod max_node_depth;
mod record_losses;
pub(crate) use build_primitive::{build_primitive, MaterialStyle};
pub(crate) use material_style::{linear_to_srgb_byte, material_style};
pub(crate) use max_node_depth::{PrimitiveBuild, SceneWalker, IDENTITY, MAX_NODE_DEPTH};
pub(crate) use record_losses::record_losses;
