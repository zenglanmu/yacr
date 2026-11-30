//! Document materials (SketchUp Paint Bucket), `.ymodel` minor 19.
//!
//! A document owns a small table of named **flat** materials — a name, an sRGB
//! colour and a transparency — plus one assignment per painted entity. A
//! material is a look, not geometry: it never changes an entity's type, layer or
//! shape, and an unpainted entity keeps its own `ByLayer`/explicit colour.
//!
//! # Scope
//!
//! Paint targets a **whole entity** or, when the selection carries a
//! `SubElementId`, one **mesh face** (`Mesh.face_sources`). A face assignment is
//! keyed by `(entity, face source key)` and wins over the entity's assignment for
//! that face; the renderer splits the mesh per material. A face key that no
//! longer exists in the mesh is inert (mesh edits can drop faces); the report
//! names that state instead of pretending the paint is visible. Textures are not
//! modelled: the built-in catalogue and every document material are flat
//! colours, and the mesh texture/PBR channels that importers fill stay untouched
//! by this table.
//!
//! # Bounds and names
//!
//! [`MATERIAL_CAP`] = **256** rows. Adding a row at the cap is refused by name
//! rather than evicting one, so an undo never has to resurrect a silently
//! dropped material. Names are trimmed, non-empty, at most
//! [`MAX_MATERIAL_NAME_CHARS`] characters, without control characters, and
//! unique case-insensitively; resolving a name is exact-first then a unique
//! case-insensitive match, exactly like the named-view table.
//!
//! # Assignments
//!
//! The map is keyed by [`EntityId`]; deleting an entity drops its assignment in
//! the database's one prune point, and the archive codec refuses an assignment
//! whose entity or material does not exist. An assignment to a missing material
//! is a malformed document, never a silently ignored row.

#![allow(unused_imports, unused_macros)]
use std::collections::BTreeMap;
use std::fmt;

use crate::EntityId;

/// Stable refusal markers.
pub mod markers {
    /// The name is empty, too long or contains a control character.
    pub const MATERIAL_NAME_INVALID: &str = "material.name_invalid";
    /// The transparency is not finite or outside `0..=1`.
    pub const MATERIAL_TRANSPARENCY_INVALID: &str = "material.transparency_invalid";
    /// The serialized table holds more rows than [`super::MATERIAL_CAP`].
    pub const MATERIAL_TABLE_TOO_LARGE: &str = "material.table_too_large";
    /// Adding a new name would exceed [`super::MATERIAL_CAP`].
    pub const MATERIAL_CAP_EXCEEDED: &str = "material.cap_exceeded";
    /// Two rows share a name (case-insensitively).
    pub const MATERIAL_DUPLICATE_NAME: &str = "material.duplicate_name";
    /// Two rows share a sequence.
    pub const MATERIAL_DUPLICATE_SEQ: &str = "material.duplicate_seq";
    /// The table has no row of that name / sequence.
    pub const MATERIAL_UNKNOWN: &str = "material.unknown";
    /// An assignment names a material the table does not hold.
    pub const MATERIAL_ASSIGNMENT_MISSING: &str = "material.assignment_missing";
    /// A face assignment names an empty/untrimmed/over-long/control key.
    pub const MATERIAL_FACE_KEY_INVALID: &str = "material.face_key_invalid";
    /// A material texture key is not the canonical `<32 hex>.png|jpg` form.
    pub const MATERIAL_TEXTURE_INVALID: &str = "material.texture_invalid";
    /// A new face paint would exceed [`super::MATERIAL_FACE_CAP`].
    pub const MATERIAL_FACE_CAP_EXCEEDED: &str = "material.face_cap_exceeded";
    /// A paint write would leave the document exactly as it was.
    pub const MATERIAL_NO_CHANGE: &str = "material.no_change";
}

mod material_cap;
mod material_look;
mod new;
pub use material_cap::{
    Material, MaterialDocument, MaterialError, MaterialSeq, MATERIAL_CAP, MATERIAL_FACE_CAP,
    MAX_FACE_KEY_CHARS, MAX_MATERIAL_NAME_CHARS,
};
pub use material_look::MaterialLook;
pub(crate) use new::validate_face_key;
pub use new::{builtin_material, color_hex, BUILTIN_MATERIALS};
