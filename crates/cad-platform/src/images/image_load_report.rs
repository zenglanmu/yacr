#![allow(unused_imports, unused_macros)]
use super::*;

/// Outcome of one image loading pass.
///
/// Failures are recorded verbatim instead of being folded into a success;
/// callers surface them so a missing image is visible in diagnostics.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ImageLoadReport {
    /// Logical image keys the drawing asked for (deduplicated, in first-seen
    /// order).
    pub requested: Vec<String>,
    /// Keys successfully decoded and inserted into the cache.
    pub loaded: Vec<String>,
    /// Requested keys with no readable file under any candidate root, or with a
    /// reference that is unsafe to attempt at all.
    pub unresolved: Vec<String>,
    /// `<key>: <reason>` for each requested image that resolved to a file but
    /// could not be decoded or inserted (unsupported format, malformed bytes,
    /// over budget, read error).
    pub failed: Vec<String>,
    /// Decoded bytes currently held by the cache (RGBA8 payloads).
    pub bytes: usize,
}
impl ImageLoadReport {
    /// Whether no images were requested (the drawing references no rasters).
    pub fn is_empty(&self) -> bool {
        self.requested.is_empty() && self.loaded.is_empty() && self.failed.is_empty()
    }

    /// One-line, platform-neutral summary for diagnostics.
    pub fn summary(&self) -> String {
        format!(
            "requested={} loaded={} unresolved={} failed={} bytes={}",
            self.requested.len(),
            self.loaded.len(),
            self.unresolved.len(),
            self.failed.len(),
            self.bytes,
        )
    }
}
/// Raster-image keys a drawing references, read from the public database API.
///
/// This only collects the logical `file` key of `Image` geometry (recursing into
/// `Compound` sub-geometries). It performs no filesystem access and no path
/// resolution: a hostile drawing can therefore only supply names, which the
/// loader later rejects if they are not safe relative references. Names that
/// resolve to nothing remain explicit in the loading report.
///
/// The database models no image-kind `Style` table, so unlike [`super::super::fonts::requested_fonts`]
/// there are no `Style::resource_keys` to add here; if such a table is added the
/// collection must be extended in the same place.
pub fn requested_images(database: &DrawingDatabase) -> Vec<String> {
    let mut out = Vec::new();
    for entity in database.entities() {
        collect_images(&entity.geometry, &mut out);
    }
    out
}
/// Whether the document owns any mesh base-colour texture bytes (ADR-0038 D3).
///
/// [`requested_images`] only reports file-based `Image` keys, so a drawing whose
/// only raster assets are mesh textures would otherwise look image-free and skip
/// the decode pass entirely. Callers that branch on "does this drawing reference
/// any image?" must OR this in: `requested_images(db).is_empty() &&
/// !has_document_textures(db)` is the real "no images at all" test.
///
/// Cheap (one map probe) and free of filesystem access: the bytes live in
/// `cad-db`.
pub fn has_document_textures(database: &DrawingDatabase) -> bool {
    database.textures().next().is_some()
}
pub(crate) fn collect_images(geometry: &SemanticGeometry, out: &mut Vec<String>) {
    match geometry {
        SemanticGeometry::Image {
            file: Some(file), ..
        } => {
            if !out.iter().any(|key| key == file) {
                out.push(file.clone());
            }
        }
        SemanticGeometry::Compound(parts) => {
            for part in parts {
                collect_images(part, out);
            }
        }
        // A dimension's display children are recursed like a compound, so an
        // image inside a picture-block dimension is still collected (ADR 0017
        // A.8).
        SemanticGeometry::Dimension(dimension) => {
            for part in dimension.display() {
                collect_images(part, out);
            }
        }
        // A hatch is traversed like a compound (ADR 0018 E).
        SemanticGeometry::Hatch(hatch) => {
            for part in hatch.display() {
                collect_images(part, out);
            }
        }
        // A multileader is traversed like the compound it used to be
        // (ADR 0019 decision G).
        SemanticGeometry::MultiLeader(multileader) => {
            for part in multileader.display() {
                collect_images(part, out);
            }
        }
        // A table is traversed like the compound it used to be.
        SemanticGeometry::Table(table) => {
            for part in table.display() {
                collect_images(part, out);
            }
        }
        _ => {}
    }
}
