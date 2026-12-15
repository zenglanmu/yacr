//! Format loading for the read-only viewer: `.ymodel` archive or importer bytes
//! into the authoritative [`DrawingDatabase`], then one display scene.
//!
//! The database is **retained** in the viewer session because read-only
//! selection/property inspection needs it. Nothing here mutates the document.

use std::sync::Arc;

use cad_app::import::{FormatImporter, ImportLimits, ImportRequest, Importer};
use cad_app::render_scene::build_scene_with_fonts;
use cad_db::store::MemorySource;
use cad_db::{DocumentStore, DrawingDatabase};
use cad_domain::{DatabaseId, DocumentId, TaskStamp};
use cad_platform::fonts::{needs_text_shaping, requested_fonts, TextLocale};
use cad_representation::FontEngine;
use cad_scene::SceneDelta;
use cad_store_zip::ZipDocumentStore;

use super::error::{Failure, STEP_EMPTY_SCENE, STEP_IMPORT, STEP_SCENE};
use crate::view::{fit_camera, retain_bounds, DrawingBounds};

pub const SESSION_DOCUMENT: u128 = 1;
pub const SESSION_DATABASE: u128 = 1;

#[cfg(target_arch = "wasm32")]
pub(crate) type ClockInstant = web_time::Instant;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type ClockInstant = std::time::Instant;

/// Whether a label denotes the native `.ymodel` document archive.
///
/// The same rule the desktop host uses (`cad-host::policy::is_ymodel_name`):
/// byte suffix comparison, case-insensitive, never a path lookup.
pub fn is_ymodel_name(name: &str) -> bool {
    const SUFFIX: &[u8] = b".ymodel";
    let name = name.trim();
    name.len() >= SUFFIX.len()
        && name.as_bytes()[name.len() - SUFFIX.len()..].eq_ignore_ascii_case(SUFFIX)
}

pub fn decode_database(label: &str, bytes: &[u8]) -> Result<Arc<DrawingDatabase>, Failure> {
    if bytes.is_empty() {
        return Err(Failure::new(
            STEP_IMPORT,
            format!("{label}: the file is empty (0 bytes)"),
        ));
    }
    if is_ymodel_name(label) {
        let mut store = ZipDocumentStore::new();
        let mut source = MemorySource::new(bytes.to_vec());
        let loaded = store.read(&mut source).map_err(|error| {
            Failure::new(
                STEP_IMPORT,
                format!("{label}: {}: {}", error.marker, error.detail),
            )
        })?;
        let database = DrawingDatabase::from_snapshot(&loaded.snapshot)
            .map_err(|error| Failure::new(STEP_IMPORT, format!("{label}: {error}")))?;
        return Ok(Arc::new(database));
    }
    let drawing = FormatImporter::new()
        .import(
            &ImportRequest {
                document: DocumentId(SESSION_DOCUMENT),
                database: DatabaseId(SESSION_DATABASE),
                bytes: Arc::<[u8]>::from(bytes),
                limits: ImportLimits::default(),
                generation: 0,
                xref: None,
            },
            &|| false,
        )
        .map_err(|error| Failure::new(STEP_IMPORT, format!("{label}: {error}")))?;
    Ok(Arc::new(drawing.database))
}

/// The geometry/display half of an open, before any GPU object exists.
pub struct Loaded {
    pub database: Arc<DrawingDatabase>,
    pub delta: SceneDelta,
    pub camera: cad_app::Camera,
    pub bounds: Option<DrawingBounds>,
    pub bytes: usize,
    pub import_ms: f64,
    pub requested_fonts: Vec<String>,
    pub text_needed: bool,
    pub locale: TextLocale,
}

/// Decode one drawing and build its display scene, shaping text with `fonts`
/// when the page staged a package.
pub fn load(
    bytes: &[u8],
    label: &str,
    logical: [f64; 2],
    fonts: Option<Arc<FontEngine>>,
) -> Result<Loaded, Failure> {
    let started = ClockInstant::now();
    let database = decode_database(label, bytes)?;
    build_loaded(database, bytes.len(), label, logical, fonts, started)
}

/// Finish an open from an already decoded database: discover font needs, build
/// the display scene (shaping with `fonts` when present), retain bounds and
/// fit the camera.
pub fn build_loaded(
    database: Arc<DrawingDatabase>,
    bytes: usize,
    label: &str,
    logical: [f64; 2],
    fonts: Option<Arc<FontEngine>>,
    started: ClockInstant,
) -> Result<Loaded, Failure> {
    let requested = requested_fonts(&database);
    let text_needed = needs_text_shaping(&database);
    let locale = TextLocale::from_code_page(database.code_page());
    let stamp = TaskStamp::new(DocumentId(SESSION_DOCUMENT), 0);
    let delta = build_scene_with_fonts(&database, stamp, fonts)
        .map_err(|error| Failure::new(STEP_SCENE, format!("{label}: {error}")))?;
    if delta.added.is_empty() {
        return Err(Failure::new(
            STEP_EMPTY_SCENE,
            format!("{label}: the drawing produced no draw batches"),
        ));
    }
    let bounds = retain_bounds(&database);
    let camera = fit_camera(bounds, logical);
    let import_ms = started.elapsed().as_secs_f64() * 1000.0;
    Ok(Loaded {
        database,
        delta,
        camera,
        bounds,
        bytes,
        import_ms,
        requested_fonts: requested,
        text_needed,
        locale,
    })
}

/// Build a fresh display scene for an already-open database (used when a lazily
/// fetched font package arrives after the document is on screen).
pub fn rebuild_scene(
    database: &DrawingDatabase,
    fonts: Option<Arc<FontEngine>>,
) -> Result<SceneDelta, Failure> {
    let stamp = TaskStamp::new(DocumentId(SESSION_DOCUMENT), 0);
    build_scene_with_fonts(database, stamp, fonts)
        .map_err(|error| Failure::new(STEP_SCENE, error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SYNTHETIC: &[u8] = include_bytes!("../../../../fixtures/dwg/synthetic-four-lines.dwg");

    #[test]
    fn ymodel_extension_is_matched_case_insensitively_and_without_paths() {
        assert!(is_ymodel_name("plan.ymodel"));
        assert!(is_ymodel_name(" PLAN.YMODEL "));
        assert!(!is_ymodel_name("plan.dwg"));
        assert!(!is_ymodel_name("ymodel"));
        assert!(is_ymodel_name("模型.ymodel "));
        assert!(!is_ymodel_name("模型.ymod"));
    }

    #[test]
    fn the_synthetic_drawing_loads_with_a_retained_database_and_non_empty_scene() {
        let loaded = load(SYNTHETIC, "synthetic-four-lines.dwg", [800.0, 600.0], None)
            .expect("the synthetic DWG loads");
        assert_eq!(loaded.database.entity_count(), 4);
        assert!(!loaded.delta.added.is_empty());
        assert!(loaded.bounds.is_some());
        assert!(loaded.import_ms >= 0.0);
    }

    #[test]
    fn a_ymodel_target_is_decoded_as_an_archive_not_handed_to_the_connector() {
        let error = load(b"not a zip archive", "plan.ymodel", [800.0, 600.0], None)
            .err()
            .expect("a corrupt archive is refused");
        assert_eq!(error.step, STEP_IMPORT);
        assert!(
            error.message.contains("ymodel.invalid_document"),
            "{}",
            error.message
        );
    }

    #[test]
    fn an_empty_file_is_refused_before_parsing() {
        let error = load(b"", "empty.dwg", [800.0, 600.0], None)
            .err()
            .expect("refused");
        assert_eq!(error.step, STEP_IMPORT);
    }
}
