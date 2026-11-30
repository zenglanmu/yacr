//! `cad_textures`: the open document's base-colour texture library.
//!
//! Textures are content-addressed document entries (`textures/<key>` in
//! `.ymodel`) that importers (glTF/SKP) or a future texture import fill. This
//! read exposes their keys and byte sizes so the material library can list and
//! assign them; it never decodes or writes the bytes.
//!
//! The read is bounded like the other tray reads: `total` counts every key and
//! `truncated` states that the page is short, never a fabricated empty list.

use super::*;

/// Most texture rows one answer carries.
pub const TEXTURE_LIST_MAX_ROWS: usize = 1024;

/// One document texture entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextureListRow {
    /// The document key (`<sha256>.<png|jpg>`), exactly what `Mesh.texture` and
    /// a material row store.
    pub key: String,
    /// The stored byte length.
    pub bytes: usize,
}

/// The document texture library and its page facts.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TextureList {
    pub rows: Vec<TextureListRow>,
    pub total: usize,
    pub truncated: bool,
}

impl HostCore {
    /// The open document's textures, in key order, bounded by
    /// [`TEXTURE_LIST_MAX_ROWS`].
    pub fn textures(&self) -> TextureList {
        let controller = self.controller.borrow();
        let Some(database) = controller.drawing() else {
            return TextureList::default();
        };
        let total = database.textures().count();
        let rows = database
            .textures()
            .take(TEXTURE_LIST_MAX_ROWS)
            .map(|(key, bytes)| TextureListRow {
                key: key.to_string(),
                bytes: bytes.len(),
            })
            .collect::<Vec<_>>();
        TextureList {
            truncated: total > rows.len(),
            total,
            rows,
        }
    }
}
