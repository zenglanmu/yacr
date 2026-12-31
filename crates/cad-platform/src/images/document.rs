//! Document-owned image decoding shared by every carrier.
//!
//! Both mesh base-colour textures (`DrawingDatabase::textures`) and bundled
//! image resources (`BundledKind::Image`: for example the PNG a connector
//! embeds for a GEOMAPIMAGE online map) are bytes the document itself carries.
//! Decoding them touches no filesystem and uses only the pure-Rust PNG/JPEG
//! decoders in `cad-resources`, so the pass is the same on a native host and in
//! the wasm browser viewer.
//!
//! The native file loader ([`super::local`]) starts from this pass and then
//! resolves file-based `Image.file` references. The browser has no filesystem,
//! so [`load_document_image_cache`] is the whole pass there: a file key the
//! document does not supply stays in [`ImageLoadReport::unresolved`] and is
//! never invented.

use std::sync::Arc;

use cad_db::DrawingDatabase;
use cad_resources::{decode_image, DecodedImageCache, ResourceKey, ResourceLimits};

use super::ImageLoadReport;

/// Decode the document's own image bytes: mesh base-colour textures first, then
/// bundled `BundledKind::Image` resources.
///
/// Returns the cache, the report entries for exactly the keys the document
/// supplied (in decode order), and those keys so a file resolver can refuse to
/// shadow them. `report.bytes` is left for the caller to finalise after any
/// file pass.
pub(crate) fn decode_document_images(
    database: &DrawingDatabase,
    limits: &ResourceLimits,
) -> (DecodedImageCache, ImageLoadReport, Vec<String>) {
    let mut cache = DecodedImageCache::new();
    let mut report = ImageLoadReport::default();
    let mut document_keys: Vec<String> = Vec::new();

    // The document's own textures, first (D10), in key order.
    for (key, bytes) in database.textures() {
        document_keys.push(key.to_string());
        report.requested.push(key.to_string());
        // `cad-db` already refuses a non-canonical key on insert, so this is
        // defence in depth for a database built by another path: an unsafe
        // key is reported and never inserted, but never guessed at either.
        if !cad_domain::is_valid_texture_key(key) {
            report
                .failed
                .push(format!("{key}: cad:texture.key: not a valid texture key"));
            continue;
        }
        match decode_image(bytes, limits) {
            Ok(image) => match cache.insert(ResourceKey(key.to_string()), image, limits) {
                Ok(()) => report.loaded.push(key.to_string()),
                Err(issue) => report.failed.push(format!("{key}: {}", issue.code)),
            },
            Err(issue) => report.failed.push(format!("{key}: {}", issue.code)),
        }
    }

    // The document's bundled image resources (a GEOMAPIMAGE online-map PNG is
    // recorded here under its content-addressed key and named by
    // `cad:Image.file`), decoded exactly like textures: from the database bytes
    // with no filesystem access. They join `document_keys` so a same-named
    // file reference can never shadow the bytes the document owns.
    for (kind, key, bytes) in database.resources() {
        if kind != cad_domain::BundledKind::Image {
            continue;
        }
        if document_keys.iter().any(|existing| existing == key) {
            continue;
        }
        document_keys.push(key.to_string());
        report.requested.push(key.to_string());
        if !cad_domain::is_valid_bundled_key(kind, key) {
            report.failed.push(format!(
                "{key}: {}: not a valid image resource key",
                cad_domain::ymodel::markers::RESOURCE_UNSUPPORTED_KIND
            ));
            continue;
        }
        match decode_image(bytes, limits) {
            Ok(image) => match cache.insert(ResourceKey(key.to_string()), image, limits) {
                Ok(()) => report.loaded.push(key.to_string()),
                Err(issue) => report.failed.push(format!("{key}: {}", issue.code)),
            },
            Err(issue) => report.failed.push(format!("{key}: {}", issue.code)),
        }
    }

    (cache, report, document_keys)
}

/// Decode every image the document itself owns — mesh base-colour textures and
/// bundled `BundledKind::Image` resources — with **no filesystem access**.
///
/// `requested` is the drawing's file-based image-key list
/// ([`super::requested_images`]). A key the document supplies is decoded from
/// its own bytes; every other requested key is named in
/// [`ImageLoadReport::unresolved`], because this carrier cannot read a file.
/// Nothing is substituted for a missing or undecodable image: failures stay in
/// [`ImageLoadReport::failed`] with their `cad-resources` code.
pub fn load_document_image_cache(
    database: &DrawingDatabase,
    requested: &[String],
    limits: &ResourceLimits,
) -> (Arc<DecodedImageCache>, ImageLoadReport) {
    let (cache, mut report, document_keys) = decode_document_images(database, limits);
    for key in dedup(requested) {
        if document_supplies(&document_keys, &key) {
            continue;
        }
        report.requested.push(key.clone());
        report.unresolved.push(key);
    }
    report.bytes = cache.used_bytes();
    (Arc::new(cache), report)
}

/// Whether the document's texture/resource keys already answer this file key,
/// by exact spelling or by the normalised `ResourceKey` identity.
pub(crate) fn document_supplies(document_keys: &[String], key: &str) -> bool {
    if document_keys.iter().any(|existing| existing == key) {
        return true;
    }
    cad_resources::image_resource_key(key).is_some_and(|resource| {
        document_keys
            .iter()
            .any(|existing| existing == resource.as_str())
    })
}

/// First-seen order, exact duplicates removed.
pub(crate) fn dedup(keys: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for key in keys {
        if !out.iter().any(|existing| existing == key) {
            out.push(key.clone());
        }
    }
    out
}
