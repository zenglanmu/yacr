#![allow(unused_imports, unused_macros)]
use super::*;

/// Stable diagnostic code: one per-element BIM block was refused and not stored.
///
/// A shape/budget refusal from [`cad_db::DrawingDatabaseBuilder::set_entity_bim`]
/// is never silent: the forwarding [`MeshImport::set_entity_bim`] records it on
/// the import's own report channel (and marks the import `Partial`) before
/// returning the error to its caller.
pub const DIAG_BIM_ENTITY_REFUSED: &str = "import.bim.entity_refused";
/// The PNG container signature (the first eight bytes of every PNG).
pub(crate) const PNG_MAGIC: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
/// Enough of the JPEG SOI + first marker to identify the container.
pub(crate) const JPEG_MAGIC: [u8; 3] = [0xff, 0xd8, 0xff];
/// The extension a texture key uses for these bytes, or `None` when the bytes are
/// neither PNG nor JPEG.
///
/// This is a **sniff**, not a full decode: the importer only needs to know which
/// archive extension to name, and refusing an unknown container by name is exactly
/// the `import.texture.unsupported_format` contract. A file with a `.png` name and
/// other bytes is refused, because the key must reproduce the bytes' real form.
pub(crate) fn texture_extension(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(&PNG_MAGIC) {
        Some("png")
    } else if bytes.starts_with(&JPEG_MAGIC) {
        Some("jpg")
    } else {
        None
    }
}
/// `<sha256 first 32 hex>.<ext>` — the document-owned key for these bytes.
///
/// Content addressing is the whole dedupe mechanism: one image referenced by many
/// faces (or imported twice from the same file) has exactly one key, so the
/// document stores and saves exactly one copy.
pub(crate) fn texture_key(bytes: &[u8], extension: &str) -> String {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(32);
    for byte in digest.iter().take(16) {
        hex.push_str(&format!("{byte:02x}"));
    }
    format!("{hex}.{extension}")
}
/// Builds a database out of neutral meshes.
pub struct MeshImport {
    pub(crate) builder: DrawingDatabaseBuilder,
    pub(crate) type_key: String,
    /// Every entity type key this import actually inserted, in sorted order.
    ///
    /// Starts empty and gains a key only when [`Self::insert_geometry`] stores a
    /// row, so a single-key importer that inserts one entity reports exactly one
    /// capability row while an import that inserts nothing reports none (no
    /// phantom row for a carrier it never used). A body-carrying importer that
    /// names per-entity keys through [`Self::push_body_with_attributes`] reports
    /// one row per used key with the same statuses.
    pub(crate) type_keys: BTreeSet<String>,
    pub(crate) diagnostics: Vec<Diagnostic>,
    pub(crate) reasons: Vec<String>,
    pub(crate) inserted: usize,
    pub(crate) next_id: u128,
    pub(crate) partial: bool,
    /// Registered textures, keyed by their content-addressed key (ADR-0038 D5).
    ///
    /// Held until [`MeshImport::finish`] flushes them into the builder, so a mesh
    /// may be pushed before or after the image it references and a refused import
    /// never leaves a texture behind in a database.
    pub(crate) textures: BTreeMap<String, Arc<[u8]>>,
    /// Sum of `textures`' payload sizes, for the total-bytes budget.
    pub(crate) texture_bytes: usize,
    /// Element rows that carry a BIM block, for the importer's own reporting.
    pub(crate) bim_elements: usize,
    /// Rows in the shared BIM definition table, for the importer's reporting.
    pub(crate) bim_definitions: usize,
    /// Rows in the BIM relation table, for the importer's reporting.
    pub(crate) bim_relations: usize,
    /// Whether this import declares stored display edges a MEASURE source.
    ///
    /// Off by default: a display cache is a tessellation, so an importer must
    /// opt in explicitly (the SketchUp preview lane does, for its real edge
    /// records). Every existing importer therefore keeps `measure =
    /// Unsupported`.
    pub(crate) edge_snap_measure: bool,
    /// Type keys that actually inserted a `Body3d` with non-empty display edges.
    ///
    /// Only these keys can claim `measure = Partial`: a triangle-only carrier
    /// (for example a `SkpPreviewMesh` group with no stored edge records) is
    /// still not a measurement source.
    pub(crate) edge_body_keys: BTreeSet<String>,
    pub(crate) limits: ImportLimits,
}
/// The report-side result of a finished mesh import.
pub struct MeshImportOutcome {
    pub database: cad_db::DrawingDatabase,
    pub capabilities: Vec<EntityCapability>,
    pub completeness: Completeness,
    pub diagnostics: Vec<Diagnostic>,
}
