//! The Materials tray's document texture library: `cad_textures`.
//!
//! A texture is a content-addressed document entry (`textures/<key>`) that a
//! model importer stored (glTF base colour, SKP embedded image). A material row
//! can reference one of these keys; this read lists them with their byte sizes
//! so the library can show what is actually in the document. It never decodes or
//! writes texture bytes.
//!
//! A carrier with no lane answers [`TEXTURES_UNSUPPORTED`] instead of an empty
//! list that would read as "this document has no textures".

use serde::{Deserialize, Serialize};

/// The wire spelling of the textures request kind.
pub const TEXTURES_KIND: &str = "textures";

/// Stable refusal for a carrier with no document-texture lane.
pub const TEXTURES_UNSUPPORTED: &str = "unsupported-runtime: textures";

/// The maximum rows one answer carries (the host cap is 1024).
pub const TEXTURES_DEFAULT_LIMIT: usize = 1024;

/// One document texture.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TextureRow {
    /// The document key (`<sha256>.<png|jpg>`).
    pub key: String,
    /// Stored byte length.
    pub bytes: usize,
}

/// The document texture library and its page facts.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TexturesResponse {
    pub textures: Vec<TextureRow>,
    pub total: usize,
    pub truncated: bool,
}

impl TexturesResponse {
    /// Project the host's read onto the wire row.
    pub fn from_host(list: cad_host::TextureList) -> Self {
        TexturesResponse {
            textures: list
                .rows
                .into_iter()
                .map(|row| TextureRow {
                    key: row.key,
                    bytes: row.bytes,
                })
                .collect(),
            total: list.total,
            truncated: list.truncated,
        }
    }
}
