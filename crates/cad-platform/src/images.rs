//! Host-side raster-image resolution: request → resolve → decode → cache.
//!
//! Spec v2.0 §7.3, §16.2: the importer emits a raster image's file as a
//! *logical* resource key (`SemanticGeometry::Image.file`), never a platform
//! path. The core (`cad-resources`) turns bytes into a decoded RGBA8
//! [`DecodedImage`]; the host is the only layer allowed to touch the
//! filesystem. This module holds the parts the desktop and CLI hosts share so
//! the two cannot drift apart:
//!
//! 1. [`requested_images`] reads, read-only, the image keys a drawing
//!    references. It is deliberately **file-based only**: a mesh's base-colour
//!    texture is document state (`cad_db::DrawingDatabase::textures`), not a
//!    file reference (ADR-0038 D2/D3). [`has_document_textures`] is the cheap
//!    "any images at all?" companion for that second source.
//! 2. [`local::load_image_cache`] resolves each key under a drawing directory
//!    and an optional explicit images directory, reads the bytes, decodes them
//!    with `cad-resources` and inserts them into a [`DecodedImageCache`].
//! 3. [`local::load_image_cache_for_document`] is the same pass plus the
//!    document's own textures, decoded first from the database bytes with the
//!    same [`cad_resources::ResourceLimits`] and **no filesystem access**
//!    (ADR-0038 D10).
//! 4. [`load_document_image_cache`] is that document-owned pass **without** any
//!    file resolution: it decodes the database's mesh textures and bundled
//!    `BundledKind::Image` resources and reports every other referenced key as
//!    unresolved. That is the whole image pass for a carrier with no
//!    filesystem, such as the wasm browser viewer.
//!
//! Resolution is deliberately defensive: an absolute path, a `..` escape, a
//! URL or an empty key is rejected before any read (`is_safe_reference`), and a
//! joined candidate must stay under its root. A missing or undecodable key is
//! recorded verbatim in the [`ImageLoadReport`] and **never** replaced by a
//! placeholder image.

#![allow(unused_imports, unused_macros)]
use cad_db::DrawingDatabase;
use cad_domain::SemanticGeometry;

/// Local (native) image loading shared by desktop hosts and the CLI.
///
/// Kept out of wasm builds, which have no filesystem and resolve resources
/// through the browser network stack instead.
#[cfg(not(target_arch = "wasm32"))]
pub mod local;

mod document;
mod image_load_report;
#[cfg(test)]
mod tests;
pub use document::load_document_image_cache;
pub(crate) use image_load_report::collect_images;
pub use image_load_report::{has_document_textures, requested_images, ImageLoadReport};
