#![allow(unused_imports, unused_macros)]
use super::*;
use crate::is_valid_texture_key;

/// How many material rows one document retains.
pub const MATERIAL_CAP: usize = 256;
/// Longest accepted material name, in characters.
pub const MAX_MATERIAL_NAME_CHARS: usize = 64;
/// Longest accepted mesh face-source key, in characters.
pub const MAX_FACE_KEY_CHARS: usize = 256;
/// How many per-face paints one document retains.
pub const MATERIAL_FACE_CAP: usize = 65_536;
/// Table-local identity of one material.
///
/// There is no `IdKind` and no header counter: like a parameter or a group, the
/// sequence is table-local (ADR-0043 D4/D12).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MaterialSeq(pub u64);
/// One named flat material.
#[derive(Debug, Clone, PartialEq)]
pub struct Material {
    /// Table-local identity; stable across renames.
    pub seq: MaterialSeq,
    /// Stored name, trimmed and non-empty.
    pub name: String,
    /// sRGB colour, one byte per channel.
    pub color: [u8; 3],
    /// `0.0` opaque … `1.0` fully transparent.
    pub transparency: f64,
    /// Optional document texture key (`textures/<key>`, ADR-0038 form).
    pub texture: Option<String>,
}
impl Material {
    /// A new opaque material.
    pub fn new(seq: MaterialSeq, name: impl Into<String>, color: [u8; 3]) -> Self {
        Material {
            seq,
            name: name.into(),
            color,
            transparency: 0.0,
            texture: None,
        }
    }

    /// Whether this row answers `name` (trimmed, case-insensitive).
    pub fn has_name(&self, name: &str) -> bool {
        self.name.eq_ignore_ascii_case(name.trim())
    }

    /// The row's single validation point.
    pub fn validate(&self) -> Result<(), MaterialError> {
        if self.name.trim() != self.name {
            return Err(MaterialError::Invalid(
                markers::MATERIAL_NAME_INVALID,
                "a material name is stored trimmed".into(),
            ));
        }
        if self.name.is_empty() {
            return Err(MaterialError::Invalid(
                markers::MATERIAL_NAME_INVALID,
                "a material needs a non-empty name".into(),
            ));
        }
        if self.name.chars().count() > MAX_MATERIAL_NAME_CHARS {
            return Err(MaterialError::Invalid(
                markers::MATERIAL_NAME_INVALID,
                format!(
                    "`{}` is longer than {MAX_MATERIAL_NAME_CHARS} characters",
                    self.name
                ),
            ));
        }
        if self.name.chars().any(char::is_control) {
            return Err(MaterialError::Invalid(
                markers::MATERIAL_NAME_INVALID,
                "a material name cannot contain a control character".into(),
            ));
        }
        if !self.transparency.is_finite() || !(0.0..=1.0).contains(&self.transparency) {
            return Err(MaterialError::Invalid(
                markers::MATERIAL_TRANSPARENCY_INVALID,
                format!(
                    "material `{}` transparency must be finite and in 0..=1, got {}",
                    self.name, self.transparency
                ),
            ));
        }
        if let Some(texture) = &self.texture {
            if !is_valid_texture_key(texture) {
                return Err(MaterialError::Invalid(
                    markers::MATERIAL_TEXTURE_INVALID,
                    format!(
                        "material `{}` texture key `{texture}` is not the canonical \
                         <32 lowercase hex>.png|jpg form",
                        self.name
                    ),
                ));
            }
        }
        Ok(())
    }
}
/// One material-table failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MaterialError {
    /// A stable marker plus a detail, ready for a `CadError`/snapshot error.
    Invalid(&'static str, String),
}
impl MaterialError {
    /// The stable marker.
    pub fn marker(&self) -> &'static str {
        match self {
            MaterialError::Invalid(marker, _) => marker,
        }
    }
}
impl fmt::Display for MaterialError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MaterialError::Invalid(marker, detail) => write!(formatter, "{marker}: {detail}"),
        }
    }
}
impl std::error::Error for MaterialError {}
/// The document's material table and its one assignment per painted entity.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MaterialDocument {
    pub(crate) materials: Vec<Material>,
    pub(crate) assignments: BTreeMap<EntityId, MaterialSeq>,
    /// Per-face paints, keyed by `(entity, Mesh.face_sources source key)`.
    pub(crate) face_assignments: BTreeMap<(EntityId, String), MaterialSeq>,
}

impl MaterialDocument {
    /// Every named material, in table order (the SQL/console projection).
    pub fn iter(&self) -> impl Iterator<Item = &Material> + '_ {
        self.materials.iter()
    }

}
